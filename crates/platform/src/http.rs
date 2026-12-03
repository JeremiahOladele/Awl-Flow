//! A small HTTPS GET for the updater (AWL_100.md): WinHTTP, the system
//! proxy, fixed timeouts, a size cap, redirects followed by WinHTTP (HTTPS
//! only). No cookies, no credentials, a generic User-Agent.
use windows::Win32::Networking::WinHttp::*;
use windows::core::{PCWSTR, w};

/// Bytes of `url` (https only) if the status is 200 and the body fits in
/// `cap` bytes.
pub fn get(url: &str, accept: &str, cap: usize) -> Result<Vec<u8>, String> {
    if !url.starts_with("https://") {
        return Err("only https".into());
    }
    let wide: Vec<u16> = url.encode_utf16().collect();
    let mut host = vec![0u16; 256];
    let mut path = vec![0u16; 2048];
    let mut parts = URL_COMPONENTS {
        dwStructSize: std::mem::size_of::<URL_COMPONENTS>() as u32,
        lpszHostName: windows::core::PWSTR(host.as_mut_ptr()),
        dwHostNameLength: host.len() as u32,
        lpszUrlPath: windows::core::PWSTR(path.as_mut_ptr()),
        dwUrlPathLength: path.len() as u32,
        ..Default::default()
    };
    unsafe { WinHttpCrackUrl(&wide, 0, &mut parts) }.map_err(|e| format!("url: {e}"))?;
    host.truncate(parts.dwHostNameLength as usize);
    host.push(0);
    path.truncate(parts.dwUrlPathLength as usize);
    path.push(0);
    let mut h = Handles::default();
    h.session = unsafe {
        WinHttpOpen(
            w!("Awl-Flow-Updater"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        )
    };
    if h.session.is_null() {
        return Err("open failed".into());
    }
    unsafe { WinHttpSetTimeouts(h.session, 15_000, 15_000, 30_000, 60_000) }
        .map_err(|e| format!("timeouts: {e}"))?;
    h.connect = unsafe { WinHttpConnect(h.session, PCWSTR(host.as_ptr()), parts.nPort, 0) };
    if h.connect.is_null() {
        return Err("connect failed".into());
    }
    h.request = unsafe {
        WinHttpOpenRequest(
            h.connect,
            w!("GET"),
            PCWSTR(path.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        )
    };
    if h.request.is_null() {
        return Err("request failed".into());
    }
    let headers: Vec<u16> = format!("Accept: {accept}\r\n").encode_utf16().collect();
    unsafe { WinHttpSendRequest(h.request, Some(&headers), None, 0, 0, 0) }
        .map_err(|e| format!("send: {e}"))?;
    unsafe { WinHttpReceiveResponse(h.request, std::ptr::null_mut()) }
        .map_err(|e| format!("receive: {e}"))?;
    let mut status = 0u32;
    let mut size = 4u32;
    unsafe {
        WinHttpQueryHeaders(
            h.request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status as *mut u32 as *mut _),
            &mut size,
            std::ptr::null_mut(),
        )
    }
    .map_err(|e| format!("status: {e}"))?;
    if status != 200 {
        return Err(format!("status {status}"));
    }
    let mut body = Vec::new();
    let mut chunk = vec![0u8; 64 * 1024];
    loop {
        let mut read = 0u32;
        unsafe {
            WinHttpReadData(
                h.request,
                chunk.as_mut_ptr() as *mut _,
                chunk.len() as u32,
                &mut read,
            )
        }
        .map_err(|e| format!("read: {e}"))?;
        if read == 0 {
            break;
        }
        if body.len() + read as usize > cap {
            return Err("too large".into());
        }
        body.extend_from_slice(&chunk[..read as usize]);
    }
    Ok(body)
}

#[derive(Default)]
struct Handles {
    session: *mut core::ffi::c_void,
    connect: *mut core::ffi::c_void,
    request: *mut core::ffi::c_void,
}
impl Drop for Handles {
    fn drop(&mut self) {
        for h in [self.request, self.connect, self.session] {
            if !h.is_null() {
                let _ = unsafe { WinHttpCloseHandle(h) };
            }
        }
    }
}

/// SHA-256 of `bytes` (Windows CNG).
pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    use windows::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
    let mut out = [0u8; 32];
    let status = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, bytes, &mut out) };
    assert!(status.is_ok(), "BCryptHash failed: {status:?}");
    out
}

/// Lower-case hex.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn u2_sha256_vectors() {
        assert_eq!(
            hex(&sha256(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
    #[test]
    fn u2_only_https() {
        assert!(get("http://example.com/", "*/*", 10).is_err());
    }
}
