// OPlus NFC Extensions HAL service entry point.
//
// Binary: vendor.oplus.hardware.nfcExtns-service
// Interface: vendor.oplus.hardware.nfcExtns.INfcExtns/default

use std::ffi::CString;
use std::os::raw::c_char;

use oplus_nfc::nfc_extns::{on_create, on_destroy, on_transact, DESCRIPTOR, LOG_TAG};
use oplus_nfc::wire::{
    log, AIBinder_Class_define, AIBinder_new, ABinderProcess_joinThreadPool,
    ABinderProcess_setThreadPoolMaxThreadCount, AServiceManager_addService, LOG_LEVEL_ERROR,
    LOG_LEVEL_INFO,
};

fn main() {
    let rc = unsafe { ABinderProcess_setThreadPoolMaxThreadCount(1) };
    if !rc {
        log(
            LOG_LEVEL_ERROR,
            LOG_TAG,
            "setThreadPoolMaxThreadCount(1) failed",
        );
    }

    let descriptor = CString::new(DESCRIPTOR).unwrap();
    let class = unsafe {
        AIBinder_Class_define(
            descriptor.as_ptr() as *const c_char,
            on_create,
            on_destroy,
            on_transact,
        )
    };
    if class.is_null() {
        log(LOG_LEVEL_ERROR, LOG_TAG, "AIBinder_Class_define failed");
        std::process::exit(1);
    }

    let binder = unsafe { AIBinder_new(class, std::ptr::null_mut()) };
    if binder.is_null() {
        log(LOG_LEVEL_ERROR, LOG_TAG, "AIBinder_new failed");
        std::process::exit(1);
    }

    let suffix = std::env::var("OPLUS_NFCEXTNS_INSTANCE").unwrap_or_default();
    let name = format!(
        "{}/{}",
        DESCRIPTOR,
        if suffix.is_empty() {
            "default"
        } else {
            &suffix
        }
    );
    let instance = CString::new(name.clone()).unwrap();

    let status = unsafe { AServiceManager_addService(binder, instance.as_ptr() as *const c_char) };
    if status != 0 {
        log(
            LOG_LEVEL_ERROR,
            LOG_TAG,
            &format!("addService({}) -> status {}", name, status),
        );
        std::process::exit(1);
    }
    log(LOG_LEVEL_INFO, LOG_TAG, &format!("registered {}", name));

    unsafe { ABinderProcess_joinThreadPool() };
}
