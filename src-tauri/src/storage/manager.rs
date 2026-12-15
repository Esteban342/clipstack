use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const MAX_ITEMS: usize = 20;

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
                let single_line = t.trim().replace("\r\n", " ").replace('\n', " ");
                let preview = if single_line.chars().count() > 100 {
                    let cut: String = single_line.chars().take(100).collect();
                    format!("{cut}...")
                } else {
                    single_line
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
                let label = match (self.width, self.height) {
                    (Some(w), Some(h)) => format!("Imagen {w}×{h}"),
                    _ => String::from("Imagen"),
                };
                (label, String::new())
            }
        };

        ClipItemDto {
            id: self.id,
            kind: self.kind.clone(),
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
    pub active_index: usize,
}

pub struct ClipboardStore {
    pub inner: Mutex<ClipboardStoreInner>,
}

impl ClipboardStore {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(ClipboardStoreInner {
                items: VecDeque::with_capacity(MAX_ITEMS),
                next_id: 1,
                ignore_until: None,
                active_index: 0,
            }),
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

    pub fn add_text(&self, text: String) -> Option<ClipItemDto> {
        let mut guard = self.inner.lock().ok()?;

        if let Some(until) = guard.ignore_until {
            if Instant::now() < until {
                return None;
            }
            guard.ignore_until = None;
        }

        if text.trim().is_empty() {
            return None;
        }

        if let Some(first) = guard.items.front() {
            if first.kind == ClipKind::Text && first.text.as_deref() == Some(&text) {
                return None;
            }
        }

        let id = guard.next_id;
        guard.next_id += 1;

        let clip = StoredClip {
            id,
            kind: ClipKind::Text,
            text: Some(text),
            image_png: None,
            thumbnail_base64: None,
            width: None,
            height: None,
        };

        let dto = clip.to_dto();
        guard.items.push_front(clip);
        guard.active_index = 0;

        if guard.items.len() > MAX_ITEMS {
            guard.items.pop_back();
        }

        Some(dto)
    }

    pub fn add_image(
        &self,
        image_png: Vec<u8>,
        thumbnail_base64: String,
        width: u32,
        height: u32,
    ) -> Option<ClipItemDto> {
        let mut guard = self.inner.lock().ok()?;

        if let Some(until) = guard.ignore_until {
            if Instant::now() < until {
                return None;
            }
            guard.ignore_until = None;
        }

        if let Some(first) = guard.items.front() {
            if first.kind == ClipKind::Image && first.image_png.as_deref() == Some(&image_png) {
                return None;
            }
        }

        let id = guard.next_id;
        guard.next_id += 1;

        let clip = StoredClip {
            id,
            kind: ClipKind::Image,
            text: None,
            image_png: Some(image_png),
            thumbnail_base64: Some(thumbnail_base64),
            width: Some(width),
            height: Some(height),
        };

        let dto = clip.to_dto();
        guard.items.push_front(clip);
        guard.active_index = 0;

        if guard.items.len() > MAX_ITEMS {
            guard.items.pop_back();
        }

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
        let pos = guard.items.iter().position(|item| item.id == id)?;
        guard.active_index = pos;
        guard.items.get(pos).cloned()
    }

    pub fn step_and_get(&self, delta: isize) -> Option<(usize, StoredClip)> {
        let mut guard = self.inner.lock().ok()?;
        let len = guard.items.len();
        if len == 0 {
            return None;
        }

        let current = guard.active_index.min(len - 1) as isize;
        let next = (current + delta).rem_euclid(len as isize) as usize;
        guard.active_index = next;
        guard.items.get(next).cloned().map(|clip| (next, clip))
    }

    pub fn get_by_slot(&self, slot: usize) -> Option<StoredClip> {
        if slot == 0 {
            return None;
        }
        let mut guard = self.inner.lock().ok()?;
        let idx = slot - 1;
        let clip = guard.items.get(idx).cloned()?;
        guard.active_index = idx;
        Some(clip)
    }
}