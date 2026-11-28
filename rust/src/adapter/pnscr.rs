//! A3 — PNSCR2 adapter with dual linkage: dlsym(RTLD_DEFAULT) first (OS16
//! DT_NEEDED/global-scope case), dlopen fallback (OS15), graceful status=1.

use std::ffi::{c_char, c_void, CString};
use std::os::raw::c_int;
use std::sync::Mutex;

use super::{path_exists, NfcPlatformProfile};
use crate::contract::{
    PNSCR_BUF_SIZE, PNSCR_LIB, PNSCR_STATUS_FAILED, PNSCR_STATUS_IOERROR, PNSCR_STATUS_SUCCESS,
    SYM_PNSCR_CURRENT, SYM_PNSCR_ESE3, SYM_PNSCR_FREQ, SYM_PNSCR_SPC, EXTNS_LOG_TAG,
};
use crate::wire::{
    dlclose, dlopen, dlsym, log, LOG_LEVEL_DEBUG, LOG_LEVEL_ERROR, LOG_LEVEL_INFO, RTLD_DEFAULT,
    RTLD_LOCAL, RTLD_NOW,
};

type PnscrFn = unsafe extern "C" fn(
    argc: c_int,
    argv: *mut *mut c_char,
    out_len: *mut u32,
    out_buf: *mut u8,
) -> c_int;

static EXEC_MUTEX: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy)]
pub struct PnscrRequest {
    pub method: Method,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Current,
    Freq,
    Ese3,
    Spc,
}

pub struct PnscrResult {
    pub data: Vec<u8>,
    pub status: i8,
}

impl Default for PnscrResult {
    fn default() -> Self {
        Self {
            data: Vec::new(),
            status: PNSCR_STATUS_FAILED,
        }
    }
}

pub trait IPnscrAdapter {
    fn is_nxp_capable(&self, profile: &NfcPlatformProfile) -> bool;
    fn execute(&self, profile: &NfcPlatformProfile, req: &PnscrRequest) -> PnscrResult;
}

pub struct PnscrAdapter;

struct PnscrSpec {
    symbol: &'static str,
    argv: [&'static str; 3],
    felica_tail: bool,
}

fn spec_for(method: Method) -> PnscrSpec {
    match method {
        Method::Current => PnscrSpec {
            symbol: SYM_PNSCR_CURRENT,
            argv: ["current", "-c", "current"],
            felica_tail: true,
        },
        Method::Freq => PnscrSpec {
            symbol: SYM_PNSCR_FREQ,
            argv: ["frequency", "-f", "frequency"],
            felica_tail: true,
        },
        Method::Ese3 => PnscrSpec {
            symbol: SYM_PNSCR_ESE3,
            argv: ["pnscr", "-p", "ese_3"],
            felica_tail: false,
        },
        Method::Spc => PnscrSpec {
            symbol: SYM_PNSCR_SPC,
            argv: ["pnscr", "-p", "spc"],
            felica_tail: true,
        },
    }
}

/// Felica responses keep only the trailing 2 bytes; other methods return the
/// whole buffer. None means the OS15 source would have failed (status=1).
fn extract_payload(buf: &[u8], out_len: usize, felica_tail: bool) -> Option<Vec<u8>> {
    if out_len > buf.len() {
        return None;
    }
    if felica_tail {
        if out_len < 3 {
            return None;
        }
        let offset = out_len - 2;
        Some(buf[offset..out_len].to_vec())
    } else {
        Some(buf[..out_len].to_vec())
    }
}

impl IPnscrAdapter for PnscrAdapter {
    fn is_nxp_capable(&self, profile: &NfcPlatformProfile) -> bool {
        // OS15 gate; OS16 adds /dev/tms_nfc. The real detected profile must be
        // passed in (skeleton initially used a default profile -> dead gate).
        path_exists("/dev/nq-nci")
            || path_exists("/dev/pn54x")
            || path_exists("/dev/pn553")
            || (profile.tms_node_present && path_exists("/dev/tms_nfc"))
    }

    fn execute(&self, profile: &NfcPlatformProfile, req: &PnscrRequest) -> PnscrResult {
        let _guard = match EXEC_MUTEX.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };

        if !self.is_nxp_capable(profile) {
            log(
                LOG_LEVEL_INFO,
                EXTNS_LOG_TAG,
                "Non-NXP NFC hardware detected (ST21NFC). Skipping NXP pnscr execution.",
            );
            return PnscrResult::default();
        }

