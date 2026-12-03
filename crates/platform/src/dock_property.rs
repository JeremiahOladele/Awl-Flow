use std::ffi::c_void;
use windows::{
    Win32::Foundation::{HWND, PROPERTYKEY},
    core::{GUID, HRESULT, PCWSTR},
};

// The generated property-store/PROPVARIANT bindings require extra features.
// Use only the documented read-only IPropertyStore ABI and clear the value.
#[repr(C)]
struct PropertyValue {
    header: [u16; 4],
    data: [usize; 2],
}
#[repr(C)]
struct StoreVtable {
    query_interface: usize,
    add_ref: usize,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
    get_count: usize,
    get_at: usize,
    get_value:
        unsafe extern "system" fn(*mut c_void, *const PROPERTYKEY, *mut PropertyValue) -> HRESULT,
}
#[link(name = "shell32")]
unsafe extern "system" {
    fn SHGetPropertyStoreForWindow(
        hwnd: HWND,
        iid: *const GUID,
        store: *mut *mut c_void,
    ) -> HRESULT;
}
#[link(name = "ole32")]
unsafe extern "system" {
    fn PropVariantClear(value: *mut PropertyValue) -> HRESULT;
}
pub fn window_aumid(hwnd: HWND) -> windows::core::Result<Option<String>> {
    let iid = GUID::from_u128(0x886d8eeb_8cf2_4446_8d02_cdba1dbdcf99);
    let key = PROPERTYKEY {
        fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
        pid: 5,
    };
    let mut store = std::ptr::null_mut();
    let mut value = PropertyValue {
        header: [0; 4],
        data: [0; 2],
    };
    unsafe {
        SHGetPropertyStoreForWindow(hwnd, &iid, &mut store).ok()?;
        let vtable = &**store.cast::<*const StoreVtable>();
        let result = (vtable.get_value)(store, &key, &mut value);
        (vtable.release)(store);
        let output = if result.is_ok() && value.header[0] == 31 && value.data[0] != 0 {
            Ok(Some(String::from_utf16_lossy(
                PCWSTR(value.data[0] as *const u16).as_wide(),
            )))
        } else {
            result.ok().map(|()| None)
        };
        let _ = PropVariantClear(&mut value);
        output
    }
}

pub fn object_aumid(object: &windows::core::IUnknown) -> windows::core::Result<Option<String>> {
    use windows::core::Interface;
    let iid = GUID::from_u128(0x886d8eeb_8cf2_4446_8d02_cdba1dbdcf99);
    let key = PROPERTYKEY {
        fmtid: GUID::from_u128(0x9f4c2855_9f79_4b39_a8d0_e1d42de1d5f3),
        pid: 5,
    };
    let mut store = std::ptr::null_mut();
    let mut value = PropertyValue {
        header: [0; 4],
        data: [0; 2],
    };
    unsafe {
        object.query(&iid, &mut store).ok()?;
        let vtable = &**store.cast::<*const StoreVtable>();
        let result = (vtable.get_value)(store, &key, &mut value);
        (vtable.release)(store);
        let out = if result.is_ok() && value.header[0] == 31 && value.data[0] != 0 {
            Ok(Some(String::from_utf16_lossy(
                PCWSTR(value.data[0] as *const u16).as_wide(),
            )))
        } else {
            result.ok().map(|_| None)
        };
        let _ = PropVariantClear(&mut value);
        out
    }
}
