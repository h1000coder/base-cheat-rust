use raw_window_handle::RawWindowHandle;
use windows::{Win32::{Foundation::{COLORREF, HWND, RECT}, UI::WindowsAndMessaging::{FindWindowW, GWL_EXSTYLE, GetWindowLongPtrW, GetWindowRect, HWND_TOPMOST, LWA_ALPHA, SWP_NOACTIVATE, SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos, WS_EX_LAYERED, WS_EX_TRANSPARENT}}};
use windows::core::PCWSTR;
use raw_window_handle::HasRawWindowHandle;




pub fn find_window(title: &str) -> HWND {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = std::ffi::OsStr::new(title)
    .encode_wide()
    .chain(Some(0))
    .collect();
    
    unsafe { FindWindowW(None, PCWSTR(wide.as_ptr())) }
}   

pub fn get_rect(hwnd: HWND) -> RECT {
    let mut rect = RECT::default();
    unsafe {
         let _ = GetWindowRect(hwnd, &mut rect); 
        }
    rect
}

pub fn move_overlay(hwnd_overlay: HWND, rect: RECT) {
    unsafe {
        let _ = SetWindowPos(
            hwnd_overlay,
            HWND_TOPMOST,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            SWP_NOACTIVATE ,
        );
    }
}

pub fn get_hwnd(window: &glutin::window::Window) -> HWND {
    match window.raw_window_handle() {
        RawWindowHandle::Win32(handle) => HWND(handle.hwnd as isize),
        _ => panic!("Not running on Windows"),
    }
    
}

pub fn make_overlay(hwnd: HWND) {
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);

        SetWindowLongPtrW(
            hwnd,
            GWL_EXSTYLE,
            style
                | WS_EX_LAYERED.0 as isize
                | WS_EX_TRANSPARENT.0 as isize
                ,
        );

        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
    }
}
pub fn set_click_through(hwnd: HWND, enable: bool) {
    unsafe {
        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        if ex_style == 0 {return;}

        let new_style = if enable {
            ex_style | WS_EX_LAYERED.0 as isize | WS_EX_TRANSPARENT.0 as isize
        } else {
            ex_style & !(WS_EX_TRANSPARENT.0 as isize)
        };

        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new_style);

    }
}

