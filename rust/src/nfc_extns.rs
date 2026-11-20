// INfcExtns implementation.
//
// Interface: vendor.oplus.hardware.nfcExtns.INfcExtns
// Version: 1
// Hash: 7315cc2a1bd9a2d5ad60fc9763adc46e0734a15d

use std::ffi::{c_char, c_void, CString};
use std::os::raw::c_int;
use std::path::Path;
use std::sync::Mutex;

use crate::wire::{
    dlclose, dlopen, dlsym, log, write_status_ok, write_string, AIBinder, AParcel,
    AParcel_getDataPosition, AParcel_setDataPosition, AParcel_writeByte, AParcel_writeByteArray,
    AParcel_writeInt32, BinderStatus, TransactionCode, LOG_LEVEL_DEBUG, LOG_LEVEL_ERROR,
    LOG_LEVEL_INFO, RTLD_LOCAL, RTLD_NOW, STATUS_OK, STATUS_UNKNOWN_TRANSACTION,
    TRANSACTION_GET_INTERFACE_HASH, TRANSACTION_GET_INTERFACE_VERSION,
};

pub const DESCRIPTOR: &str = "vendor.oplus.hardware.nfcExtns.INfcExtns";
pub const INTERFACE_VERSION: i32 = 1;
pub const INTERFACE_HASH: &str = "7315cc2a1bd9a2d5ad60fc9763adc46e0734a15d";
pub const LOG_TAG: &str = "NfcExtns_HAL";

pub const PNSCR_STATUS_SUCCESS: i8 = 0;
pub const PNSCR_STATUS_FAILED: i8 = 1;
pub const PNSCR_STATUS_IOERROR: i8 = 3;

type PnscrFn = unsafe extern "C" fn(
    argc: c_int,
    argv: *mut *mut c_char,
    out_len: *mut u32,
    out_buf: *mut u8,
) -> c_int;

static EXEC_MUTEX: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone)]
pub struct PnscrResultParcel {
    pub data: Vec<u8>,
    pub oplus_pnscr_status: i8,
}

unsafe fn write_pnscr_result(parcel: *mut AParcel, result: &PnscrResultParcel) -> BinderStatus {
    let start_pos = AParcel_getDataPosition(parcel);
    AParcel_writeInt32(parcel, 0);
    AParcel_writeByteArray(
        parcel,
        result.data.as_ptr() as *const i8,
        result.data.len() as i32,
    );
    AParcel_writeByte(parcel, result.oplus_pnscr_status);
    let end_pos = AParcel_getDataPosition(parcel);
    AParcel_setDataPosition(parcel, start_pos);
    AParcel_writeInt32(parcel, end_pos - start_pos);
    AParcel_setDataPosition(parcel, end_pos);
    STATUS_OK
}

fn has_nxp_hardware() -> bool {
    Path::new("/dev/nq-nci").exists()
        || Path::new("/dev/pn54x").exists()
        || Path::new("/dev/pn553").exists()
}

