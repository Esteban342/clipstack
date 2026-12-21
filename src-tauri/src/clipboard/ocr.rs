use image::DynamicImage;

/// Lee texto impreso/digital desde los bytes PNG de una imagen usando el OCR nativo de Windows 11.
/// Devuelve `None` si es una foto sin letras, muy pequeña, o si no hay idioma OCR instalado.
#[cfg(target_os = "windows")]
pub fn extract_text_from_png(png_bytes: &[u8]) -> Option<String> {
    use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Security::Cryptography::CryptographicBuffer;
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

    // 1. Decodificamos el PNG en memoria y descartamos imágenes diminutas (<40 px)
    let dyn_img: DynamicImage = image::load_from_memory(png_bytes).ok()?;
    let (w, h) = (dyn_img.width(), dyn_img.height());
    if w < 40 || h < 40 {
        return None;
    }

    // 2. Inicializamos COM en este hilo secundario para poder llamar APIs modernas de Windows
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }

    // 3. Creamos el motor OCR con los idiomas de tu Windows 11
    let engine = OcrEngine::TryCreateFromUserProfileLanguages().ok()?;
    let max_dim = OcrEngine::MaxImageDimension().unwrap_or(2600);

    // Si la captura es enorme (ej. 4K), la reducimos proporcionalmente al límite del motor
    let prepared = if w > max_dim || h > max_dim {
        dyn_img.thumbnail(max_dim, max_dim)
    } else {
        dyn_img
    };

    // 4. Windows OCR exige píxeles en orden BGRA (Azul-Verde-Rojo-Alfa), no RGBA
    let rgba = prepared.to_rgba8();
    let (pw, ph) = (rgba.width(), rgba.height());
    let mut bgra = rgba.into_raw();
    for pixel in bgra.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2); // Intercambia Rojo y Azul
    }

    // 5. Pasamos los bytes al Bitmap de Windows y ejecutamos el reconocimiento
    let buffer = CryptographicBuffer::CreateFromByteArray(&bgra).ok()?;
    let raw_bmp = SoftwareBitmap::CreateCopyFromBuffer(
        &buffer,
        BitmapPixelFormat::Bgra8,
        pw as i32,
        ph as i32,
    )
    .ok()?;
    let bitmap =
        SoftwareBitmap::ConvertWithAlpha(&raw_bmp, BitmapPixelFormat::Bgra8, BitmapAlphaMode::Premultiplied)
            .ok()?;

    let result = engine.RecognizeAsync(&bitmap).ok()?.join().ok()?;
    let htext = result.Text().ok()?;
    let text = String::from_utf16_lossy(&htext);
    let trimmed = text.trim().to_string();

    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

#[cfg(not(target_os = "windows"))]
pub fn extract_text_from_png(_png_bytes: &[u8]) -> Option<String> {
    None
}