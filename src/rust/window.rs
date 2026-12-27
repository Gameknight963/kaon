use super::*;
use blitz_shell::Window as NativeWindow;
use dpi::{LogicalPosition, LogicalSize, PhysicalPosition, PhysicalSize, Size};
use winit_core::{monitor::Fullscreen, window::WindowLevel};

#[derive(Clone)]
pub(super) struct Settings {
    pub attributes: WindowAttributes,
    minimized: bool,
    ignore_mouse: bool,
    opacity: f64,
    pub icon: Option<std::sync::Arc<winit_core::icon::RgbaIcon>>,
}

impl Settings {
    pub fn new(title: &str) -> Self {
        Self {
            attributes: WindowAttributes::default()
                .with_title(title)
                .with_surface_size(LogicalSize::new(800., 600.)),
            minimized: false,
            ignore_mouse: false,
            opacity: 1.,
            icon: None,
        }
    }

    pub fn viewport(&self) -> blitz_traits::shell::Viewport {
        let size = self.attributes.surface_size.unwrap().to_physical::<u32>(1.);
        blitz_traits::shell::Viewport {
            window_size: (size.width, size.height),
            ..Default::default()
        }
    }

    pub fn renderer(&self) -> VelloWindowRenderer {
        if !self.attributes.transparent {
            return VelloWindowRenderer::new();
        }
        let options = anyrender_vello::VelloRendererOptions::default()
            .base_color(peniko::Color::TRANSPARENT)
            .composite_alpha_mode(anyrender::CompositeAlphaMode::Transparent);
        VelloWindowRenderer::with_options(options)
    }

    pub fn apply(&self, native: &dyn NativeWindow) {
        if self.minimized {
            native.set_minimized(true);
        }
        if self.ignore_mouse {
            let _ = native.set_cursor_hittest(false);
        }
        if self.opacity != 1. {
            desktop::opacity(native, self.opacity);
        }
    }
}

pub(super) fn read<T: Default>(
    id: Handle,
    f: impl FnOnce(&Settings, Option<&dyn NativeWindow>) -> T,
) -> T {
    boundary(|| {
        APP.with_borrow(|app| {
            app.windows
                .get(&id)
                .map(|w| f(&w.settings, w.view.native.as_deref()))
                .unwrap_or_default()
        })
    })
}

pub(super) fn update(
    id: Handle,
    f: impl FnOnce(&mut Settings, Option<&dyn NativeWindow>) -> Outcome<()>,
) -> Status {
    status(|| {
        APP.with_borrow_mut(|app| {
            let w = app.windows.get_mut(&id).ok_or(Status::InvalidHandle)?;
            let old_size = w.settings.attributes.surface_size;
            let transparent = w.settings.attributes.transparent;
            f(&mut w.settings, w.view.native.as_deref())?;
            if w.view.native.is_some() && transparent != w.settings.attributes.transparent {
                w.view.reset_renderer = true;
                post::wake(app.id);
            }
            if w.view.native.is_none() && old_size != w.settings.attributes.surface_size {
                w.dom.borrow_mut().set_viewport(w.settings.viewport());
            }
            Ok(())
        })
    })
}

#[unsafe(export_name = "KaonWindow_GetTitle")]
unsafe extern "C" fn title(id: Handle, buffer: *mut c_char, capacity: usize) -> usize {
    boundary(|| {
        APP.with_borrow(|a| {
            let Some(w) = a.windows.get(&id) else {
                return usize::MAX;
            };
            unsafe { text::copy_value(&w.settings.attributes.title, buffer, capacity) }
        })
    })
}

#[unsafe(export_name = "KaonWindow_GetTitleAlloc")]
extern "C" fn alloc_title(id: Handle) -> *mut c_char {
    read(id, |s, _| text::alloc_value(&s.attributes.title))
}

#[unsafe(export_name = "KaonWindow_SetTitle")]
unsafe extern "C" fn set_title(id: Handle, title: *const c_char) -> Status {
    update(id, |s, n| {
        let value = unsafe { utf8(title)? };
        if let Some(w) = n {
            w.set_title(value);
        }
        s.attributes.title = value.to_owned();
        Ok(())
    })
}

fn scale(native: Option<&dyn NativeWindow>) -> f64 {
    native.map_or(1., |w| w.scale_factor())
}

#[unsafe(export_name = "KaonWindow_GetScaleFactor")]
extern "C" fn get_scale(id: Handle) -> f64 {
    read(id, |_, n| scale(n))
}

#[repr(C)]
#[derive(Default)]
struct Pair<T> {
    x: T,
    y: T,
}

