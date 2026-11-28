//! Raw FFI to libbinder_ndk, liblog, bionic libc and libdl.
//! Mirrors the OS15 source `mybin/OplusNfc/rust/src/wire.rs`, plus
//! `__system_property_get` needed by adapter A0/A2.

#![allow(dead_code, non_snake_case, non_camel_case_types)]

use std::ffi::{c_char, c_ulong, c_void, CString};
use std::os::raw::c_int;

#[repr(C)]
pub struct AIBinder {
    _private: [u8; 0],
}
#[repr(C)]
pub struct AIBinder_Class {
    _private: [u8; 0],
}
#[repr(C)]
pub struct AParcel {
    _private: [u8; 0],
}
#[repr(C)]
pub struct AStatus {
    _private: [u8; 0],
}

pub type BinderStatus = c_int;
pub type TransactionCode = u32;

pub const STATUS_OK: BinderStatus = 0;
pub const STATUS_UNKNOWN_TRANSACTION: BinderStatus = -74;
pub const STATUS_FAILED_TRANSACTION: BinderStatus = -129;

pub const TRANSACTION_GET_INTERFACE_VERSION: TransactionCode = 0xFFFFFF;
pub const TRANSACTION_GET_INTERFACE_HASH: TransactionCode = 0xFFFFFE;

pub const LOG_LEVEL_DEBUG: c_int = 3;
pub const LOG_LEVEL_INFO: c_int = 4;
pub const LOG_LEVEL_ERROR: c_int = 6;

pub type OnCreate = unsafe extern "C" fn(args: *mut c_void) -> *mut c_void;
pub type OnDestroy = unsafe extern "C" fn(user_data: *mut c_void);
pub type OnTransact = unsafe extern "C" fn(
    binder: *mut AIBinder,
    code: TransactionCode,
    in_parcel: *const AParcel,
    out_parcel: *mut AParcel,
) -> BinderStatus;

pub const O_RDWR: c_int = 2;
pub const RTLD_NOW: c_int = 2;
pub const RTLD_LOCAL: c_int = 0;
// bionic: RTLD_DEFAULT == (void*)0, so dlsym(NULL, sym) searches global scope.
pub const RTLD_DEFAULT: *mut c_void = std::ptr::null_mut();

extern "C" {
    // android/binder_ibinder.h
    pub fn AIBinder_Class_define(
        interface_descriptor: *const c_char,
        on_create: OnCreate,
        on_destroy: OnDestroy,
        on_transact: OnTransact,
    ) -> *mut AIBinder_Class;
    pub fn AIBinder_new(class: *mut AIBinder_Class, args: *mut c_void) -> *mut AIBinder;
    pub fn AIBinder_getUserData(binder: *mut AIBinder) -> *mut c_void;

    // android/binder_manager.h
    pub fn AServiceManager_addService(
        binder: *mut AIBinder,
        instance: *const c_char,
    ) -> BinderStatus;

    // android/binder_process.h
    pub fn ABinderProcess_setThreadPoolMaxThreadCount(num_threads: u32) -> bool;
    pub fn ABinderProcess_joinThreadPool();

    // android/binder_parcel.h
    pub fn AParcel_writeByte(parcel: *mut AParcel, value: i8) -> BinderStatus;
    pub fn AParcel_writeByteArray(
        parcel: *mut AParcel,
        arrayData: *const i8,
        length: i32,
    ) -> BinderStatus;
    pub fn AParcel_writeInt32(parcel: *mut AParcel, value: i32) -> BinderStatus;
    pub fn AParcel_writeString(
        parcel: *mut AParcel,
        string: *const c_char,
        length: i32,
    ) -> BinderStatus;
    pub fn AParcel_writeStatusHeader(parcel: *mut AParcel, status: *const AStatus) -> BinderStatus;
    pub fn AParcel_getDataPosition(parcel: *const AParcel) -> i32;
    pub fn AParcel_setDataPosition(parcel: *const AParcel, position: i32) -> BinderStatus;

    // android/binder_status.h
    pub fn AStatus_newOk() -> *mut AStatus;
    pub fn AStatus_delete(status: *mut AStatus);

    // android/log.h
    pub fn __android_log_print(prio: c_int, tag: *const c_char, fmt: *const c_char, ...) -> c_int;

    // bionic libc
    pub fn __system_property_get(name: *const c_char, value: *mut c_char) -> c_int;
    pub fn open(pathname: *const c_char, flags: c_int, ...) -> c_int;
    pub fn close(fd: c_int) -> c_int;
    pub fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    pub fn __errno() -> *mut c_int;

    // libdl
    pub fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    pub fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    pub fn dlclose(handle: *mut c_void) -> c_int;
}

