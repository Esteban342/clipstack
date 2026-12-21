use crate::storage::manager::{ClipKind, StoredClip};
use serde::{Deserialize, Serialize};
use std::collections::{HashSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedClip {
    pub id: u64,
    pub kind: ClipKind,
    pub pinned: bool,
    pub source_title: Option<String>,
    pub custom_label: Option<String>,
    pub ocr_text: Option<String>,
    pub text: Option<String>,
    pub image_file: Option<String>,
    pub thumbnail_base64: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PersistedHistory {
    pub next_id: u64,
    pub items: Vec<PersistedClip>,
}

fn images_dir(base_dir: &Path) -> PathBuf {
    base_dir.join("images")
}

fn history_path(base_dir: &Path) -> PathBuf {
    base_dir.join("history.json")
}

pub fn init_storage_dirs(base_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(images_dir(base_dir))
        .map_err(|e| format!("No se pudo crear carpeta de datos: {e}"))
}

pub fn save_image_file(base_dir: &Path, id: u64, png_bytes: &[u8]) -> Result<String, String> {
    init_storage_dirs(base_dir)?;
    let filename = format!("clip_{id}.png");
    let path = images_dir(base_dir).join(&filename);
    fs::write(&path, png_bytes).map_err(|e| format!("No se pudo guardar imagen en disco: {e}"))?;
    Ok(filename)
}

/// Guarda el historial de forma atómica (primero .tmp y luego renombra)
/// y elimina del disco las imágenes .png que ya no están en la lista.
pub fn save_history(
    base_dir: &Path,
    next_id: u64,
    items: &VecDeque<StoredClip>,
) -> Result<(), String> {
    init_storage_dirs(base_dir)?;

    let mut active_files = HashSet::new();
    let mut persisted_items = Vec::with_capacity(items.len());

    for clip in items {
        let image_file = if clip.kind == ClipKind::Image {
            let filename = format!("clip_{}.png", clip.id);
            let full_path = images_dir(base_dir).join(&filename);
            if !full_path.exists()
                && let Some(bytes) = clip.image_png.as_deref()
            {
                let _ = fs::write(&full_path, bytes);
            }
            active_files.insert(filename.clone());
            Some(filename)
        } else {
            None
        };

        persisted_items.push(PersistedClip {
            id: clip.id,
            kind: clip.kind.clone(),
            pinned: clip.pinned,
            source_title: clip.source_title.clone(),
            custom_label: clip.custom_label.clone(),
            ocr_text: clip.ocr_text.clone(),
            text: clip.text.clone(),
            image_file,
            thumbnail_base64: clip.thumbnail_base64.clone(),
            width: clip.width,
            height: clip.height,
        });
    }

    let payload = PersistedHistory {
        next_id,
        items: persisted_items,
    };

    let json = serde_json::to_string_pretty(&payload)
        .map_err(|e| format!("Error serializando historial: {e}"))?;

    let tmp_path = base_dir.join("history.json.tmp");
    let final_path = history_path(base_dir);
    fs::write(&tmp_path, json).map_err(|e| format!("Error escribiendo historial temporal: {e}"))?;
    fs::rename(&tmp_path, &final_path)
        .map_err(|e| format!("Error guardando historial en disco: {e}"))?;

    // Borrar archivos .png huérfanos que ya se eliminaron o salieron del historial
    if let Ok(entries) = fs::read_dir(images_dir(base_dir)) {
        for entry in entries.flatten() {
            if let Some(name) = entry.file_name().to_str()
                && !active_files.contains(name)
            {
                let _ = fs::remove_file(entry.path());
            }
        }
    }

    Ok(())
}

/// Carga el historial y los archivos .png al iniciar ClipStack
pub fn load_history(base_dir: &Path) -> (u64, VecDeque<StoredClip>) {
    let path = history_path(base_dir);
    let Ok(raw) = fs::read_to_string(&path) else {
        return (1, VecDeque::new());
    };

    let Ok(parsed) = serde_json::from_str::<PersistedHistory>(&raw) else {
        return (1, VecDeque::new());
    };

    let mut items = VecDeque::with_capacity(parsed.items.len());
    let mut max_id = 0u64;

    for p in parsed.items {
        max_id = max_id.max(p.id);

        let image_png = if p.kind == ClipKind::Image {
            let Some(filename) = p.image_file.as_deref() else {
                continue;
            };
            let img_path = images_dir(base_dir).join(filename);
            match fs::read(&img_path) {
                Ok(bytes) => Some(bytes),
                Err(_) => continue,
            }
        } else {
            None
        };

        items.push_back(StoredClip {
            id: p.id,
            kind: p.kind,
            pinned: p.pinned,
            source_title: p.source_title,
            custom_label: p.custom_label,
            ocr_text: p.ocr_text,
            text: p.text,
            image_png,
            thumbnail_base64: p.thumbnail_base64,
            width: p.width,
            height: p.height,
        });
    }

    let next_id = parsed.next_id.max(max_id + 1).max(1);
    (next_id, items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_loads_and_cleans_orphan_images() {
        let test_dir = std::env::temp_dir().join("clipstack_persistence_test");
        let _ = fs::remove_dir_all(&test_dir);
        init_storage_dirs(&test_dir).unwrap();

        let png_bytes = vec![137, 80, 78, 71, 1, 2, 3, 4];
        save_image_file(&test_dir, 10, &png_bytes).unwrap();
        // Archivo huérfano que debería borrarse automáticamente al guardar
        save_image_file(&test_dir, 99, &png_bytes).unwrap();

        let mut items = VecDeque::new();
        items.push_back(StoredClip {
            id: 10,
            kind: ClipKind::Image,
            pinned: true,
            source_title: Some("Prueba".into()),
            custom_label: None,
            ocr_text: Some("hola".into()),
            text: None,
            image_png: Some(png_bytes.clone()),
            thumbnail_base64: Some("data:image/png;base64,AA==".into()),
            width: Some(100),
            height: Some(100),
        });

        save_history(&test_dir, 11, &items).unwrap();

        assert!(images_dir(&test_dir).join("clip_10.png").exists());
        assert!(!images_dir(&test_dir).join("clip_99.png").exists());

        let (next_id, loaded) = load_history(&test_dir);
        assert_eq!(next_id, 11);
        assert_eq!(loaded.len(), 1);
        assert!(loaded[0].pinned);
        assert_eq!(loaded[0].ocr_text.as_deref(), Some("hola"));
        assert_eq!(loaded[0].image_png.as_deref(), Some(png_bytes.as_slice()));

        let _ = fs::remove_dir_all(&test_dir);
    }
}