        let spec = spec_for(req.method);
        let symbol = match CString::new(spec.symbol) {
            Ok(s) => s,
            Err(_) => return PnscrResult::default(),
        };

        // Step 1: OS16 — libpnscr2_aidl.so is DT_NEEDED by the shipped
        // nfcExtns-service, so its symbols are already in global scope.
        let mut fn_ptr = unsafe { dlsym(RTLD_DEFAULT, symbol.as_ptr()) };
        let mut owned_handle: *mut c_void = std::ptr::null_mut();

        // Step 2: OS15 — dlopen fallback.
        if fn_ptr.is_null() {
            let lib = match CString::new(PNSCR_LIB) {
                Ok(l) => l,
                Err(_) => return PnscrResult::default(),
            };
            owned_handle = unsafe { dlopen(lib.as_ptr(), RTLD_NOW | RTLD_LOCAL) };
            if owned_handle.is_null() {
                log(
                    LOG_LEVEL_ERROR,
                    EXTNS_LOG_TAG,
                    "Failed to dlopen libpnscr2_aidl.so",
                );
                return PnscrResult::default();
            }
            fn_ptr = unsafe { dlsym(owned_handle, symbol.as_ptr()) };
            if fn_ptr.is_null() {
                log(
                    LOG_LEVEL_ERROR,
                    EXTNS_LOG_TAG,
                    &format!("Failed to resolve symbol {}", spec.symbol),
                );
                unsafe { dlclose(owned_handle) };
                return PnscrResult::default();
            }
        }

        // SAFETY: fn_ptr was resolved from the frozen C++ mangled symbol whose
        // signature is int(int, char**, uint32_t*, uint8_t*) (OS15 source +
        // OS16 imports). Caller argv/out_len/out_buf all outlive the call.
        let func: PnscrFn = unsafe { std::mem::transmute(fn_ptr) };

        let c_strings: Vec<CString> = spec
            .argv
            .iter()
            .map(|s| CString::new(*s).expect("static argv has no NUL"))
            .collect();
        let mut c_ptrs: Vec<*mut c_char> = c_strings
            .iter()
            .map(|cs| cs.as_ptr() as *mut c_char)
            .collect();
        let mut out_len: u32 = 0;
        let mut out_buf = [0u8; PNSCR_BUF_SIZE];

        log(
            LOG_LEVEL_DEBUG,
            EXTNS_LOG_TAG,
            &format!("Executing NXP pnscr: {}", spec.symbol),
        );
        let rc = unsafe {
            func(
                c_ptrs.len() as c_int,
                c_ptrs.as_mut_ptr(),
                &mut out_len as *mut u32,
                out_buf.as_mut_ptr(),
            )
        };
        if !owned_handle.is_null() {
            unsafe { dlclose(owned_handle) };
        }

        if rc != 0 {
            log(
                LOG_LEVEL_ERROR,
                EXTNS_LOG_TAG,
                &format!("{} returned error code {}", spec.symbol, rc),
            );
            return PnscrResult::default();
        }
        match extract_payload(&out_buf, out_len as usize, spec.felica_tail) {
            Some(data) => PnscrResult {
                data,
                status: PNSCR_STATUS_SUCCESS,
            },
            None => {
                // Bounds guard added vs OS15: never read past the 512-byte buf.
                PnscrResult {
                    data: Vec::new(),
                    status: PNSCR_STATUS_IOERROR,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frozen_symbol_map_and_argv() {
        assert_eq!(spec_for(Method::Current).symbol, SYM_PNSCR_CURRENT);
        assert_eq!(spec_for(Method::Current).argv, ["current", "-c", "current"]);
        assert_eq!(spec_for(Method::Freq).argv, ["frequency", "-f", "frequency"]);
        assert_eq!(spec_for(Method::Ese3).argv, ["pnscr", "-p", "ese_3"]);
        assert_eq!(spec_for(Method::Spc).argv, ["pnscr", "-p", "spc"]);
        assert!(spec_for(Method::Ese3).felica_tail == false);
        assert!(spec_for(Method::Spc).felica_tail);
    }

    #[test]
    fn felica_tail_and_bounds() {
        let buf = [1u8, 2, 3, 4, 5, 6, 7, 8];
        assert_eq!(extract_payload(&buf, 8, true), Some(vec![7, 8]));
        assert_eq!(extract_payload(&buf, 4, false), Some(vec![1, 2, 3, 4]));
        assert_eq!(extract_payload(&buf, 2, true), None);
        assert_eq!(extract_payload(&buf, 9, false), None);
    }
}
