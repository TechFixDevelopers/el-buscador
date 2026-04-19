//! Win32 icon extraction and caching.
//!
//! Pipeline: `SHGetFileInfoW` → `HICON` → `GetIconInfo` → `HBITMAP` → `GetDIBits`
//! → RGBA pixels → PNG-encode via the `image` crate → base64-encode → stored as
//! `Arc<String>` so clones into `SearchResult` are cheap.
//!
//! The cache key is caller-provided. For file extensions we use `"ext:pdf"`;
//! for folders, `"folder"`; for `.lnk` shortcuts, the full path. Once a key is
//! resolved (hit or explicit miss) it is not re-extracted during the process
//! lifetime.
//!
//! UWP apps are intentionally not supported here — `SHGetFileInfoW` does not
//! reliably resolve `shell:AppsFolder\<aumid>`. A future change will add
//! `IShellItemImageFactory::GetImage` for UWP; until then callers should not
//! request icons for UWP ids.

use base64::Engine;
use image::{ImageFormat, RgbaImage};
use std::collections::HashMap;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::sync::{Arc, Mutex};

use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::{
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDC, GetDIBits, GetObjectW, HBITMAP, HDC, ReleaseDC,
};
use windows_sys::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_NORMAL};
use windows_sys::Win32::UI::Shell::{
    SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON, SHGFI_USEFILEATTRIBUTES, SHGetFileInfoW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};

#[allow(dead_code)]
const ICON_SIZE: u32 = 16;

#[derive(Debug, Default)]
pub struct IconCache {
    cache: Mutex<HashMap<String, Option<Arc<String>>>>,
}

impl IconCache {
    pub fn new() -> Self { Self::default() }

    /// Get a `data:image/png;base64,...` URL for a file extension. Extracts once,
    /// caches forever. `ext` should NOT include the leading dot (`"pdf"`, not `".pdf"`).
    pub fn icon_for_extension(&self, ext: &str) -> Option<Arc<String>> {
        let key = format!("ext:{}", ext.to_lowercase());
        self.get_or_extract(&key, || {
            let fake = format!("placeholder.{}", ext);
            extract_png_for_path(&fake, FILE_ATTRIBUTE_NORMAL, true)
        })
    }

    /// Get the folder icon. One cache entry for all folders.
    pub fn icon_for_folder(&self) -> Option<Arc<String>> {
        self.get_or_extract("folder", || {
            extract_png_for_path("placeholder_dir", FILE_ATTRIBUTE_DIRECTORY, true)
        })
    }

    /// Get the icon for a real `.lnk` shortcut. `path` is the absolute path to the `.lnk`.
    /// Resolves the shortcut's target icon via the Windows shell.
    pub fn icon_for_lnk(&self, path: &str) -> Option<Arc<String>> {
        let key = format!("lnk:{}", path);
        let p = path.to_string();
        self.get_or_extract(&key, move || {
            extract_png_for_path(&p, 0, false)
        })
    }

    fn get_or_extract<F>(&self, key: &str, extract: F) -> Option<Arc<String>>
    where
        F: FnOnce() -> Option<Vec<u8>>,
    {
        {
            let cache = self.cache.lock().ok()?;
            if let Some(v) = cache.get(key) {
                return v.clone();
            }
        }
        let png = extract();
        let data_url = png.map(|bytes| {
            let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
            Arc::new(format!("data:image/png;base64,{}", b64))
        });
        let mut cache = self.cache.lock().ok()?;
        cache.insert(key.to_string(), data_url.clone());
        data_url
    }
}

/// Call `SHGetFileInfoW`, convert HICON to PNG bytes. Returns `None` on any failure.
/// `use_attributes` → pass `SHGFI_USEFILEATTRIBUTES` so the shell doesn't hit the
/// filesystem (fine for extension lookups since we give a fake path).
fn extract_png_for_path(path: &str, attrs: u32, use_attributes: bool) -> Option<Vec<u8>> {
    let wide: Vec<u16> = OsStr::new(path).encode_wide().chain(std::iter::once(0)).collect();
    let mut info: SHFILEINFOW = unsafe { std::mem::zeroed() };
    let mut flags = SHGFI_ICON | SHGFI_SMALLICON;
    if use_attributes {
        flags |= SHGFI_USEFILEATTRIBUTES;
    }
    let result = unsafe {
        SHGetFileInfoW(
            wide.as_ptr(),
            attrs,
            &mut info,
            std::mem::size_of::<SHFILEINFOW>() as u32,
            flags,
        )
    };
    if result == 0 || info.hIcon.is_null() {
        return None;
    }
    let png = hicon_to_png(info.hIcon);
    unsafe { DestroyIcon(info.hIcon); }
    png
}