fn execute_nxp_pnscr(
    symbol_name: &str,
    args: &[&str],
    extract_felica_tail: bool,
) -> PnscrResultParcel {
    let _guard = match EXEC_MUTEX.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    };

    if !has_nxp_hardware() {
        log(
            LOG_LEVEL_INFO,
            LOG_TAG,
            "Non-NXP NFC hardware detected (ST21NFC). Skipping NXP pnscr execution.",
        );
        return PnscrResultParcel {
            data: Vec::new(),
            oplus_pnscr_status: PNSCR_STATUS_FAILED,
        };
    }

    let lib_name = CString::new("libpnscr2_aidl.so").unwrap();
    let handle = unsafe { dlopen(lib_name.as_ptr(), RTLD_NOW | RTLD_LOCAL) };
    if handle.is_null() {
        log(
            LOG_LEVEL_ERROR,
            LOG_TAG,
            "Failed to dlopen libpnscr2_aidl.so",
        );
        return PnscrResultParcel {
            data: Vec::new(),
            oplus_pnscr_status: PNSCR_STATUS_FAILED,
        };
    }

    let sym_c = CString::new(symbol_name).unwrap();
    let sym_ptr = unsafe { dlsym(handle, sym_c.as_ptr()) };
    if sym_ptr.is_null() {
        log(
            LOG_LEVEL_ERROR,
            LOG_TAG,
            &format!("Failed to resolve symbol {}", symbol_name),
        );
        unsafe { dlclose(handle) };
        return PnscrResultParcel {
            data: Vec::new(),
            oplus_pnscr_status: PNSCR_STATUS_FAILED,
        };
    }

    let func: PnscrFn = unsafe { std::mem::transmute(sym_ptr) };

    let c_strings: Vec<CString> = args
        .iter()
        .map(|s| CString::new(*s).unwrap())
        .collect();
    let mut c_ptrs: Vec<*mut c_char> = c_strings
        .iter()
        .map(|cs| cs.as_ptr() as *mut c_char)
        .collect();

    let mut out_len: u32 = 0;
    let mut out_buf = [0u8; 512];

    log(
        LOG_LEVEL_DEBUG,
        LOG_TAG,
        &format!("Executing NXP pnscr: {}", symbol_name),
    );

    let rc = unsafe {
        func(
            c_ptrs.len() as c_int,
            c_ptrs.as_mut_ptr(),
            &mut out_len as *mut u32,
            out_buf.as_mut_ptr(),
        )
    };

    unsafe { dlclose(handle) };

    if rc != 0 {
        log(
            LOG_LEVEL_ERROR,
            LOG_TAG,
            &format!("{} returned error code {}", symbol_name, rc),
        );
        return PnscrResultParcel {
            data: Vec::new(),
            oplus_pnscr_status: PNSCR_STATUS_FAILED,
        };
    }

    let data = if extract_felica_tail {
        if out_len >= 3 {
            let offset = (out_len - 2) as usize;
            out_buf[offset..offset + 2].to_vec()
        } else {
            return PnscrResultParcel {
                data: Vec::new(),
                oplus_pnscr_status: PNSCR_STATUS_FAILED,
            };
        }
    } else {
        out_buf[..out_len as usize].to_vec()
    };

    PnscrResultParcel {
        data,
        oplus_pnscr_status: PNSCR_STATUS_SUCCESS,
    }
}

pub unsafe extern "C" fn on_create(_args: *mut c_void) -> *mut c_void {
    std::ptr::null_mut()
}

pub unsafe extern "C" fn on_destroy(_user_data: *mut c_void) {}

pub unsafe extern "C" fn on_transact(
    _binder: *mut AIBinder,
    code: TransactionCode,
    _in_parcel: *const AParcel,
    out_parcel: *mut AParcel,
) -> BinderStatus {
    match code {
        1 => {
            // oplusEngineerNxpPnscrCurrent(out PnscrResultParcel)
            let result = execute_nxp_pnscr(
                "_Z27oplusEngineer_pnscr_currentiPPcPjPh",
                &["current", "-c", "current"],
                true,
            );
            write_status_ok(out_parcel);
            AParcel_writeInt32(out_parcel, 1);
            write_pnscr_result(out_parcel, &result);
            STATUS_OK
        }
        2 => {
            // oplusEngineerNxpPnscrFreq(out PnscrResultParcel)
            let result = execute_nxp_pnscr(
                "_Z24oplusEngineer_pnscr_freqiPPcPjPh",
                &["frequency", "-f", "frequency"],
                true,
            );
            write_status_ok(out_parcel);
            AParcel_writeInt32(out_parcel, 1);
            write_pnscr_result(out_parcel, &result);
            STATUS_OK
        }
        3 => {
            // oplusEngineer_NxpPnscrEse_3(out PnscrResultParcel)
            let result = execute_nxp_pnscr(
                "_Z24oplusEngineer_pnscr_ese3iPPcPjPh",
                &["pnscr", "-p", "ese_3"],
                false,
            );
            write_status_ok(out_parcel);
            AParcel_writeInt32(out_parcel, 1);
            write_pnscr_result(out_parcel, &result);
            STATUS_OK
        }
        4 => {
            // oplusEngineer_NxpPnscrSpc(out PnscrResultParcel)
            let result = execute_nxp_pnscr(
                "_Z30oplusEngineer_pnscr_spc_felicaiPPcPjPh",
                &["pnscr", "-p", "spc"],
                true,
            );
            write_status_ok(out_parcel);
            AParcel_writeInt32(out_parcel, 1);
            write_pnscr_result(out_parcel, &result);
            STATUS_OK
        }
        TRANSACTION_GET_INTERFACE_HASH => {
            write_status_ok(out_parcel);
            write_string(out_parcel, INTERFACE_HASH);
            STATUS_OK
        }
        TRANSACTION_GET_INTERFACE_VERSION => {
            write_status_ok(out_parcel);
            AParcel_writeInt32(out_parcel, INTERFACE_VERSION);
            STATUS_OK
        }
        _ => STATUS_UNKNOWN_TRANSACTION,
    }
}
