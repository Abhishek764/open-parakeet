//! Windows-only touches: keep the overlay out of screen shares, and grab the
//! screen for "Analyze screen". Other systems get harmless fallbacks.

use std::path::{Path, PathBuf};

/// WDA_EXCLUDEFROMCAPTURE (0x11): shown on the monitor, left out of captures.
/// Needs Windows 10 build 19041 or newer.
pub const WDA_EXCLUDEFROMCAPTURE: u32 = 0x11;
pub const WDA_NONE: u32 = 0;

#[derive(Clone, Copy)]
pub struct Hwnd(pub isize);

#[cfg(windows)]
pub fn set_capture_hidden(hwnd: Hwnd, hidden: bool) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::SetWindowDisplayAffinity;
    let mode = if hidden { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE };
    // SAFETY: plain Win32 call on our own top-level window handle.
    unsafe { SetWindowDisplayAffinity(hwnd.0 as _, mode) != 0 }
}

#[cfg(not(windows))]
pub fn set_capture_hidden(_hwnd: Hwnd, _hidden: bool) -> bool {
    false
}

/// The release build is a GUI program, so it has no console of its own. For
/// command-line use (`--help`, `--ask`), attach to the terminal that started
/// it and turn on ANSI colour. Returns true when colour output will work.
#[cfg(windows)]
pub fn attach_console() -> bool {
    use windows_sys::Win32::System::Console::{
        AttachConsole, GetConsoleMode, GetStdHandle, SetConsoleMode, ATTACH_PARENT_PROCESS,
        ENABLE_VIRTUAL_TERMINAL_PROCESSING, STD_OUTPUT_HANDLE,
    };
    // SAFETY: plain Win32 console calls; failure (e.g. a console is already
    // attached in debug builds, or output is redirected) is harmless.
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
        let out = GetStdHandle(STD_OUTPUT_HANDLE);
        let mut mode = 0;
        if GetConsoleMode(out, &mut mode) == 0 {
            return false;
        }
        SetConsoleMode(out, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING) != 0
    }
}

#[cfg(not(windows))]
pub fn attach_console() -> bool {
    use std::io::IsTerminal;
    std::io::stdout().is_terminal()
}

/// A captured screen: physical pixels, RGBA.
pub struct Shot {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

impl Shot {
    /// Cut out a rectangle (physical pixels), clamped to the picture
    pub fn crop(&self, x: u32, y: u32, w: u32, h: u32) -> Shot {
        let x = x.min(self.w.saturating_sub(1));
        let y = y.min(self.h.saturating_sub(1));
        let w = w.min(self.w - x).max(1);
        let h = h.min(self.h - y).max(1);
        let mut buf = Vec::with_capacity((w * h * 4) as usize);
        for row in y..y + h {
            let start = ((row * self.w + x) * 4) as usize;
            buf.extend_from_slice(&self.rgba[start..start + (w * 4) as usize]);
        }
        Shot { w, h, rgba: buf }
    }

    pub fn save(&self, out: &Path) -> Result<PathBuf, String> {
        save_png(out, self.w, self.h, self.rgba.clone())
    }
}

/// Capture the whole primary screen.
/// With capture hiding on, the overlay itself is not in the picture.
#[cfg(windows)]
pub fn capture_screen() -> Result<Shot, String> {
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

    // SAFETY: standard GDI screen copy; every handle created here is released below.
    unsafe {
        let w = GetSystemMetrics(SM_CXSCREEN);
        let h = GetSystemMetrics(SM_CYSCREEN);
        if w <= 0 || h <= 0 {
            return Err("Could not read the screen size".into());
        }
        let screen = GetDC(std::ptr::null_mut());
        if screen.is_null() {
            return Err("Screen capture failed".into());
        }
        let mem = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(mem, bmp as _);
        let ok = BitBlt(mem, 0, 0, w, h, screen, 0, 0, SRCCOPY | CAPTUREBLT) != 0;

        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = w;
        info.bmiHeader.biHeight = -h; // top-down rows
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let mut buf = vec![0u8; (w as usize) * (h as usize) * 4];
        let lines = GetDIBits(
            mem,
            bmp,
            0,
            h as u32,
            buf.as_mut_ptr() as _,
            &mut info,
            DIB_RGB_COLORS,
        );

        SelectObject(mem, old);
        DeleteObject(bmp as _);
        DeleteDC(mem);
        ReleaseDC(std::ptr::null_mut(), screen);

        if !ok || lines == 0 {
            return Err("Screen capture failed".into());
        }
        for px in buf.chunks_exact_mut(4) {
            px.swap(0, 2); // BGRA -> RGBA
            px[3] = 255;
        }
        Ok(Shot { w: w as u32, h: h as u32, rgba: buf })
    }
}

#[cfg(not(windows))]
pub fn capture_screen() -> Result<Shot, String> {
    Err("Screen capture is only built for Windows in this version".into())
}

fn save_png(out: &Path, w: u32, h: u32, rgba: Vec<u8>) -> Result<PathBuf, String> {
    let img = image::RgbaImage::from_raw(w, h, rgba).ok_or("bad image size")?;
    if let Some(dir) = out.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    img.save(out).map_err(|e| format!("Could not save screenshot: {e}"))?;
    Ok(out.to_path_buf())
}