fn size(s: &Settings, n: Option<&dyn NativeWindow>, frame: bool) -> Size {
    match n {
        Some(w) if frame => w.outer_size().into(),
        Some(w) => w.surface_size().into(),
        None => s.attributes.surface_size.unwrap(),
    }
}

fn resize(id: Handle, value: Size) -> Status {
    update(id, |s, n| {
        let logical = value.to_logical::<f64>(scale(n));
        if !logical.width.is_finite()
            || !logical.height.is_finite()
            || logical.width <= 0.
            || logical.height <= 0.
        {
            return Err(Status::InvalidArgument);
        }
        s.attributes.surface_size = Some(value);
        if let Some(w) = n {
            let _ = w.request_surface_size(value);
        }
        Ok(())
    })
}

macro_rules! geometry {
    ($name:ident, $prefix:literal, $t:ty, $to:ident, $sz:ident, $pos:ident) => {
        mod $name {
            use super::*;
            fn dimensions(id: Handle, frame: bool) -> Pair<$t> {
                read(id, |s, n| {
                    let result = size(s, n, frame).$to::<$t>(scale(n));
                    Pair {
                        x: result.width,
                        y: result.height,
                    }
                })
            }
            #[unsafe(export_name=concat!("KaonWindow_Get",$prefix,"Size"))]
            extern "C" fn get_size(id: Handle) -> Pair<$t> {
                dimensions(id, false)
            }
            #[unsafe(export_name=concat!("KaonWindow_Get",$prefix,"FrameSize"))]
            extern "C" fn frame(id: Handle) -> Pair<$t> {
                dimensions(id, true)
            }
            #[unsafe(export_name=concat!("KaonWindow_Set",$prefix,"Size"))]
            extern "C" fn set_size(id: Handle, value: Pair<$t>) -> Status {
                if value.x as f64 <= 0. || value.y as f64 <= 0. {
                    return Status::InvalidArgument;
                }
                resize(id, $sz::new(value.x as f64, value.y as f64).into())
            }
            #[unsafe(export_name=concat!("KaonWindow_Get",$prefix,"Position"))]
            extern "C" fn position(id: Handle) -> Pair<$t> {
                read(id, |s, n| {
                    let position = n
                        .and_then(|w| w.outer_position().ok())
                        .map(Into::into)
                        .or(s.attributes.position);
                    let Some(p) = position else {
                        return Pair::default();
                    };
                    let p = p.$to::<$t>(scale(n));
                    Pair { x: p.x, y: p.y }
                })
            }
            #[unsafe(export_name=concat!("KaonWindow_Set",$prefix,"Position"))]
            extern "C" fn set_position(id: Handle, p: Pair<$t>) -> Status {
                update(id, |s, n| {
                    if !(p.x as f64).is_finite() || !(p.y as f64).is_finite() {
                        return Err(Status::InvalidArgument);
                    }
                    let pos = $pos::new(p.x, p.y).into();
                    s.attributes.position = Some(pos);
                    if let Some(w) = n {
                        w.set_outer_position(pos);
                    }
                    Ok(())
                })
            }
        }
    };
}
geometry!(logical, "", f32, to_logical, LogicalSize, LogicalPosition);
geometry!(
    physical,
    "Physical",
    i32,
    to_physical,
    PhysicalSize,
    PhysicalPosition
);

macro_rules! constraint {
    ($name:ident,$suffix:literal,$field:ident,$other:ident,$method:ident,$cmp:tt) => {
        mod $name {
            use super::*;
            #[unsafe(export_name=concat!("KaonWindow_Get",$suffix))]
            extern "C" fn get(id: Handle) -> Pair<f32> {
                read(id, |s,n| {
                    let Some(value) = s.attributes.$field else { return Pair::default() };
                    let value = value.to_logical::<f32>(scale(n));
                    Pair { x:value.width, y:value.height }
                })
            }
            #[unsafe(export_name=concat!("KaonWindow_Set",$suffix))]
            extern "C" fn set(id: Handle, p: Pair<f32>) -> Status {
                update(id, |s,n| {
                    let value = if p.x == 0. && p.y == 0. { None } else {
                        if !p.x.is_finite() || !p.y.is_finite() || p.x < 0. || p.y < 0. { return Err(Status::InvalidArgument); }
                        if let Some(other) = s.attributes.$other {
                            let other = other.to_logical::<f32>(scale(n));
                            if p.x $cmp other.width || p.y $cmp other.height { return Err(Status::InvalidArgument); }
                        }
                        Some(LogicalSize::new(p.x,p.y).into())
                    };
                    s.attributes.$field = value;
                    if let Some(w) = n { w.$method(value); }
                    Ok(())
                })
            }
        }
    }
}
constraint!(minimum,"MinimumSize",min_surface_size,max_surface_size,set_min_surface_size,>);
constraint!(maximum,"MaximumSize",max_surface_size,min_surface_size,set_max_surface_size,<);