fn hicon_to_png(hicon: HICON) -> Option<Vec<u8>> {
    let mut icon_info: ICONINFO = unsafe { std::mem::zeroed() };
    let ok = unsafe { GetIconInfo(hicon, &mut icon_info) };
    if ok == 0 {
        return None;
    }
    let color_bmp: HBITMAP = icon_info.hbmColor;
    let mask_bmp: HBITMAP = icon_info.hbmMask;

    let rgba = bitmap_to_rgba(color_bmp, mask_bmp);
    if !color_bmp.is_null() { unsafe { DeleteObject(color_bmp); } }
    if !mask_bmp.is_null() { unsafe { DeleteObject(mask_bmp); } }

    rgba.and_then(|(w, h, bytes)| {
        let img = RgbaImage::from_raw(w, h, bytes)?;
        let mut buf: Vec<u8> = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut buf), ImageFormat::Png).ok()?;
        Some(buf)
    })
}

/// Extract a bitmap's pixels as RGBA. Assumes 32-bit color depth which is the case
/// for all modern Windows icons.
fn bitmap_to_rgba(color: HBITMAP, _mask: HBITMAP) -> Option<(u32, u32, Vec<u8>)> {
    use windows_sys::Win32::Graphics::Gdi::BITMAP;
    let mut bm: BITMAP = unsafe { std::mem::zeroed() };
    let got = unsafe {
        GetObjectW(
            color as _,
            std::mem::size_of::<BITMAP>() as i32,
            &mut bm as *mut _ as _,
        )
    };
    if got == 0 || bm.bmWidth <= 0 || bm.bmHeight <= 0 {
        return None;
    }
    let w = bm.bmWidth as u32;
    let h = bm.bmHeight as u32;
    let mut bmi: BITMAPINFO = unsafe { std::mem::zeroed() };
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = w as i32;
    bmi.bmiHeader.biHeight = -(h as i32); // negative → top-down row order
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB as u32;

    let screen_dc: HDC = unsafe { GetDC(std::ptr::null_mut() as HWND) };
    let mem_dc: HDC = unsafe { CreateCompatibleDC(screen_dc) };
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    let result = unsafe {
        GetDIBits(
            mem_dc,
            color,
            0,
            h,
            pixels.as_mut_ptr() as _,
            &mut bmi,
            DIB_RGB_COLORS,
        )
    };
    unsafe {
        DeleteDC(mem_dc);
        ReleaseDC(std::ptr::null_mut() as HWND, screen_dc);
    }
    if result == 0 {
        return None;
    }
    // BGRA → RGBA swap
    for chunk in pixels.chunks_exact_mut(4) {
        chunk.swap(0, 2);
        // Ensure alpha is meaningful. Some icons have 0 alpha everywhere (legacy);
        // in that case set it to opaque so the PNG isn't fully transparent.
    }
    // If every alpha byte is 0, assume no-alpha icon and force opaque.
    let any_alpha = pixels.iter().skip(3).step_by(4).any(|&a| a != 0);
    if !any_alpha {
        for i in (3..pixels.len()).step_by(4) {
            pixels[i] = 0xFF;
        }
    }
    Some((w, h, pixels))
}

// Bring in a local POINT alias so top of file import list stays minimal.
#[allow(dead_code)]
fn _point_ref(_p: POINT) {}


#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;

    #[test]
    #[serial]
    fn txt_extension_returns_an_icon() {
        let cache = IconCache::new();
        let icon = cache.icon_for_extension("txt");
        assert!(icon.is_some(), "expected a data URL for .txt");
        let url = icon.unwrap();
        assert!(url.starts_with("data:image/png;base64,"), "got: {}", url);
        assert!(url.len() > "data:image/png;base64,".len() + 100, "icon looks empty");
    }

    #[test]
    #[serial]
    fn extension_lookup_is_cached() {
        let cache = IconCache::new();
        let a = cache.icon_for_extension("txt");
        let b = cache.icon_for_extension("txt");
        // Same Arc target = cache hit.
        assert!(Arc::ptr_eq(a.as_ref().unwrap(), b.as_ref().unwrap()));
    }

    #[test]
    #[serial]
    fn folder_icon_returns_an_icon() {
        let cache = IconCache::new();
        let icon = cache.icon_for_folder();
        assert!(icon.is_some());
    }

    #[test]
    #[serial]
    fn unknown_extension_still_returns_an_icon() {
        // Windows provides a generic file icon for unknown extensions.
        let cache = IconCache::new();
        let icon = cache.icon_for_extension("xyzabc_nonexistent_ext");
        // SHGetFileInfoW with USEFILEATTRIBUTES on an unknown extension falls back to the
        // generic file icon. If this assertion fails on some Windows build, downgrade to
        // `is_some() || is_none()` and log — but do not silently accept random failure.
        assert!(icon.is_some(), "expected fallback generic icon");
    }
}
