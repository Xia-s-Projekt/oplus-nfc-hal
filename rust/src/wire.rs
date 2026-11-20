// Raw FFI to libbinder_ndk, liblog, bionic libc property/system API, and libdl.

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

pub const TRANSACTION_GET_INTERFACE_VERSION: TransactionCode = 16777215;
pub const TRANSACTION_GET_INTERFACE_HASH: TransactionCode = 16777214;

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
    pub fn AParcel_readInt32(parcel: *const AParcel, value: *mut i32) -> BinderStatus;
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
    pub fn __system_property_set(name: *const c_char, value: *const c_char) -> c_int;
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

pub fn log(level: c_int, tag: &str, msg: &str) {
    let tag = match CString::new(tag) {
        Ok(t) => t,
        Err(_) => return,
    };
    let fmt = CString::new("%s").unwrap();
    let msg = match CString::new(msg) {
        Ok(m) => m,
        Err(_) => return,
    };
    unsafe {
        __android_log_print(level, tag.as_ptr(), fmt.as_ptr(), msg.as_ptr());
    }
}

pub fn set_property(name: &str, value: &str) -> bool {
    let name_c = match CString::new(name) {
        Ok(s) => s,
        Err(_) => return false,
    };
    let value_c = match CString::new(value) {
        Ok(s) => s,
        Err(_) => return false,
    };
    unsafe { __system_property_set(name_c.as_ptr(), value_c.as_ptr()) == 0 }
}

pub unsafe fn write_status_ok(parcel: *mut AParcel) -> BinderStatus {
    let status = AStatus_newOk();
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