#[unsafe(export_name = "KaonWindow_GetOpacity")]
extern "C" fn opacity(id: Handle) -> f64 {
    read(id, |s, _| s.opacity)
}

#[unsafe(export_name = "KaonWindow_SetOpacity")]
extern "C" fn set_opacity(id: Handle, value: f64) -> Status {
    update(id, |s, n| {
        if !(0. ..=1.).contains(&value) {
            return Err(Status::InvalidArgument);
        }
        if let Some(w) = n
            && !desktop::opacity(w, value)
        {
            return Err(Status::Error);
        }
        s.opacity = value;
        Ok(())
    })
}

#[unsafe(export_name = "KaonWindow_Focus")]
extern "C" fn focus(id: Handle) -> Status {
    update(id, |_, n| {
        n.ok_or(Status::InvalidState)?.focus_window();
        Ok(())
    })
}

#[unsafe(export_name = "KaonWindow_IsFocused")]
extern "C" fn focused(id: Handle) -> c_int {
    read(id, |_, n| n.is_some_and(|w| w.has_focus()) as c_int)
}

macro_rules! flag {
    ($name:ident,$suffix:literal,|$s:ident,$n:ident| $get:expr, |$v:ident| $set:block) => {
        mod $name {
            use super::*;
            #[unsafe(export_name=concat!("KaonWindow_Get",$suffix))]
            extern "C" fn get(id: Handle) -> c_int {
                read(id, |$s,$n| ($get) as c_int)
            }
            #[unsafe(export_name=concat!("KaonWindow_Set",$suffix))]
            extern "C" fn set(id: Handle, value: c_int) -> Status {
                let $v = value != 0;
                update(id, |$s,$n| { $set Ok(()) })
            }
        }
    }
}
flag!(
    resizable,
    "Resizable",
    |s, n| n.map_or(s.attributes.resizable, |w| w.is_resizable()),
    |value| {
        s.attributes.resizable = value;
        if let Some(w) = n {
            w.set_resizable(value);
        }
    }
);
flag!(
    decorated,
    "Decorated",
    |s, n| n.map_or(s.attributes.decorations, |w| w.is_decorated()),
    |value| {
        s.attributes.decorations = value;
        if let Some(w) = n {
            w.set_decorations(value);
        }
    }
);
flag!(
    topmost,
    "AlwaysOnTop",
    |s, _n| s.attributes.window_level == WindowLevel::AlwaysOnTop,
    |value| {
        s.attributes.window_level = if value {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        };
        if let Some(w) = _n {
            w.set_window_level(s.attributes.window_level);
        }
    }
);
flag!(
    transparent,
    "Transparent",
    |s, _n| s.attributes.transparent,
    |value| {
        s.attributes.transparent = value;
        if let Some(w) = _n {
            w.set_transparent(value);
        }
    }
);
flag!(
    ignore_mouse,
    "IgnoreMouseEvents",
    |s, _n| s.ignore_mouse,
    |value| {
        if let Some(w) = _n {
            w.set_cursor_hittest(!value).map_err(|_| Status::Error)?;
        }
        s.ignore_mouse = value;
    }
);
flag!(
    fullscreen,
    "Fullscreen",
    |s, n| n.map_or(s.attributes.fullscreen.is_some(), |w| w
        .fullscreen()
        .is_some()),
    |value| {
        s.attributes.fullscreen = value.then_some(Fullscreen::Borderless(None));
        if let Some(w) = n {
            w.set_fullscreen(s.attributes.fullscreen.clone());
        }
    }
);
flag!(
    maximized,
    "Maximized",
    |s, n| n.map_or(s.attributes.maximized, |w| w.is_maximized()),
    |value| {
        s.attributes.maximized = value;
        if value {
            s.minimized = false;
        }
        if let Some(w) = n {
            if value {
                w.set_minimized(false);
            }
            w.set_maximized(value);
        }
    }
);
flag!(
    minimized,
    "Minimized",
    |s, n| n.and_then(|w| w.is_minimized()).unwrap_or(s.minimized),
    |value| {
        s.minimized = value;
        if let Some(w) = n {
            w.set_minimized(value);
        }
    }
);
