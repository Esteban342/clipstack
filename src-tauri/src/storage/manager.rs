use crate::storage::persistence;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const MAX_ITEMS: usize = 50;
const MAX_TOTAL_IMAGE_BYTES: usize = 64 * 1024 * 1024;

/// Calcula una huella rápida de píxeles RGB para reconocer imágenes internas al instante
pub fn compute_rgb_fingerprint(width: u32, height: u32, rgba: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    let mix = |h: &mut u64, byte: u8| {
        *h ^= byte as u64;
        *h = h.wrapping_mul(0x100000001b3);
    };

    for b in width.to_le_bytes() {
        mix(&mut hash, b);
    }
    for b in height.to_le_bytes() {
        mix(&mut hash, b);
    }

    let pixel_count = rgba.len() / 4;
    if pixel_count == 0 {
        return hash;
    }

    let step = (pixel_count / 1024).max(1);
    for idx in (0..pixel_count).step_by(step) {
        let base = idx * 4;
        if base + 3 < rgba.len() {
            if rgba[base + 3] > 0 {
                mix(&mut hash, rgba[base]);
                mix(&mut hash, rgba[base + 1]);
                mix(&mut hash, rgba[base + 2]);
            } else {
                mix(&mut hash, 0);
            }
        }
    }
    hash
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ClipKind {
    Text,
    Image,
}

#[derive(Debug, Clone)]
pub struct StoredClip {
    pub id: u64,
    pub kind: ClipKind,
    pub pinned: bool,
    pub source_title: Option<String>,
    pub custom_label: Option<String>,
    pub ocr_text: Option<String>,
    pub text: Option<String>,
    pub image_png: Option<Vec<u8>>,
    pub thumbnail_base64: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipItemDto {
    pub id: u64,
    pub kind: ClipKind,
    pub pinned: bool,
    pub source_title: Option<String>,
    pub ocr_text: Option<String>,
    pub text_preview: String,
    pub full_text: String,
    pub thumbnail_base64: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

impl StoredClip {
    pub fn to_dto(&self) -> ClipItemDto {
        let (text_preview, full_text) = match &self.text {
            Some(t) => {
                let preview = match &self.custom_label {
                    Some(label) if !label.trim().is_empty() => label.clone(),
                    _ => {
                        let single_line = t.trim().replace("\r\n", " ").replace('\n', " ");
                        if single_line.chars().count() > 100 {
                            let cut: String = single_line.chars().take(100).collect();
                            format!("{cut}...")
                        } else {
                            single_line
                        }
                    }
                };

                let full = if t.chars().count() > 6000 {
                    let cut: String = t.chars().take(6000).collect();
                    format!("{cut}\n\n[... texto recortado solo en la vista previa ...]")
                } else {
                    t.clone()
                };

                (preview, full)
            }
            None => {
                let ocr_summary = self.ocr_text.as_deref().and_then(|txt| {
                    let single = txt.trim().replace("\r\n", " ").replace('\n', " ");
                    if single.chars().count() < 4 {
                        return None;
                    }
                    if single.chars().count() > 75 {
                        let cut: String = single.chars().take(75).collect();
                        Some(format!("{cut}..."))
                    } else {
                        Some(single)
                    }
                });

                let is_generic_source = matches!(
                    self.source_title.as_deref(),
                    None | Some("Captura de pantalla") | Some("")
                );

                let label = if let Some(custom) = &self.custom_label {
                    custom.clone()
                } else if let (true, Some(ocr)) = (is_generic_source, ocr_summary.as_ref()) {
                    ocr.clone()
                } else if let Some(title) = &self.source_title {
                    title.clone()
                } else if let Some(ocr) = ocr_summary {
                    ocr
                } else {
                    match (self.width, self.height) {
                        (Some(w), Some(h)) => format!("Imagen {w}×{h}"),
                        _ => String::from("Imagen"),
                    }
                };
                (label, String::new())
            }
        };

        ClipItemDto {
            id: self.id,
            kind: self.kind.clone(),
            pinned: self.pinned,
            source_title: self.source_title.clone(),
            ocr_text: self.ocr_text.clone(),
            text_preview,
            full_text,
            thumbnail_base64: self.thumbnail_base64.clone(),
            width: self.width,
            height: self.height,
        }
    }
}

pub struct ClipboardStoreInner {
    pub items: VecDeque<StoredClip>,
    pub next_id: u64,
    pub ignore_until: Option<Instant>,
    pub last_internal_text: Option<(String, Instant)>,
    pub last_internal_image: Option<(u32, u32, u64, Instant)>,
    pub suppress_existing_until: Option<Instant>,
    pub last_activity_at: Option<Instant>,
    pub active_id: Option<u64>,
    pub persistence_dir: Option<PathBuf>,
}

pub struct ClipboardStore {
    pub inner: Mutex<ClipboardStoreInner>,
    pub paused: AtomicBool,
}

impl ClipboardStore {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(ClipboardStoreInner {
                items: VecDeque::with_capacity(MAX_ITEMS),
                next_id: 1,
                ignore_until: None,
                last_internal_text: None,
                last_internal_image: None,
                suppress_existing_until: None,
                last_activity_at: None,
                active_id: None,
                persistence_dir: None,
            }),
            paused: AtomicBool::new(false),
        }
    }

    /// Inicia el almacén cargando el historial y las fotos guardadas en disco
    pub fn with_persistence(base_dir: PathBuf) -> Self {
        let _ = persistence::init_storage_dirs(&base_dir);
        let (next_id, items) = persistence::load_history(&base_dir);
        let active_id = items.front().map(|c| c.id);

        println!(
            "[ClipStack] Historial cargado desde disco: {} elementos",
            items.len()
        );

        Self {
            inner: Mutex::new(ClipboardStoreInner {
                items,
                next_id,
                ignore_until: None,
                last_internal_text: None,
                last_internal_image: None,
                suppress_existing_until: None,
                last_activity_at: None,
                active_id,
                persistence_dir: Some(base_dir),
            }),
            paused: AtomicBool::new(false),
        }
    }

    fn persist_locked(guard: &ClipboardStoreInner) {
        if let Some(dir) = &guard.persistence_dir
            && let Err(err) = persistence::save_history(dir, guard.next_id, &guard.items)
        {
            eprintln!("[ClipStack] Error guardando historial: {err}");
        }
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::SeqCst)
    }

    pub fn toggle_paused(&self) -> bool {
        let prev = self.paused.fetch_xor(true, Ordering::SeqCst);
        !prev
    }

    pub fn clear_all(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.items.retain(|c| c.pinned);
            if !guard.items.iter().any(|c| Some(c.id) == guard.active_id) {
                guard.active_id = guard.items.front().map(|c| c.id);
            }
            guard.last_internal_text = None;
            guard.last_internal_image = None;
            guard.suppress_existing_until = None;
            guard.last_activity_at = None;
            Self::persist_locked(&guard);
        }
    }

    /// Vacía absolutamente todo el historial, incluidos los elementos fijados
    pub fn clear_everything(&self) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.items.clear();
            guard.active_id = None;
            guard.last_internal_text = None;
            guard.last_internal_image = None;
            guard.suppress_existing_until = None;
            guard.last_activity_at = None;
            Self::persist_locked(&guard);
        }
    }

    pub fn ignore_changes_for(&self, duration: Duration) {
        if let Ok(mut guard) = self.inner.lock() {
            if duration.is_zero() {
                guard.ignore_until = None;
            } else {
                guard.ignore_until = Some(Instant::now() + duration);
            }
        }
    }

    pub fn mark_internal_text(&self, text: &str) {
        if let Ok(mut guard) = self.inner.lock() {
            let now = Instant::now();
            guard.ignore_until = Some(now + Duration::from_millis(1200));
            guard.last_internal_text = Some((text.to_string(), now + Duration::from_secs(8)));
            guard.suppress_existing_until = Some(now + Duration::from_secs(8));
        }
    }

    pub fn mark_internal_image(&self, width: u32, height: u32, fp: u64) {
        if let Ok(mut guard) = self.inner.lock() {
            let now = Instant::now();
            guard.ignore_until = Some(now + Duration::from_millis(1200));
            guard.last_internal_image = Some((width, height, fp, now + Duration::from_secs(8)));
            guard.suppress_existing_until = Some(now + Duration::from_secs(8));
        }
    }

    pub fn should_ignore_change(&self) -> bool {
        match self.inner.lock() {
            Ok(mut guard) => {
                if let Some(until) = guard.ignore_until {
                    if Instant::now() < until {
                        return true;
                    }
                    guard.ignore_until = None;
                }
                false
            }
            Err(_) => false,
        }
    }

    pub fn is_internal_text(&self, text: &str) -> bool {
        match self.inner.lock() {
            Ok(mut guard) => {
                let expired = match &guard.last_internal_text {
                    Some((saved, until)) => {
                        if Instant::now() < *until {
                            return saved == text;
                        }
                        true
                    }
                    None => false,
                };
                if expired {
                    guard.last_internal_text = None;
                }
                false
            }
            Err(_) => false,
        }
    }

    pub fn is_internal_image(&self, width: u32, height: u32, fp: u64) -> bool {
        match self.inner.lock() {
            Ok(mut guard) => {
                if let Some((w, h, f, until)) = guard.last_internal_image {
                    if Instant::now() < until {
                        return w == width && h == height && f == fp;
                    }
                    guard.last_internal_image = None;
                }
                false
            }
            Err(_) => false,
        }
    }

    pub fn has_recent_activity(&self) -> bool {
        match self.inner.lock() {
            Ok(guard) => guard
                .last_activity_at
                .is_some_and(|t| t.elapsed() < Duration::from_secs(60)),
            Err(_) => false,
        }
    }

    pub fn add_text(&self, text: String) -> Option<ClipItemDto> {
        let mut guard = self.inner.lock().ok()?;
        let now = Instant::now();

        if let Some(until) = guard.ignore_until {
            if now < until {
                return None;
            }
            guard.ignore_until = None;
        }

        if text.trim().is_empty() {
            return None;
        }

        if let Some(until) = guard.suppress_existing_until {
            if now < until {
                if guard
                    .items
                    .iter()
                    .any(|item| item.kind == ClipKind::Text && item.text.as_deref() == Some(&text))
                {
                    return None;
                }
            } else {
                guard.suppress_existing_until = None;
            }
        }

        let initial_insert_idx = guard
            .items
            .iter()
            .position(|c| !c.pinned)
            .unwrap_or(guard.items.len());

        if initial_insert_idx < guard.items.len() {
            let first_unpinned = &guard.items[initial_insert_idx];
            if first_unpinned.kind == ClipKind::Text && first_unpinned.text.as_deref() == Some(&text)
            {
                return None;
            }
        }

        if guard.items.len() >= MAX_ITEMS {
            if let Some(rm_idx) = guard.items.iter().rposition(|c| !c.pinned) {
                guard.items.remove(rm_idx);
            } else {
                println!("[ClipStack] Almacén lleno: todos los espacios están fijados");
                return None;
            }
        }

        let insert_idx = guard
            .items
            .iter()
            .position(|c| !c.pinned)
            .unwrap_or(guard.items.len());

        let id = guard.next_id;
        guard.next_id += 1;

        let clip = StoredClip {
            id,
            kind: ClipKind::Text,
            pinned: false,
            source_title: None,
            custom_label: None,
            ocr_text: None,
            text: Some(text),
            image_png: None,
            thumbnail_base64: None,
            width: None,
            height: None,
        };

        let dto = clip.to_dto();
        guard.items.insert(insert_idx, clip);
        guard.active_id = Some(id);
        guard.last_activity_at = Some(now);
        guard.last_internal_text = None;
        guard.last_internal_image = None;
        guard.suppress_existing_until = None;

        Self::persist_locked(&guard);
        Some(dto)
    }

    pub fn add_image(
        &self,
        image_png: Vec<u8>,
        thumbnail_base64: String,
        width: u32,
        height: u32,
        source_title: Option<String>,
    ) -> Option<ClipItemDto> {
        let mut guard = self.inner.lock().ok()?;
        let now = Instant::now();

        if let Some(until) = guard.ignore_until {
            if now < until {
                return None;
            }
            guard.ignore_until = None;
        }

        if let Some(until) = guard.suppress_existing_until {
            if now < until {
                if guard.items.iter().any(|item| {
                    item.kind == ClipKind::Image && item.image_png.as_deref() == Some(&image_png)
                }) {
                    return None;
                }
            } else {
                guard.suppress_existing_until = None;
            }
        }

        let initial_insert_idx = guard
            .items
            .iter()
            .position(|c| !c.pinned)
            .unwrap_or(guard.items.len());

        if initial_insert_idx < guard.items.len() {
            let first_unpinned = &guard.items[initial_insert_idx];
            if first_unpinned.kind == ClipKind::Image
                && first_unpinned.image_png.as_deref() == Some(&image_png)
            {
                return None;
            }
        }

        let new_len = image_png.len();
        loop {
            let current_total: usize = guard
                .items
                .iter()
                .filter_map(|c| c.image_png.as_ref().map(Vec::len))
                .sum();
            if current_total + new_len <= MAX_TOTAL_IMAGE_BYTES {
                break;
            }
            if let Some(rm_idx) = guard
                .items
                .iter()
                .rposition(|c| !c.pinned && c.kind == ClipKind::Image)
            {
                guard.items.remove(rm_idx);
            } else {
                println!("[ClipStack] Límite de memoria (64 MB) ocupado por imágenes fijadas");
                return None;
            }
        }

        if guard.items.len() >= MAX_ITEMS {
            if let Some(rm_idx) = guard.items.iter().rposition(|c| !c.pinned) {
                guard.items.remove(rm_idx);
            } else {
                println!("[ClipStack] Almacén lleno: todos los espacios están fijados");
                return None;
            }
        }

        let insert_idx = guard
            .items
            .iter()
            .position(|c| !c.pinned)
            .unwrap_or(guard.items.len());

        let id = guard.next_id;
        guard.next_id += 1;

        if let Some(dir) = &guard.persistence_dir
            && let Err(err) = persistence::save_image_file(dir, id, &image_png)
        {
            eprintln!("[ClipStack] Error guardando PNG: {err}");
        }

        let clip = StoredClip {
            id,
            kind: ClipKind::Image,
            pinned: false,
            source_title,
            custom_label: None,
            ocr_text: None,
            text: None,
            image_png: Some(image_png),
            thumbnail_base64: Some(thumbnail_base64),
            width: Some(width),
            height: Some(height),
        };

        let dto = clip.to_dto();
        guard.items.insert(insert_idx, clip);
        guard.active_id = Some(id);
        guard.last_activity_at = Some(now);
        guard.last_internal_text = None;
        guard.last_internal_image = None;
        guard.suppress_existing_until = None;

        Self::persist_locked(&guard);
        Some(dto)
    }

    pub fn get_all_dtos(&self) -> Vec<ClipItemDto> {
        match self.inner.lock() {
            Ok(guard) => guard.items.iter().map(|item| item.to_dto()).collect(),
            Err(_) => Vec::new(),
        }
    }

    pub fn get_by_id(&self, id: u64) -> Option<StoredClip> {
        let mut guard = self.inner.lock().ok()?;
        let clip = guard.items.iter().find(|item| item.id == id)?.clone();
        guard.active_id = Some(id);
        guard.last_activity_at = Some(Instant::now());
        Some(clip)
    }

    pub fn step_and_get(&self, delta: isize) -> Option<(usize, StoredClip)> {
        let mut guard = self.inner.lock().ok()?;
        let len = guard.items.len();
        if len == 0 {
            return None;
        }

        let current = guard
            .active_id
            .and_then(|aid| guard.items.iter().position(|c| c.id == aid))
            .unwrap_or(0) as isize;
        let next = (current + delta).rem_euclid(len as isize) as usize;
        let clip = guard.items.get(next)?.clone();
        guard.active_id = Some(clip.id);
        guard.last_activity_at = Some(Instant::now());
        Some((next, clip))
    }

    pub fn toggle_pin(&self, id: u64) -> Vec<ClipItemDto> {
        if let Ok(mut guard) = self.inner.lock() {
            if let Some(pos) = guard.items.iter().position(|item| item.id == id)
                && let Some(mut clip) = guard.items.remove(pos)
            {
                clip.pinned = !clip.pinned;
                if clip.pinned {
                    guard.items.push_front(clip);
                } else {
                    let insert_idx = guard
                        .items
                        .iter()
                        .position(|c| !c.pinned)
                        .unwrap_or(guard.items.len());
                    guard.items.insert(insert_idx, clip);
                }
                Self::persist_locked(&guard);
            }
            return guard.items.iter().map(|item| item.to_dto()).collect();
        }
        Vec::new()
    }

    pub fn delete_by_id(&self, id: u64) -> Vec<ClipItemDto> {
        if let Ok(mut guard) = self.inner.lock() {
            if let Some(pos) = guard.items.iter().position(|item| item.id == id) {
                guard.items.remove(pos);
                if guard.active_id == Some(id) {
                    guard.active_id = guard
                        .items
                        .get(pos)
                        .or_else(|| guard.items.front())
                        .map(|c| c.id);
                }
                Self::persist_locked(&guard);
            }
            return guard.items.iter().map(|item| item.to_dto()).collect();
        }
        Vec::new()
    }

    pub fn rename_by_id(&self, id: u64, new_title: String) -> Vec<ClipItemDto> {
        if let Ok(mut guard) = self.inner.lock() {
            if let Some(clip) = guard.items.iter_mut().find(|item| item.id == id) {
                let trimmed = new_title.trim().to_string();
                clip.custom_label = if trimmed.is_empty() {
                    None
                } else {
                    Some(trimmed)
                };
                Self::persist_locked(&guard);
            }
            return guard.items.iter().map(|item| item.to_dto()).collect();
        }
        Vec::new()
    }

    pub fn set_ocr_text(&self, id: u64, ocr_text: String) -> Option<ClipItemDto> {
        let mut guard = self.inner.lock().ok()?;
        let clip = guard.items.iter_mut().find(|item| item.id == id)?;
        clip.ocr_text = Some(ocr_text);
        let dto = clip.to_dto();
        Self::persist_locked(&guard);
        Some(dto)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_pinned_items_at_top_and_evicts_only_unpinned() {
        let store = ClipboardStore::new();
        let first = store.add_text("fijado".into()).unwrap();
        store.toggle_pin(first.id);

        for i in 1..=55 {
            store.add_text(format!("item {i}"));
        }

        let all = store.get_all_dtos();
        assert_eq!(all.len(), MAX_ITEMS);
        assert_eq!(all[0].id, first.id);
        assert!(all[0].pinned);
        assert_eq!(all[1].text_preview, "item 55");
    }

    #[test]
    fn protects_pinned_items_when_all_slots_are_pinned() {
        let store = ClipboardStore::new();
        for i in 1..=MAX_ITEMS {
            let dto = store.add_text(format!("pin {i}")).unwrap();
            store.toggle_pin(dto.id);
        }

        let extra = store.add_text("no cabe".into());
        assert!(extra.is_none());
        assert_eq!(store.get_all_dtos().len(), MAX_ITEMS);
    }

    #[test]
    fn active_id_stays_synced_after_pin_reorder() {
        let store = ClipboardStore::new();
        let a = store.add_text("A".into()).unwrap();
        let b = store.add_text("B".into()).unwrap();
        let _c = store.add_text("C".into()).unwrap();

        store.get_by_id(b.id).unwrap();
        store.toggle_pin(a.id);

        let (_idx, next) = store.step_and_get(1).unwrap();
        assert_eq!(next.id, a.id);
    }

    #[test]
    fn deduplicates_consecutive_and_internal_writes() {
        let store = ClipboardStore::new();
        assert!(store.add_text("hola".into()).is_some());
        assert!(store.add_text("hola".into()).is_none());

        store.mark_internal_text("interno");
        assert!(store.is_internal_text("interno"));
        assert!(store.add_text("interno".into()).is_none());
    }

    #[test]
    fn enforces_total_image_memory_budget() {
        let store = ClipboardStore::new();
        let img1 = vec![1u8; 25 * 1024 * 1024];
        let img2 = vec![2u8; 25 * 1024 * 1024];
        let img3 = vec![3u8; 25 * 1024 * 1024];

        let d1 = store
            .add_image(img1, "b1".into(), 100, 100, None)
            .unwrap();
        let d2 = store
            .add_image(img2, "b2".into(), 100, 100, None)
            .unwrap();
        let d3 = store
            .add_image(img3, "b3".into(), 100, 100, None)
            .unwrap();

        let all = store.get_all_dtos();
        assert_eq!(all.len(), 2);
        assert!(all.iter().all(|c| c.id != d1.id));
        assert!(all.iter().any(|c| c.id == d2.id));
        assert!(all.iter().any(|c| c.id == d3.id));
    }

    #[test]
    fn clear_all_preserves_pinned_items() {
        let store = ClipboardStore::new();
        let p = store.add_text("importante".into()).unwrap();
        store.toggle_pin(p.id);
        store.add_text("temporal".into());

        store.clear_all();
        let all = store.get_all_dtos();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].id, p.id);
    }
}