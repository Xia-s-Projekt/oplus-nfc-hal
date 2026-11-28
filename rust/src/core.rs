//! C1 — frozen AIDL core: service registration + transaction dispatch + parcel
//! framing only. No path, property, ioctl, dlsym or OS branching here.

use std::ffi::{c_char, c_void, CString};

use crate::contract::{
    CONFIG_READY_PROPERTY, EXTNS_VERSION, NFC_VERSION, PNSCR_NESTED_MARKER, TX_GET_CHIP_VERSION,
    TX_GET_INTERFACE_HASH, TX_GET_INTERFACE_VERSION, TX_INITIALIZE, TX_PNSCR_CURRENT, TX_PNSCR_ESE3,
    TX_PNSCR_FREQ, TX_PNSCR_SPC,
};
use crate::wire::{
    log, set_property, write_status_ok, write_string, AIBinder_Class_define, AIBinder_new,
    AParcel, AParcel_getDataPosition, AParcel_setDataPosition, AParcel_writeByte,
    AParcel_writeByteArray, AParcel_writeInt32, ABinderProcess_joinThreadPool,
    ABinderProcess_setThreadPoolMaxThreadCount, AServiceManager_addService, BinderStatus, OnCreate,
    OnDestroy, OnTransact, TransactionCode, LOG_LEVEL_ERROR, LOG_LEVEL_INFO, STATUS_OK,
    STATUS_UNKNOWN_TRANSACTION,
};

pub struct ChipResult {
    pub chip: i8,
}

pub struct InitResult {
    pub status: i32,
}

pub trait IOplusNfcHandler: Send + Sync {
    fn get_chip_version(&self) -> ChipResult;
    fn initialize(&self) -> InitResult;
}

pub struct PnscrParcel {
    pub data: Vec<u8>,
    pub status: i8,
}

pub trait INfcExtnsHandler: Send + Sync {
    fn current(&self) -> PnscrParcel;
    fn freq(&self) -> PnscrParcel;
    fn ese3(&self) -> PnscrParcel;
    fn spc(&self) -> PnscrParcel;
}

/// Instance suffix override retained from OS15; empty -> "default".
/// Diagnostic-only: production always uses "default" unless the central
/// Rianixia debug prop is enabled.
pub fn instance_name(env_var: &str) -> String {
    if !crate::wire::debug_enabled() {
        return "default".to_string();
    }
    let suffix = std::env::var(env_var).unwrap_or_default();
    if suffix.is_empty() {
        "default".to_string()
    } else {
        suffix
    }
}

pub unsafe fn write_chip_reply(out: *mut AParcel, r: ChipResult) -> BinderStatus {
    write_status_ok(out);
    AParcel_writeByte(out, r.chip)
}

pub unsafe fn write_init_reply(out: *mut AParcel, r: InitResult) -> BinderStatus {
    write_status_ok(out);
    AParcel_writeInt32(out, r.status)
}

pub unsafe fn write_interface_version(out: *mut AParcel, version: i32) -> BinderStatus {
    write_status_ok(out);
    AParcel_writeInt32(out, version)
}

pub unsafe fn write_interface_hash(out: *mut AParcel, hash: &str) -> BinderStatus {
    write_status_ok(out);
    write_string(out, hash)
}

/// PnscrResultParcel framing, byte-for-byte as the OS15 source:
/// [AStatus][int32 1][int32 nested-len][byte[] data][byte status], with the
/// nested length backfilled after the payload is written.
pub unsafe fn write_pnscr_reply(out: *mut AParcel, r: &PnscrParcel) -> BinderStatus {
    write_status_ok(out);
    AParcel_writeInt32(out, PNSCR_NESTED_MARKER);
    let start = AParcel_getDataPosition(out);
    AParcel_writeInt32(out, 0);
    AParcel_writeByteArray(
        out,
        r.data.as_ptr() as *const i8,
        r.data.len() as i32,
    );
    AParcel_writeByte(out, r.status);
    let end = AParcel_getDataPosition(out);
    AParcel_setDataPosition(out, start);
    AParcel_writeInt32(out, end - start);
    AParcel_setDataPosition(out, end);
    STATUS_OK
}

