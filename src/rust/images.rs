use super::*;
use std::sync::{Arc, LazyLock, Mutex};
use winit_core::icon::{Icon, RgbaIcon};

// Image handles can be released by a managed finalizer. Each handle and
// window owns an independent reference to the immutable pixel buffer.
static IMAGES: LazyLock<Mutex<HashMap<Handle, Arc<RgbaIcon>>>> = LazyLock::new(Mutex::default);

fn register(image: Arc<RgbaIcon>) -> Handle {
    let handle = Handle::new();
    IMAGES.lock().unwrap().insert(handle, image);
    handle
}

fn get(handle: Handle) -> Option<Arc<RgbaIcon>> {
    IMAGES.lock().unwrap().get(&handle).cloned()
}

fn rgba(pixels: Vec<u8>, width: u32, height: u32) -> Handle {
    RgbaIcon::new(pixels, width, height)
        .ok()
        .map(|icon| register(Arc::new(icon)))
        .unwrap_or_default()
}

#[unsafe(export_name = "KaonImage_FromRgba")]
unsafe extern "C" fn from_rgba(data: *const u8, length: usize, width: u32, height: u32) -> Handle {
    boundary(|| {
        if data.is_null()
            || length == 0
            || length > isize::MAX as usize
            || (width as usize)
                .checked_mul(height as usize)
                .and_then(|n| n.checked_mul(4))
                != Some(length)
        {
            return Handle::default();
        }
        rgba(
            unsafe { std::slice::from_raw_parts(data, length) }.to_vec(),
            width,
            height,
        )
    })
}

fn decode(bytes: &[u8]) -> Handle {
    let Ok(image) = image::load_from_memory(bytes) else {
        return Handle::default();
    };
    let (width, height) = (image.width(), image.height());
    rgba(image.into_rgba8().into_raw(), width, height)
}

#[unsafe(export_name = "KaonImage_FromBytes")]
unsafe extern "C" fn from_bytes(data: *const u8, length: usize) -> Handle {
    boundary(|| {
        if data.is_null() || length == 0 || length > isize::MAX as usize {
            return Handle::default();
        }
        decode(unsafe { std::slice::from_raw_parts(data, length) })
    })
}

#[unsafe(export_name = "KaonImage_FromFile")]
unsafe extern "C" fn from_file(path: *const c_char) -> Handle {
    boundary(|| {
        unsafe { utf8(path) }
            .ok()
            .and_then(|p| std::fs::read(p).ok())
            .map(|bytes| decode(&bytes))
            .unwrap_or_default()
    })
}

#[unsafe(export_name = "KaonImage_Retain")]
extern "C" fn retain(id: Handle) -> Handle {
    boundary(|| get(id).map(register).unwrap_or_default())
}

#[unsafe(export_name = "KaonImage_Release")]
extern "C" fn release(id: Handle) -> Status {
    status(|| {
        IMAGES
            .lock()
            .unwrap()
            .remove(&id)
            .map(drop)
            .ok_or(Status::InvalidHandle)
    })
}

#[unsafe(export_name = "KaonImage_GetWidth")]
extern "C" fn width(id: Handle) -> u32 {
    boundary(|| get(id).map(|i| i.width()).unwrap_or_default())
}

#[unsafe(export_name = "KaonImage_GetHeight")]
extern "C" fn height(id: Handle) -> u32 {
    boundary(|| get(id).map(|i| i.height()).unwrap_or_default())
}

#[unsafe(export_name = "KaonImage_CopyRgba")]
unsafe extern "C" fn copy(id: Handle, buffer: *mut u8, capacity: usize) -> usize {
    boundary(|| {
        let Some(image) = get(id) else {
            return usize::MAX;
        };
        let pixels = image.buffer();
        if !buffer.is_null() && capacity >= pixels.len() {
            unsafe {
                std::ptr::copy_nonoverlapping(pixels.as_ptr(), buffer, pixels.len());
            }
        }
        pixels.len()
    })
}

#[unsafe(export_name = "KaonWindow_GetIcon")]
extern "C" fn icon(id: Handle) -> Handle {
    window::read(id, |s, _| s.icon.clone().map(register).unwrap_or_default())
}

#[unsafe(export_name = "KaonWindow_SetIcon")]
extern "C" fn set_icon(id: Handle, image: Handle) -> Status {
    window::update(id, |s, n| {
        let icon = if image.id == 0 {
            None
        } else {
            Some(get(image).ok_or(Status::InvalidHandle)?)
        };
        s.attributes.window_icon = icon.clone().map(|i| Icon(i));
        s.icon = icon;
        if let Some(native) = n {
            native.set_window_icon(s.attributes.window_icon.clone());
        }
        Ok(())
    })
}

#[test]
fn codec_and_independent_image_handles() {
    use image::ImageEncoder;
    let mut bytes = Vec::new();
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(&[15, 42, 33, 255], 1, 1, image::ExtendedColorType::Rgba8)
        .unwrap();
    let original = unsafe { from_bytes(bytes.as_ptr(), bytes.len()) };
    let other = retain(original);
    assert_eq!(width(original), 1);
    assert_eq!(release(original), Status::Ok);
    assert_eq!(width(original), 0);
    assert_eq!(release(original), Status::InvalidHandle);
    assert_eq!(get(other).unwrap().buffer(), &[15, 42, 33, 255]);
    assert_eq!(release(other), Status::Ok);
}
