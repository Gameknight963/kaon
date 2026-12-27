use super::*;
use blitz_traits::net::{Bytes, Method, NetHandler, NetProvider, Request, Url};
use percent_encoding::percent_decode_str;
use std::ffi::CString;
use std::path::{Component, Path, PathBuf};

type Provider = extern "C" fn(*const c_char, *mut Response, *mut c_void);
pub(super) struct Response(Option<Bytes>);

#[derive(Default)]
struct Sources {
    app: Handle,
    directory: Option<PathBuf>,
    provider: Option<Provider>,
    user: *mut c_void,
}

// Blitz may retain a NetProvider after the current DOM borrow. Keep foreign
// callbacks on their registering thread, separate from the application borrow.
thread_local! {
    static SOURCES: RefCell<Sources> = RefCell::default();
}

pub(super) fn clear() {
    SOURCES.set(Sources::default());
}

#[unsafe(export_name = "KaonApplication_SetResourceDirectory")]
unsafe extern "C" fn set_directory(app: Handle, path: *const c_char) -> Status {
    status(|| {
        APP.with_borrow(|a| a.validate(app))?;
        let directory = if path.is_null() {
            None
        } else {
            let path = Path::new(unsafe { utf8(path)? })
                .canonicalize()
                .map_err(|_| Status::InvalidArgument)?;
            if !path.is_dir() {
                return Err(Status::InvalidArgument);
            }
            Some(path)
        };
        SOURCES.with_borrow_mut(|s| {
            s.app = app;
            s.directory = directory;
        });
        Ok(())
    })
}

#[unsafe(export_name = "KaonApplication_SetResourceProvider")]
pub(super) extern "C" fn set_provider(
    app: Handle,
    provider: Option<Provider>,
    user: *mut c_void,
) -> Status {
    status(|| {
        APP.with_borrow(|a| a.validate(app))?;
        SOURCES.with_borrow_mut(|s| {
            s.app = app;
            s.provider = provider;
            s.user = user;
        });
        Ok(())
    })
}

#[unsafe(export_name = "KaonResourceResponse_SetBytes")]
pub(super) unsafe extern "C" fn set_bytes(
    response: *mut Response,
    data: *const u8,
    length: usize,
) -> Status {
    status(|| {
        let response = unsafe { response.as_mut() }.ok_or(Status::InvalidArgument)?;
        if length > isize::MAX as usize || (length > 0 && data.is_null()) {
            return Err(Status::InvalidArgument);
        }
        response.0 = Some(if length == 0 {
            Bytes::new()
        } else {
            Bytes::copy_from_slice(unsafe { std::slice::from_raw_parts(data, length) })
        });
        Ok(())
    })
}

fn app_path(url: &Url) -> Option<String> {
    if !url.username().is_empty() || url.password().is_some() || url.port().is_some() {
        return None;
    }
    let mut path = String::new();
    for segment in url.host_str().into_iter().chain(url.path_segments()?) {
        if segment.is_empty() {
            continue;
        }
        let part = percent_decode_str(segment).decode_utf8().ok()?;
        if part == "."
            || part == ".."
            || part.contains(['/', '\\', ':', '\0'])
            || !matches!(
                Path::new(part.as_ref()).components().next(),
                Some(Component::Normal(_))
            )
        {
            return None;
        }
        if !path.is_empty() {
            path.push('/');
        }
        path.push_str(&part);
    }
    Some(path)
}

fn resource(app: Handle, url: &Url) -> Option<Bytes> {
    let path = app_path(url)?;
    let (callback, user, root) = SOURCES
        .with_borrow(|s| (s.app == app).then(|| (s.provider, s.user, s.directory.clone())))?;
    if let Some(load) = callback {
        let key = CString::new(path.as_str()).ok()?;
        let mut response = Response(None);
        load(key.as_ptr(), &raw mut response, user);
        if response.0.is_some() {
            return response.0;
        }
    }
    let root = root?;
    let file = root.join(path).canonicalize().ok()?;
    if !file.starts_with(root) || !file.is_file() {
        return None;
    }
    std::fs::read(file).ok().map(Bytes::from)
}

pub(super) fn load(app: Handle, url: &Url) -> Option<Bytes> {
    match url.scheme() {
        "app" => resource(app, url),
        "file" if url.host_str().is_none() => {
            let path = url.to_file_path().ok()?;
            #[cfg(windows)]
            if !matches!(path.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), std::path::Prefix::Disk(_)))
            {
                return None;
            }
            if !path.is_file() {
                return None;
            }
            std::fs::read(path).ok().map(Bytes::from)
        }
        _ => None,
    }
}

pub(super) struct LocalResources {
    pub app: Handle,
    pub allow_files: bool,
}

impl NetProvider for LocalResources {
    fn fetch(&self, _: usize, request: Request, handler: Box<dyn NetHandler>) {
        let url = &request.url;
        let permitted = request.method == Method::GET
            && !request.signal.as_ref().is_some_and(|s| s.aborted())
            && (self.allow_files || url.scheme() != "file");
        let Some(mut bytes) = permitted.then(|| load(self.app, url)).flatten() else {
            handler.error(url.to_string(), "Unavailable local resource".into());
            return;
        };
        let stylesheet = request
            .headers
            .get("accept")
            .is_some_and(|v| v.as_bytes().starts_with(b"text/css"));
        if stylesheet
            && let Ok(source) = std::str::from_utf8(&bytes)
            && let std::borrow::Cow::Owned(css) = styles::css(source)
        {
            bytes = Bytes::from(css);
        }
        handler.bytes(url.to_string(), bytes);
    }
}

#[test]
fn resource_paths_are_relative_and_decoded_once() {
    let path = |s| app_path(&Url::parse(s).unwrap());
    assert_eq!(
        path("app:///images/a%20b.png?size=1#icon").as_deref(),
        Some("images/a b.png")
    );
    assert_eq!(
        path("app://assets/logo.png").as_deref(),
        Some("assets/logo.png")
    );
    for url in [
        "app:///a%2fb",
        "app:///..%5csecret",
        "app:///C%3a/file",
        "app:///a%00b",
        "app://user@foo/a",
    ] {
        assert!(path(url).is_none());
    }
}