pub fn on_nfc_transact(
    handler: &dyn IOplusNfcHandler,
    code: TransactionCode,
    out: *mut AParcel,
) -> BinderStatus {
    unsafe {
        match code {
            TX_GET_CHIP_VERSION => write_chip_reply(out, handler.get_chip_version()),
            TX_INITIALIZE => write_init_reply(out, handler.initialize()),
            TX_GET_INTERFACE_VERSION => write_interface_version(out, NFC_VERSION),
            TX_GET_INTERFACE_HASH => write_interface_hash(out, crate::contract::NFC_HASH),
            _ => STATUS_UNKNOWN_TRANSACTION,
        }
    }
}

pub fn on_extns_transact(
    handler: &dyn INfcExtnsHandler,
    code: TransactionCode,
    out: *mut AParcel,
) -> BinderStatus {
    unsafe {
        match code {
            TX_PNSCR_CURRENT => write_pnscr_reply(out, &handler.current()),
            TX_PNSCR_FREQ => write_pnscr_reply(out, &handler.freq()),
            TX_PNSCR_ESE3 => write_pnscr_reply(out, &handler.ese3()),
            TX_PNSCR_SPC => write_pnscr_reply(out, &handler.spc()),
            TX_GET_INTERFACE_VERSION => write_interface_version(out, EXTNS_VERSION),
            TX_GET_INTERFACE_HASH => {
                write_interface_hash(out, crate::contract::EXTNS_HASH)
            }
            _ => STATUS_UNKNOWN_TRANSACTION,
        }
    }
}

pub unsafe extern "C" fn on_create(_args: *mut c_void) -> *mut c_void {
    std::ptr::null_mut()
}

pub unsafe extern "C" fn on_destroy(_user_data: *mut c_void) {}

/// Registers exactly ONE service. Each binary owns one descriptor; the two
/// shipped Oplus services must not be registered from a single process.
pub fn register_service(
    descriptor: &str,
    log_tag: &str,
    instance_env: &str,
    max_threads: u32,
    on_transact: OnTransact,
) -> Result<String, i32> {
    if !unsafe { ABinderProcess_setThreadPoolMaxThreadCount(max_threads) } {
        log(
            LOG_LEVEL_ERROR,
            log_tag,
            &format!("setThreadPoolMaxThreadCount({}) failed", max_threads),
        );
    }
    let desc = match CString::new(descriptor) {
        Ok(d) => d,
        Err(_) => return Err(-1),
    };
    let class = unsafe {
        AIBinder_Class_define(
            desc.as_ptr() as *const c_char,
            on_create as OnCreate,
            on_destroy as OnDestroy,
            on_transact,
        )
    };
    if class.is_null() {
        log(LOG_LEVEL_ERROR, log_tag, "AIBinder_Class_define failed");
        return Err(-1);
    }
    let binder = unsafe { AIBinder_new(class, std::ptr::null_mut()) };
    if binder.is_null() {
        log(LOG_LEVEL_ERROR, log_tag, "AIBinder_new failed");
        return Err(-1);
    }
    let name = format!("{}/{}", descriptor, instance_name(instance_env));
    let instance = match CString::new(name.clone()) {
        Ok(i) => i,
        Err(_) => return Err(-1),
    };
    let status = unsafe { AServiceManager_addService(binder, instance.as_ptr() as *const c_char) };
    if status != STATUS_OK {
        log(
            LOG_LEVEL_ERROR,
            log_tag,
            &format!("addService({}) -> status {}", name, status),
        );
        return Err(status);
    }
    log(LOG_LEVEL_INFO, log_tag, &format!("registered {}", name));
    Ok(name)
}

pub fn join_thread_pool() {
    unsafe { ABinderProcess_joinThreadPool() };
}

/// Skeleton's designed fix: set config_ready after registration, before the
/// blocking join (OS15 source placed it after join, effectively unreachable).
pub fn set_config_ready(ready: bool) {
    if ready && !set_property(CONFIG_READY_PROPERTY, "true") {
        log(
            LOG_LEVEL_ERROR,
            crate::contract::NFC_LOG_TAG,
            "set vendor.nfc_se.config_ready failure",
        );
    } else if ready {
        log(
            LOG_LEVEL_INFO,
            crate::contract::NFC_LOG_TAG,
            "nfc config is ready!",
        );
    }
}
