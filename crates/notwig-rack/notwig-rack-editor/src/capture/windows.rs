//! Win32 screenshot capture through GDI.

use std::ffi::c_void;
use std::mem::size_of;

use notwig_rack_core::{Error, Result, WindowHandle};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits,
    ReleaseDC,
};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleBitmap, CreateCompatibleDC, HGDIOBJ, SelectObject,
};
use windows_sys::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetClientRect, PW_RENDERFULLCONTENT};
use winit::window::Window;

const PW_CLIENTONLY: PRINT_WINDOW_FLAGS = 1;

pub(crate) fn capture_png(window: &Window) -> Result<Vec<u8>> {
    let WindowHandle::HWND(handle) = crate::winit_window::parent_handle(window)? else {
        return Err(Error::Other("Win32 capture requires an HWND".into()));
    };
    let hwnd = handle as isize as HWND;
    let mut rect = windows_sys::Win32::Foundation::RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if unsafe { GetClientRect(hwnd, &raw mut rect) } == 0 {
        return Err(Error::Other("GetClientRect failed".into()));
    }
    let width = rect.right - rect.left;
    let height = rect.bottom - rect.top;
    if width <= 0 || height <= 0 {
        return Err(Error::Other("plugin editor window has zero size".into()));
    }

    let screen_dc = unsafe { GetDC(hwnd) };
    if screen_dc == 0 {
        return Err(Error::Other("GetDC failed".into()));
    }
    let memory_dc = unsafe { CreateCompatibleDC(screen_dc) };
    if memory_dc == 0 {
        unsafe { ReleaseDC(hwnd, screen_dc) };
        return Err(Error::Other("CreateCompatibleDC failed".into()));
    }
    let bitmap = unsafe { CreateCompatibleBitmap(screen_dc, width, height) };
    if bitmap == 0 {
        unsafe {
            DeleteDC(memory_dc);
            ReleaseDC(hwnd, screen_dc);
        }
        return Err(Error::Other("CreateCompatibleBitmap failed".into()));
    }
    let previous: HGDIOBJ = unsafe { SelectObject(memory_dc, bitmap as HGDIOBJ) };
    let printed = unsafe { PrintWindow(hwnd, memory_dc, PW_CLIENTONLY | PW_RENDERFULLCONTENT) };
    if printed == 0 {
        // Some plugins do not answer WM_PRINT. Blitting the client DC still
        // captures the host background and any GDI-painted child content.
        unsafe {
            windows_sys::Win32::Graphics::Gdi::BitBlt(
                memory_dc,
                0,
                0,
                width,
                height,
                screen_dc,
                0,
                0,
                windows_sys::Win32::Graphics::Gdi::SRCCOPY,
            );
        }
    }

    unsafe { windows_sys::Win32::Graphics::Gdi::GdiFlush() };
    let mut info = unsafe { std::mem::zeroed::<BITMAPINFO>() };
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: u32::try_from(size_of::<BITMAPINFOHEADER>()).unwrap_or(0),
        biWidth: width,
        biHeight: -height,
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB,
        biSizeImage: u32::try_from(width)
            .unwrap_or(0)
            .saturating_mul(u32::try_from(height).unwrap_or(0))
            .saturating_mul(4),
        biXPelsPerMeter: 0,
        biYPelsPerMeter: 0,
        biClrUsed: 0,
        biClrImportant: 0,
    };
    let mut bgra = vec![0_u8; (width as usize) * (height as usize) * 4];
    let lines = unsafe {
        GetDIBits(
            memory_dc,
            bitmap,
            0,
            u32::try_from(height).unwrap_or(0),
            bgra.as_mut_ptr().cast::<c_void>(),
            &raw mut info,
            DIB_RGB_COLORS,
        )
    };
    unsafe {
        if previous != 0 {
            SelectObject(memory_dc, previous);
        }
        DeleteObject(bitmap as HGDIOBJ);
        DeleteDC(memory_dc);
        ReleaseDC(hwnd, screen_dc);
    }
    if lines == 0 {
        return Err(Error::Other("GetDIBits failed".into()));
    }
    let mut rgb = Vec::with_capacity((width as usize) * (height as usize) * 3);
    for pixel in bgra.chunks_exact(4) {
        rgb.push(pixel[2]);
        rgb.push(pixel[1]);
        rgb.push(pixel[0]);
    }
    super::encode_rgb_png(
        u32::try_from(width).unwrap_or(0),
        u32::try_from(height).unwrap_or(0),
        rgb,
    )
}
