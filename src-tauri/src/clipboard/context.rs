#[cfg(target_os = "windows")]
pub fn build_image_context() -> Option<String> {
    let win_title = get_active_window_title();
    let html_alt = get_clipboard_html_alt();

    let combined = match (html_alt, win_title) {
        (Some(alt), Some(win)) => {
            let alt_low = alt.to_lowercase();
            let win_low = win.to_lowercase();
            if win_low.contains(&alt_low) {
                win
            } else if alt_low.contains(&win_low) {
                alt
            } else {
                format!("{alt} · {win}")
            }
        }
        (Some(alt), None) => alt,
        (None, Some(win)) => win,
        (None, None) => return None,
    };

    let clean = truncate_clean(&combined, 75);
    if clean.is_empty() {
        None
    } else {
        Some(clean)
    }
}

#[cfg(not(target_os = "windows"))]
pub fn build_image_context() -> Option<String> {
    None
}

fn truncate_clean(text: &str, max_chars: usize) -> String {
    let trimmed = text.trim();
    if trimmed.chars().count() > max_chars {
        let cut: String = trimmed.chars().take(max_chars).collect();
        format!("{cut}...")
    } else {
        trimmed.to_string()
    }
}

#[cfg(target_os = "windows")]
fn get_active_window_title() -> Option<String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW};

    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_null() {
        return None;
    }

    let mut buf = [0u16; 512];
    let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    if len <= 0 {
        return None;
    }

    let raw = String::from_utf16_lossy(&buf[..len as usize]);
    let cleaned = clean_window_title(&raw);
    if cleaned.is_empty() || cleaned.eq_ignore_ascii_case("ClipStack") {
        None
    } else {
        Some(cleaned)
    }
}

#[cfg(target_os = "windows")]
fn clean_window_title(raw: &str) -> String {
    let mut s = raw.replace('\u{200b}', "").trim().to_string();

    let suffixes = [
        " - Personal: Microsoft Edge",
        " - Trabajo: Microsoft Edge",
        " - Microsoft Edge",
        " - Google Chrome",
        " - Mozilla Firefox",
        " - Brave",
        " - Opera",
    ];
    for suffix in suffixes {
        if let Some(idx) = s.rfind(suffix) {
            s.truncate(idx);
            break;
        }
    }

    // Limpiar " y X páginas más" que agrega Edge
    if let Some(idx) = s.rfind(" y ") {
        let tail = &s[idx..];
        if tail.contains("página") && tail.contains("más") {
            s.truncate(idx);
        }
    }

    let trimmed = s.trim();
    if trimmed.eq_ignore_ascii_case("Snipping Tool")
        || trimmed.eq_ignore_ascii_case("Recortes")
        || trimmed.eq_ignore_ascii_case("Herramienta Recortes")
        || trimmed.eq_ignore_ascii_case("Screen Snipping")
    {
        return String::from("Captura de pantalla");
    }

    truncate_clean(trimmed, 70)
}

#[cfg(target_os = "windows")]
fn get_clipboard_html_alt() -> Option<String> {
    use windows_sys::Win32::Foundation::{HGLOBAL, HWND};
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
        RegisterClipboardFormatW,
    };
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};

    let format_name: Vec<u16> = "HTML Format"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let fmt = unsafe { RegisterClipboardFormatW(format_name.as_ptr()) };
    if fmt == 0 || unsafe { IsClipboardFormatAvailable(fmt) } == 0 {
        return None;
    }

    let html = unsafe {
        let null_hwnd: HWND = std::ptr::null_mut();
        if OpenClipboard(null_hwnd) == 0 {
            return None;
        }

        let extracted = (|| {
            let handle = GetClipboardData(fmt);
            if handle.is_null() {
                return None;
            }
            let hglobal: HGLOBAL = handle as HGLOBAL;
            let size = GlobalSize(hglobal);
            if size == 0 || size > 512 * 1024 {
                return None;
            }
            let ptr = GlobalLock(hglobal);
            if ptr.is_null() {
                return None;
            }
            let slice = std::slice::from_raw_parts(ptr as *const u8, size);
            let text = String::from_utf8_lossy(slice)
                .trim_end_matches('\0')
                .to_string();
            GlobalUnlock(hglobal);
            Some(text)
        })();

        CloseClipboard();
        extracted
    }?;

    extract_img_alt(&html)
}

#[cfg(target_os = "windows")]
fn extract_img_alt(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let img_start = lower.find("<img")?;
    let img_end_rel = lower[img_start..].find('>')?;
    let img_tag = &html[img_start..img_start + img_end_rel];
    let img_tag_low = &lower[img_start..img_start + img_end_rel];

    let (val_start, quote) = if let Some(idx) = img_tag_low.find("alt=\"") {
        (idx + 5, '"')
    } else if let Some(idx) = img_tag_low.find("alt='") {
        (idx + 5, '\'')
    } else {
        return None;
    };

    let rest = &img_tag[val_start..];
    let val_end = rest.find(quote)?;
    let raw_alt = rest[..val_end]
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .trim()
        .to_string();

    let low = raw_alt.to_lowercase();
    if raw_alt.chars().count() < 2
        || low == "image"
        || low == "imagen"
        || low == "photo"
        || low == "foto"
        || low.starts_with("http")
    {
        return None;
    }

    Some(raw_alt)
}