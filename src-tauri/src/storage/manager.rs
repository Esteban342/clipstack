use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::sync::Mutex;

const MAX_ITEMS: usize = 15;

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

/// Versión ligera que enviaremos al Frontend (HTML/TypeScript)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipItemDto {
    pub id: u64,
    pub kind: ClipKind,
    pub text_preview: String,
    pub thumbnail_base64: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

impl StoredClip {
    pub fn to_dto(&self) -> ClipItemDto {
        let text_preview = match &self.text {
            Some(t) => {
                let single_line = t.trim().replace("\r\n", " ").replace('\n', " ");
                if single_line.chars().count() > 120 {
                    let cut: String = single_line.chars().take(120).collect();
                    format!("{cut}...")
                } else {
                    single_line
                }
            }
            None => String::from("[Imagen]"),
        };

        ClipItemDto {
            id: self.id,
            kind: self.kind.clone(),
            text_preview,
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

        // Evitar guardar duplicado si acabas de copiar exactamente lo mismo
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