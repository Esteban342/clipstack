use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Mutex;

const MAX_ITEMS: usize = 20;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ClipKind {
    Text,
    Image,
}

/// Lo que guardamos internamente en Rust (datos completos)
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

/// Versión que enviamos al Frontend (resumen para lista + texto completo para panel derecho)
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

                // Limitamos la vista previa a 6,000 caracteres para no alentar la UI
                // (al pegar siempre se usa el texto completo real guardado en StoredClip)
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
    pub ignore_next_change: bool,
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
                ignore_next_change: false,
            }),
        }
    }

    pub fn add_text(&self, text: String) -> Option<ClipItemDto> {
        let mut guard = self.inner.lock().ok()?;

        if guard.ignore_next_change {
            guard.ignore_next_change = false;
            return None;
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

        if guard.ignore_next_change {
            guard.ignore_next_change = false;
            return None;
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
        let guard = self.inner.lock().ok()?;
        guard.items.iter().find(|item| item.id == id).cloned()
    }

    pub fn set_ignore_next(&self, value: bool) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.ignore_next_change = value;
        }
    }
}