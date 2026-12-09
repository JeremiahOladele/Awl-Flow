//! Small HTTPS requests (AWL_100.md updater; AWL_140 Spotify): WinHTTP,
//! the system proxy, fixed timeouts, a size cap, redirects followed by
//! WinHTTP (HTTPS only). No cookies, a generic User-Agent. Plus the
//! system's random bytes, DPAPI sealing and opening an address.
use windows::Win32::Networking::WinHttp::*;
use windows::core::{PCWSTR, w};

/// Bytes of `url` (https only) if the status is 200 and the body fits in
/// `cap` bytes.
pub fn get(url: &str, accept: &str, cap: usize) -> Result<Vec<u8>, String> {
    match request("GET", url, &format!("Accept: {accept}\r\n"), None, cap)? {
        (200, body) => Ok(body),
        (status, _) => Err(format!("status {status}")),
    }
}

/// AWL_140: one HTTPS request: `method`, extra `headers` ("Name: value\r\n"
/// lines), an optional body. Returns the status and the body (up to `cap`
/// bytes) for any status. Headers and bodies are never logged.
pub fn request(
    method: &str,
    url: &str,
    headers: &str,
    body: Option<&[u8]>,
    cap: usize,
) -> Result<(u32, Vec<u8>), String> {
    if !url.starts_with("https://") {
        return Err("only https".into());
    }
    let wide: Vec<u16> = url.encode_utf16().collect();
    let mut host = vec![0u16; 256];
    let mut path = vec![0u16; 4096];
    let mut extra = vec![0u16; 4096];
    let mut parts = URL_COMPONENTS {
        dwStructSize: std::mem::size_of::<URL_COMPONENTS>() as u32,
        lpszHostName: windows::core::PWSTR(host.as_mut_ptr()),
        dwHostNameLength: host.len() as u32,
        lpszUrlPath: windows::core::PWSTR(path.as_mut_ptr()),
        dwUrlPathLength: path.len() as u32,
        lpszExtraInfo: windows::core::PWSTR(extra.as_mut_ptr()),
        dwExtraInfoLength: extra.len() as u32,
        ..Default::default()
    };
    unsafe { WinHttpCrackUrl(&wide, 0, &mut parts) }.map_err(|e| format!("url: {e}"))?;
    host.truncate(parts.dwHostNameLength as usize);
    host.push(0);
    path.truncate(parts.dwUrlPathLength as usize);
    // The query ("?…") belongs to the request's object name.
    path.extend_from_slice(&extra[..parts.dwExtraInfoLength as usize]);
    path.push(0);
    let verb: Vec<u16> = method.encode_utf16().chain(Some(0)).collect();
    let mut h = Handles::default();
    h.session = unsafe {
        WinHttpOpen(
            w!("Awl-Flow"),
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
            PCWSTR(verb.as_ptr()),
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
    let headers: Vec<u16> = headers.encode_utf16().collect();
    let body = body.unwrap_or(&[]);
    unsafe {
        WinHttpSendRequest(
            h.request,
            (!headers.is_empty()).then_some(&headers[..]),
            (!body.is_empty()).then_some(body.as_ptr() as *const core::ffi::c_void),
            body.len() as u32,
            body.len() as u32,
            0,
        )
    }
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
    let mut out = Vec::new();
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
        if out.len() + read as usize > cap {
            return Err("too large".into());
        }
        out.extend_from_slice(&chunk[..read as usize]);
    }
    Ok((status, out))
}

/// AWL_140: `n` random bytes from the system's generator.
pub fn random(n: usize) -> Vec<u8> {
    use windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};
    let mut out = vec![0u8; n];
    let status = unsafe { BCryptGenRandom(None, &mut out, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    assert!(status.is_ok(), "BCryptGenRandom failed: {status:?}");
    out
}

/// AWL_140: data sealed to this Windows user (DPAPI), for secrets at rest.
pub fn protect(data: &[u8]) -> Result<Vec<u8>, String> {
    dpapi(data, true)
}
pub fn unprotect(data: &[u8]) -> Result<Vec<u8>, String> {
    dpapi(data, false)
}
fn dpapi(data: &[u8], seal: bool) -> Result<Vec<u8>, String> {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
    };
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        if seal {
            CryptProtectData(&input, PCWSTR::null(), None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut output)
        } else {
            CryptUnprotectData(&input, None, None, None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut output)
        }
    }
    .map_err(|e| format!("dpapi: {e}"))?;
    let out = unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize) }.to_vec();
    unsafe {
        let _ = LocalFree(Some(HLOCAL(output.pbData as *mut core::ffi::c_void)));
    }
    Ok(out)
}

/// AWL_141: start the Spotify app through its `spotify:` link (false when
/// it is not installed).
pub fn open_spotify_app() -> bool {
    use windows::Win32::UI::Shell::ShellExecuteW;
    // AWL_142: Windows "opens" an unknown link by offering the Store, so
    // only open it when the Spotify app is registered for it.
    if !crate::web_player::spotify_app_registered() {
        return false;
    }
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWMINNOACTIVE;
    let r = unsafe { ShellExecuteW(None, w!("open"), w!("spotify:"), None, None, SW_SHOWMINNOACTIVE) };
    r.0 as isize > 32
}
/// AWL_147: open a web address (http or https) in the user's browser.
pub fn open_web(url: &str) -> Result<(), String> {
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    if !awl_core::browse::web_address(url) {
        return Err("only web addresses".into());
    }
    let wide: Vec<u16> = url.encode_utf16().chain(Some(0)).collect();
    let r = unsafe { ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), None, None, SW_SHOWNORMAL) };
    if r.0 as isize <= 32 {
        return Err("the browser did not open".into());
    }
    Ok(())
}
/// AWL_140: open an https address in the user's browser.
pub fn open_url(url: &str) -> Result<(), String> {
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    if !url.starts_with("https://") {
        return Err("only https".into());
    }
    let wide: Vec<u16> = url.encode_utf16().chain(Some(0)).collect();
    let r = unsafe { ShellExecuteW(None, w!("open"), PCWSTR(wide.as_ptr()), None, None, SW_SHOWNORMAL) };
    if r.0 as isize <= 32 {
        return Err("the browser did not open".into());
    }
    Ok(())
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
        assert!(request("POST", "http://example.com/", "", Some(b"x"), 10).is_err());
        assert!(open_url("file:///C:/Windows").is_err());
    }
    /// AWL_140 S1: DPAPI seals and opens a secret; the sealed bytes differ
    /// from it; random bytes differ between calls.
    #[test]
    fn s1_protect_and_random() {
        let secret = b"refresh-token-example";
        let sealed = protect(secret).unwrap();
        assert!(!sealed.windows(secret.len()).any(|w| w == secret));
        assert_eq!(unprotect(&sealed).unwrap(), secret);
        assert!(unprotect(b"not sealed").is_err());
        let (a, b) = (random(32), random(32));
        assert_eq!(a.len(), 32);
        assert_ne!(a, b);
    }
}
