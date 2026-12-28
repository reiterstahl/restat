//! La única conexión propia de restat: preguntarle a GitHub cuál es la última versión.
//! Solo se usa si la persona lo enciende en Ajustes.
use std::ptr::{null, null_mut};
use windows_sys::Win32::Networking::WinHttp::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

struct Handle(*mut std::ffi::c_void);

impl Handle {
    fn new(h: *mut std::ffi::c_void) -> Option<Handle> {
        (!h.is_null()).then_some(Handle(h))
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// Etiqueta del último release publicado, como «v0.3.0».
pub fn latest_release() -> Option<String> {
    let body = get("api.github.com", "/repos/reiterstahl/restat/releases/latest")?;
    let v: serde_json::Value = serde_json::from_slice(&body).ok()?;
    v["tag_name"].as_str().map(Into::into)
}

fn get(host: &str, path: &str) -> Option<Vec<u8>> {
    unsafe {
        let session = Handle::new(WinHttpOpen(wide("restat").as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0))?;
        WinHttpSetTimeouts(session.0, 10_000, 10_000, 10_000, 10_000);
        let server = Handle::new(WinHttpConnect(session.0, wide(host).as_ptr(), 443, 0))?;
        let request = Handle::new(WinHttpOpenRequest(server.0, wide("GET").as_ptr(), wide(path).as_ptr(), null(), null(), null(), WINHTTP_FLAG_SECURE))?;
        if WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0) == 0 || WinHttpReceiveResponse(request.0, null_mut()) == 0 {
            return None;
        }
        let (mut status, mut size) = (0u32, 4u32);
        let what = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
        WinHttpQueryHeaders(request.0, what, null(), &mut status as *mut _ as _, &mut size, null_mut());
        if status != 200 {
            return None;
        }
        let mut body = vec![];
        let mut part = [0u8; 8192];
        loop {
            let mut n = 0;
            if WinHttpReadData(request.0, part.as_mut_ptr() as _, part.len() as u32, &mut n) == 0 {
                return None;
            }
            if n == 0 {
                return Some(body);
            }
            body.extend_from_slice(&part[..n as usize]);
            if body.len() > 1 << 20 {
                return None;
            }
        }
    }
}
