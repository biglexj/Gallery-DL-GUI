//! Captura exclusiva del cliente de la ventana actual y desenfoque en RAM para fondos modales.

use gpui::{Image, ImageFormat, Window};
use std::sync::Arc;

pub fn capture(window: &Window) -> Option<Arc<Image>> {
    let image = capture_client(window)?;
    let small = image::imageops::resize(
        &image,
        (image.width() / 4).max(1),
        (image.height() / 4).max(1),
        image::imageops::FilterType::Triangle,
    );
    let blurred = image::imageops::blur(&small, 7.5);
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(blurred)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .ok()?;
    Some(Arc::new(Image::from_bytes(
        ImageFormat::Png,
        bytes.into_inner(),
    )))
}

#[cfg(target_os = "windows")]
fn capture_client(window: &Window) -> Option<image::RgbaImage> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::{
        Foundation::{HWND, RECT},
        Graphics::Gdi::*,
        Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow},
        UI::WindowsAndMessaging::GetClientRect,
    };

    let Ok(RawWindowHandle::Win32(handle)) = HasWindowHandle::window_handle(window).map(|h| h.as_raw()) else {
        return None;
    };
    let hwnd = HWND(handle.hwnd.get() as *mut _);
    unsafe {
        let mut rect = RECT::default();
        GetClientRect(hwnd, &mut rect).ok()?;
        let (w, h) = (rect.right, rect.bottom);
        if w <= 0 || h <= 0 || w > 16384 || h > 16384 {
            return None;
        }
        let dc = GetDC(Some(hwnd));
        if dc.0.is_null() {
            return None;
        }
        let memory = CreateCompatibleDC(Some(dc));
        if memory.0.is_null() {
            ReleaseDC(Some(hwnd), dc);
            return None;
        }
        let bitmap = CreateCompatibleBitmap(dc, w, h);
        if bitmap.0.is_null() {
            let _ = DeleteDC(memory);
            ReleaseDC(Some(hwnd), dc);
            return None;
        }
        let old = SelectObject(memory, bitmap.into());
        let printed = PrintWindow(hwnd, memory, PRINT_WINDOW_FLAGS(3)).as_bool();
        SelectObject(memory, old);
        let result = if printed {
            let mut info = BITMAPINFO::default();
            info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = w;
            info.bmiHeader.biHeight = -h;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            let mut pixels = vec![0u8; w as usize * h as usize * 4];
            let rows = GetDIBits(
                memory,
                bitmap,
                0,
                h as u32,
                Some(pixels.as_mut_ptr().cast()),
                &mut info,
                DIB_RGB_COLORS,
            );
            if rows == h && pixels.chunks_exact(4).any(|p| p[0] != 0 || p[1] != 0 || p[2] != 0) {
                for pixel in pixels.chunks_exact_mut(4) {
                    pixel.swap(0, 2);
                    pixel[3] = 255;
                }
                image::RgbaImage::from_raw(w as u32, h as u32, pixels)
            } else {
                None
            }
        } else {
            None
        };
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(memory);
        ReleaseDC(Some(hwnd), dc);
        result
    }
}

#[cfg(not(target_os = "windows"))]
fn capture_client(_: &Window) -> Option<image::RgbaImage> {
    None
}