pub fn get_errno() -> c_int {
    unsafe { *__errno() }
}

/// The one central debug property shared by all Rianixia HALs. The vendor
/// alias takes precedence when set; the canonical property is the fallback.
/// "1" / "true" enable, everything else disables.
pub const DEBUG_PROP_VENDOR: &str = "persist.vendor.rianixia.debug";
pub const DEBUG_PROP_SYSTEM: &str = "persist.sys.rianixia.debug";

pub fn debug_enabled() -> bool {
    for key in [DEBUG_PROP_VENDOR, DEBUG_PROP_SYSTEM] {
        let value = get_prop(key);
        if !value.is_empty() {
            return value == "1" || value.eq_ignore_ascii_case("true");
        }
    }
    false
}

pub fn log(level: c_int, tag: &str, msg: &str) {
    // DEBUG/INFO are verbose and gated. WARN/ERROR from genuine failures
    // pass through unchanged.
    if level <= LOG_LEVEL_INFO && !debug_enabled() {
        return;
    }
    let (tag, msg) = match (CString::new(tag), CString::new(msg)) {
        (Ok(t), Ok(m)) => (t, m),
        _ => return,
    };
    let fmt = CString::new("%s").expect("static fmt has no NUL");
    unsafe {
        __android_log_print(level, tag.as_ptr(), fmt.as_ptr(), msg.as_ptr());
    }
}

/// Bionic property read. Returns empty string when unset or NUL-bearing input.
pub fn get_prop(name: &str) -> String {
    let name_c = match CString::new(name) {
        Ok(s) => s,
        Err(_) => return String::new(),
    };
    let mut buf = [0u8; 92]; // PROP_VALUE_MAX = 92
    let n = unsafe { __system_property_get(name_c.as_ptr(), buf.as_mut_ptr() as *mut c_char) };
    if n <= 0 {
        return String::new();
    }
    String::from_utf8_lossy(&buf[..n as usize]).into_owned()
}

pub fn set_property(name: &str, value: &str) -> bool {
    // Declared here for parity with the OS15 source; not linked on the device
    // build unless the caller actually uses it (see set_property extern below).
    let (name_c, value_c) = match (CString::new(name), CString::new(value)) {
        (Ok(n), Ok(v)) => (n, v),
        _ => return false,
    };
    unsafe { __system_property_set(name_c.as_ptr(), value_c.as_ptr()) == 0 }
}

extern "C" {
    fn __system_property_set(name: *const c_char, value: *const c_char) -> c_int;
}

pub unsafe fn write_status_ok(parcel: *mut AParcel) -> BinderStatus {
    let status = AStatus_newOk();
    if status.is_null() {
        return STATUS_FAILED_TRANSACTION;
    }
    let res = AParcel_writeStatusHeader(parcel, status);
    AStatus_delete(status);
    res
}

pub unsafe fn write_string(parcel: *mut AParcel, s: &str) -> BinderStatus {
    let cstr = match CString::new(s) {
        Ok(c) => c,
        Err(_) => return STATUS_FAILED_TRANSACTION,
    };
    AParcel_writeString(parcel, cstr.as_ptr(), s.len() as i32)
}
