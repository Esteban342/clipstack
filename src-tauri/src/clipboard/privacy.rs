#[cfg(target_os = "windows")]
pub fn is_clipboard_private() -> bool {
    use windows_sys::Win32::Foundation::{HGLOBAL, HWND};
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
        RegisterClipboardFormatW,
    };
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};

    fn register_format(name: &str) -> Option<u32> {
        let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
        let fmt = unsafe { RegisterClipboardFormatW(wide.as_ptr()) };
        (fmt != 0).then_some(fmt)
    }

    fn has_format(name: &str) -> Option<u32> {
        let fmt = register_format(name)?;
        let avail = unsafe { IsClipboardFormatAvailable(fmt) };
        (avail != 0).then_some(fmt)
    }

    fn is_dword_zero(fmt: u32) -> bool {
        unsafe {
            let null_hwnd: HWND = std::ptr::null_mut();
            if OpenClipboard(null_hwnd) == 0 {
                return false;
            }
            let blocked = (|| {
                let handle = GetClipboardData(fmt);
                if handle.is_null() {
                    return false;
                }
                let hglobal: HGLOBAL = handle as HGLOBAL;
                let size = GlobalSize(hglobal);
                if size < 4 {
                    return false;
                }
                let ptr = GlobalLock(hglobal);
                if ptr.is_null() {
                    return false;
                }
                let bytes = std::slice::from_raw_parts(ptr as *const u8, 4);
                let result = bytes == [0, 0, 0, 0];
                GlobalUnlock(hglobal);
                result
            })();
            CloseClipboard();
            blocked
        }
    }

    // 1. Marcas de gestores de contraseñas que prohíben guardar la copia
    if has_format("ExcludeClipboardContentFromMonitorProcessing").is_some()
        || has_format("Clipboard Viewer Ignore").is_some()
    {
        return true;
    }

    // 2. Marca de Windows 10/11 (ej. Chrome Incógnito) cuando vale 0
    if let Some(fmt) = has_format("CanIncludeInClipboardHistory") {
        if is_dword_zero(fmt) {
            return true;
        }
    }

    false
}

#[cfg(not(target_os = "windows"))]
pub fn is_clipboard_private() -> bool {
    false
}