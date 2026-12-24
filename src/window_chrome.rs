//! Platform window-chrome synchronization.
//!
//! GPUI gives the window a native frame on Windows, and Windows paints that
//! frame from the OS theme rather than from the app. GitHub Desktop's title
//! bar is dark in both its themes, so without telling DWM about the selected
//! palette the light app would keep a bright system frame — the one piece of
//! chrome that did not follow the app.
//!
//! This module owns that bridge. It is a no-op away from Windows.

use gpui::Window;

use crate::ui::theme;

/// Apply the current palette's title-bar treatment to the native window, when
/// it changed since the last call.
pub fn apply(window: &Window) {
    #[cfg(target_os = "windows")]
    {
        use std::sync::atomic::{AtomicIsize, AtomicU8, Ordering};

        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows_sys::Win32::Graphics::Dwm::{
            DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute,
        };

        // One process holds one main window at a time; the HWND check also
        // covers the reopening path, which makes a fresh window.
        static LAST_HWND: AtomicIsize = AtomicIsize::new(0);
        static LAST_DARK: AtomicU8 = AtomicU8::new(2);

        // `Window::window_handle` is an inherent method returning GPUI's own
        // handle, so call the standard trait explicitly to get the raw HWND.
        let Ok(handle) = HasWindowHandle::window_handle(window) else {
            return;
        };
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return;
        };
        let hwnd = win32.hwnd.get();

        // GitHub Desktop's title bar is dark in both light and dark; Zed's
        // follows its appearance arm.
        let dark = theme::is_dark()
            || theme::theme_family() == theme::ThemeFamily::GitHubDesktop;
        let dark_u8 = u8::from(dark);

        if LAST_HWND.swap(hwnd, Ordering::Relaxed) == hwnd
            && LAST_DARK.load(Ordering::Relaxed) == dark_u8
        {
            return;
        }

        let value: i32 = i32::from(dark);
        unsafe {
            DwmSetWindowAttribute(
                hwnd as *mut core::ffi::c_void,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                &value as *const i32 as *const core::ffi::c_void,
                std::mem::size_of::<i32>() as u32,
            );
        }
        LAST_DARK.store(dark_u8, Ordering::Relaxed);
    }

    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
    }
}
