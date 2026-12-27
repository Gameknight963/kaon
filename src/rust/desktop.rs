use super::*;
use blitz_shell::Window as NativeWindow;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

#[cfg(any(windows, target_os = "macos"))]
unsafe extern "C" {
    fn KaonDesktop_SetOwner(handle: *mut c_void, owner: *mut c_void);
    fn KaonDesktop_SetOpacity(handle: *mut c_void, opacity: f64) -> bool;
    #[cfg(windows)]
    fn KaonDesktop_SetEnabled(handle: *mut c_void, enabled: bool);
}

#[cfg(any(windows, target_os = "macos"))]
fn handle(window: &dyn NativeWindow) -> Option<*mut c_void> {
    match window.window_handle().ok()?.as_raw() {
        #[cfg(windows)]
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as *mut c_void),
        #[cfg(target_os = "macos")]
        RawWindowHandle::AppKit(h) => Some(h.ns_view.as_ptr()),
        _ => None,
    }
}

#[cfg(target_os = "linux")]
fn x11_property(
    window: &dyn NativeWindow,
    name: &CStr,
    ty: std::ffi::c_ulong,
    value: Option<std::ffi::c_ulong>,
) -> bool {
    use raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
    use std::ffi::c_ulong;
    unsafe extern "C" {
        fn KaonDesktop_SetX11Property(
            display: *mut c_void,
            window: c_ulong,
            name: *const c_char,
            ty: c_ulong,
            value: c_ulong,
            remove: bool,
        ) -> bool;
    }
    let (Ok(display), Ok(handle)) = (window.display_handle(), window.window_handle()) else {
        return false;
    };
    let (RawDisplayHandle::Xlib(display), RawWindowHandle::Xlib(h)) =
        (display.as_raw(), handle.as_raw())
    else {
        return false;
    };
    let Some(display) = display.display else {
        return false;
    };
    unsafe {
        KaonDesktop_SetX11Property(
            display.as_ptr(),
            h.window,
            name.as_ptr(),
            ty,
            value.unwrap_or_default(),
            value.is_none(),
        )
    }
}

pub(super) fn opacity(window: &dyn NativeWindow, value: f64) -> bool {
    #[cfg(any(windows, target_os = "macos"))]
    if let Some(raw) = handle(window) {
        return unsafe { KaonDesktop_SetOpacity(raw, value) };
    }
    #[cfg(target_os = "linux")]
    return x11_property(
        window,
        c"_NET_WM_WINDOW_OPACITY",
        6,
        Some((value * u32::MAX as f64).round() as _),
    );
    #[cfg(not(target_os = "linux"))]
    false
}

pub(super) fn sync_owners() {
    let changes = APP.with_borrow_mut(|a| {
        let mut changes = Vec::new();
        for (&id, window) in &a.windows {
            let Some(native) = &window.view.native else {
                continue;
            };
            let owner = a
                .windows
                .get(&window.view.owner)
                .and_then(|w| w.view.native.clone());
            let relation = (owner.as_ref().map(|_| window.view.owner), a.disabled(id));
            if relation != window.view.applied {
                changes.push((id, native.clone(), owner, relation));
            }
        }
        for (id, _, _, relation) in &changes {
            a.windows.get_mut(id).unwrap().view.applied = *relation;
        }
        changes
    });
    for (_, window, owner, (_, _disabled)) in changes {
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(raw) = handle(window.as_ref()) {
            let parent = owner.as_deref().and_then(handle).unwrap_or_default();
            unsafe {
                KaonDesktop_SetOwner(raw, parent);
                #[cfg(windows)]
                KaonDesktop_SetEnabled(raw, !_disabled);
            }
        }
        #[cfg(target_os = "linux")]
        {
            let parent = owner.and_then(|w| match w.window_handle().ok()?.as_raw() {
                RawWindowHandle::Xlib(h) => Some(h.window),
                _ => None,
            });
            x11_property(window.as_ref(), c"WM_TRANSIENT_FOR", 33, parent);
        }
    }
}

// Called only for a resolved HTTP(S) URL after the link handler declined it.
// Pass the URL as one argument, without interpreting it as a shell command.
pub(super) fn open_browser(url: &str) {
    #[cfg(windows)]
    {
        unsafe extern "C" {
            fn KaonDesktop_OpenBrowser(url: *const u16);
        }
        let wide: Vec<u16> = url.encode_utf16().chain([0]).collect();
        unsafe {
            KaonDesktop_OpenBrowser(wide.as_ptr());
        }
    }
    #[cfg(not(windows))]
    {
        let program = if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        };
        if let Ok(mut child) = std::process::Command::new(program).arg(url).spawn() {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
        }
    }
}
