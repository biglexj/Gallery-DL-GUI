//! Captura exclusiva del cliente de la ventana actual y desenfoque en RAM para fondos modales.

use gpui::{RenderImage, Window};
use std::sync::Arc;

/// Captura y desenfoca síncronamente la ventana cliente para que el primer frame modal ya salga difuminado.
pub fn capture(window: &Window) -> Option<Arc<RenderImage>> {
    capture_client_downscaled(window).and_then(blur_downscaled)
}

/// Normaliza alfa y aplica desenfoque rápido en RAM sobre una captura ya reducida (en BGRA para GPUI).
fn blur_downscaled(mut small: image::RgbaImage) -> Option<Arc<RenderImage>> {
    let mut has_content = false;
    for pixel in small.pixels_mut() {
        has_content |= pixel[0] != 0 || pixel[1] != 0 || pixel[2] != 0;
        pixel[3] = 255;
    }
    if !has_content {
        return None;
    }

    let blurred = image::imageops::fast_blur(&small, 7.5);
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(blurred)])))
}

#[cfg(target_os = "windows")]
fn capture_client_downscaled(window: &Window) -> Option<image::RgbaImage> {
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
        let sw = (w / 4).max(1);
        let sh = (h / 4).max(1);

        let dc = GetDC(Some(hwnd));
        if dc.0.is_null() {
            return None;
        }
        let src_dc = CreateCompatibleDC(Some(dc));
        if src_dc.0.is_null() {
            ReleaseDC(Some(hwnd), dc);
            return None;
        }
        let src_bmp = CreateCompatibleBitmap(dc, w, h);
        if src_bmp.0.is_null() {
            let _ = DeleteDC(src_dc);
            ReleaseDC(Some(hwnd), dc);
            return None;
        }
        let dst_dc = CreateCompatibleDC(Some(dc));
        if dst_dc.0.is_null() {
            let _ = DeleteObject(src_bmp.into());
            let _ = DeleteDC(src_dc);
            ReleaseDC(Some(hwnd), dc);
            return None;
        }
        let dst_bmp = CreateCompatibleBitmap(dc, sw, sh);
        if dst_bmp.0.is_null() {
            let _ = DeleteDC(dst_dc);
            let _ = DeleteObject(src_bmp.into());
            let _ = DeleteDC(src_dc);
            ReleaseDC(Some(hwnd), dc);
            return None;
        }

        let old_src = SelectObject(src_dc, src_bmp.into());
        let printed = PrintWindow(hwnd, src_dc, PRINT_WINDOW_FLAGS(3)).as_bool();
        let result = if printed {
            let old_dst = SelectObject(dst_dc, dst_bmp.into());
            SetStretchBltMode(dst_dc, HALFTONE);
            let _ = SetBrushOrgEx(dst_dc, 0, 0, None);
            let stretched = StretchBlt(dst_dc, 0, 0, sw, sh, Some(src_dc), 0, 0, w, h, SRCCOPY).as_bool();
            SelectObject(dst_dc, old_dst);
            if stretched {
                let mut info = BITMAPINFO::default();
                info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                info.bmiHeader.biWidth = sw;
                info.bmiHeader.biHeight = -sh;
                info.bmiHeader.biPlanes = 1;
                info.bmiHeader.biBitCount = 32;
                let mut pixels = vec![0u8; sw as usize * sh as usize * 4];
                let rows = GetDIBits(
                    dst_dc,
                    dst_bmp,
                    0,
                    sh as u32,
                    Some(pixels.as_mut_ptr().cast()),
                    &mut info,
                    DIB_RGB_COLORS,
                );
                (rows == sh)
                    .then(|| image::RgbaImage::from_raw(sw as u32, sh as u32, pixels))
                    .flatten()
            } else {
                None
            }
        } else {
            None
        };
        SelectObject(src_dc, old_src);

        let _ = DeleteObject(dst_bmp.into());
        let _ = DeleteDC(dst_dc);
        let _ = DeleteObject(src_bmp.into());
        let _ = DeleteDC(src_dc);
        ReleaseDC(Some(hwnd), dc);
        result
    }
}

#[cfg(not(target_os = "windows"))]
fn capture_client_downscaled(_: &Window) -> Option<image::RgbaImage> {
    None
}

#[cfg(test)]
mod tests {
    use super::blur_downscaled;
    use gpui::{DevicePixels, size};

    #[test]
    fn blur_downscaled_skips_all_black_frame() {
        let black = image::RgbaImage::new(16, 16);
        assert!(blur_downscaled(black).is_none());
    }

    #[test]
    fn blur_downscaled_produces_render_image_with_matching_size() {
        let frame = image::RgbaImage::from_pixel(32, 24, image::Rgba([20, 180, 160, 0]));
        let rendered = blur_downscaled(frame).expect("expected blurred render image");
        assert_eq!(rendered.size(0), size(DevicePixels(32), DevicePixels(24)));
    }
}
