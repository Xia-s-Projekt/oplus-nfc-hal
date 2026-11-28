//! A1 — chipset / driver-node adapter. OS15 chain plus OS16 /dev/tms_nfc.

use std::ffi::{c_void, CString};
use std::os::raw::c_ulong;

use super::{path_exists, read_first_line, NfcPlatformProfile};
use crate::contract::NFC_LOG_TAG;
use crate::wire::{
    close, get_errno, ioctl, log, open, AIBinder, AParcel, BinderStatus, LOG_LEVEL_DEBUG,
    LOG_LEVEL_ERROR, O_RDWR,
};

/// Wire values are the OS15 NAME_TABLE contract. OS16-only entries are
/// UNRESOLVED placeholders (no native REA engine was available to recover them).
pub type ChipId = i8;
pub const CHIP_NQ330: ChipId = 0;
pub const CHIP_NQ310: ChipId = 1;
pub const CHIP_SN100T: ChipId = 2;
pub const CHIP_SN100F: ChipId = 3;
pub const CHIP_SN100U: ChipId = 4;
pub const CHIP_ST21H: ChipId = 5;
pub const CHIP_ST54H: ChipId = 6;
pub const CHIP_ST54J: ChipId = 7;
pub const CHIP_CXD2248: ChipId = 8;
pub const CHIP_CXD2252: ChipId = 9;
pub const CHIP_PN557: ChipId = 10;
pub const CHIP_SN110T: ChipId = 11;
pub const CHIP_PN560: ChipId = 12;
pub const CHIP_SN220T: ChipId = 13;
pub const CHIP_THN31: ChipId = 14;
pub const CHIP_GSN11: ChipId = 15;
pub const CHIP_MAX: ChipId = 16;
pub const CHIP_NONE: ChipId = 17;
pub const CHIP_SN220F: ChipId = 18;
pub const CHIP_SN220P: ChipId = 19;
pub const CHIP_SN220U: ChipId = 20;
// OS16-only entries recovered without wire evidence. On the X6739 target the
// only NFC driver node is /dev/st21nfc; /dev/tms_nfc and /dev/nq-nci are absent,
// so neither placeholder is reachable here. They stay as unsupported values
// rather than being assigned a guessed positive chip id.
pub const CHIP_PN560DZ: ChipId = -1; // [U] OS16-only, unsupported on target
pub const CHIP_TMS31F: ChipId = -2;  // [U] OS16-only, unsupported on target
pub const CHIP_UNKNOWN: ChipId = -3; // skeleton sentinel; OS15 source returned -1

pub struct ChipDetection {
    pub id: ChipId,
    pub name: String,
    pub source: &'static str, // "proc" | "ref" | "driver" | "fallback"
    pub from_oplus_driver: bool,
}

pub trait IChipsetAdapter {
    fn detect(&self, profile: &NfcPlatformProfile) -> ChipDetection;
}

pub struct ChipsetAdapter;

const NAME_TABLE: &[(&str, ChipId)] = &[
    ("nq330", CHIP_NQ330),
    ("nq310", CHIP_NQ310),
    ("sn100t", CHIP_SN100T),
    ("sn100f", CHIP_SN100F),
    ("sn100u", CHIP_SN100U),
    ("st21h", CHIP_ST21H),
    ("st54h", CHIP_ST54H),
    ("st54j", CHIP_ST54J),
    ("cdx2248", CHIP_CXD2248),
    ("cdx2252", CHIP_CXD2252),
    ("pn557", CHIP_PN557),
    ("sn110t", CHIP_SN110T),
    ("pn560", CHIP_PN560),
    ("sn220t", CHIP_SN220T),
    ("sn220f", CHIP_SN220F),
    ("sn220p", CHIP_SN220P),
    ("sn220u", CHIP_SN220U),
    ("thn31", CHIP_THN31),
    ("gsn11", CHIP_GSN11),
    ("pn560dz", CHIP_PN560DZ), // [U]
    ("tms31f", CHIP_TMS31F),   // [U]
];

pub fn name_to_chip(name: &str) -> ChipId {
    let lower = name.trim().to_lowercase();
    for &(entry, id) in NAME_TABLE {
        if lower == entry {
            return id;
        }
    }
    CHIP_UNKNOWN
}

const NQ_NCI_CHIP_TYPE_IOCTL: c_ulong = 0x4004E909;
const NQ_NCI_ID_SN220T: u8 = 0xC1;
const NQ_NCI_ID_PN560: u8 = 0xCA;

fn scan_driver_nodes(profile: &NfcPlatformProfile) -> ChipDetection {
    if profile.tms_node_present && path_exists("/dev/tms_nfc") {
        return ChipDetection {
            id: CHIP_TMS31F,
            name: "tms31f".to_string(),
            source: "driver",
            from_oplus_driver: true,
        };
    }
    if path_exists("/dev/nq-nci") {
        let path = match CString::new("/dev/nq-nci") {
            Ok(p) => p,
            Err(_) => {
                return ChipDetection {
                    id: CHIP_SN100T,
                    name: "sn100t".to_string(),
                    source: "driver",
                    from_oplus_driver: true,
                }
            }
        };
        let fd = unsafe { open(path.as_ptr(), O_RDWR) };
        if fd < 0 {
            log(
                LOG_LEVEL_ERROR,
                NFC_LOG_TAG,
                &format!("NQ open error retcode = {}, errno = {}", fd, get_errno()),
            );
            return ChipDetection {
                id: CHIP_SN100T,
                name: "sn100t".to_string(),
                source: "driver",
                from_oplus_driver: true,
            };
        }
        let rc = unsafe { ioctl(fd, NQ_NCI_CHIP_TYPE_IOCTL, std::ptr::null_mut::<c_void>()) };
        unsafe { close(fd) };
        if rc < 0 {
            log(
                LOG_LEVEL_ERROR,
                NFC_LOG_TAG,
                &format!("Ioctl call fail with errno = {}", get_errno()),
            );
            return ChipDetection {
                id: CHIP_SN100T,
                name: "sn100t".to_string(),
                source: "driver",
                from_oplus_driver: true,
            };
        }
        let chip = (rc & 0xff) as u8;
        log(
            LOG_LEVEL_DEBUG,
            NFC_LOG_TAG,
            &format!("/dev/nq-nci exist, chip type is 0x{:02x}", chip),
        );
        let (id, name) = if chip == NQ_NCI_ID_SN220T {
            (CHIP_SN220T, "sn220t")
        } else if chip == NQ_NCI_ID_PN560 {
            (CHIP_PN560, "pn560")
        } else {
            (CHIP_SN100T, "sn100t")
        };
        return ChipDetection {
            id,
            name: name.to_string(),
            source: "driver",
            from_oplus_driver: true,
        };
    }
    for (node, id, name) in [
        ("/dev/pn553", CHIP_NQ330, "nq330"),
        ("/dev/st54spi", CHIP_ST54H, "st54h"),
        ("/dev/st21nfc", CHIP_ST21H, "st21h"),
    ] {
        if path_exists(node) {
            return ChipDetection {
                id,
                name: name.to_string(),
                source: "driver",
                from_oplus_driver: true,
            };
        }
    }
    log(
        LOG_LEVEL_ERROR,
        NFC_LOG_TAG,
        "No nfc driver found, device not support nfc!!!",
    );
    ChipDetection {
        id: CHIP_MAX,
        name: String::new(),
        source: "fallback",
        from_oplus_driver: false,
    }
}

impl IChipsetAdapter for ChipsetAdapter {
    fn detect(&self, profile: &NfcPlatformProfile) -> ChipDetection {
        // 1. proc nodes (identical on OS15 and OS16).
        for node in ["/proc/oplus_nfc/chipset", "/proc/oppo_nfc/chipset"] {
            if path_exists(node) {
                if let Some(line) = read_first_line(node) {
                    log(
                        LOG_LEVEL_DEBUG,
                        NFC_LOG_TAG,
                        &format!("Read from file feature = {}", line),
                    );
                    let id = name_to_chip(&line);
                    if id != CHIP_UNKNOWN {
                        return ChipDetection {
                            id,
                            name: line,
                            source: "proc",
                            from_oplus_driver: false,
                        };
                    }
                }
                break;
            }
        }

        // 2. ODM chipset reference file (literal present in both generations).
        if let Some(line) = read_first_line("/odm/etc/nfc/nfc_chipset_ref") {
            log(
                LOG_LEVEL_DEBUG,
                NFC_LOG_TAG,
                &format!("getChipset without cdt, chipset = {}", line),
            );
            let id = name_to_chip(&line);
            if id != CHIP_UNKNOWN {
                return ChipDetection {
                    id,
                    name: line,
                    source: "ref",
                    from_oplus_driver: false,
                };
            }
        }

        // 3. Driver nodes; OS16 adds /dev/tms_nfc -> tms31f.
        scan_driver_nodes(profile)
    }
}

// Keep the binder FFI types referenced so the module's ABI surface is explicit.
#[allow(dead_code)]
type _UnusedBinderFfi = (AIBinder, AParcel, BinderStatus);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsupported_os16_chip_ids_are_not_positive_ids() {
        assert!(CHIP_PN560DZ < 0);
        assert!(CHIP_TMS31F < 0);
        assert_eq!(name_to_chip("pn560dz"), CHIP_PN560DZ);
        assert_eq!(name_to_chip("tms31f"), CHIP_TMS31F);
    }

    #[test]
    fn target_st21nfc_name_has_no_guessed_chip_id() {
        assert_eq!(name_to_chip("st21nfc"), CHIP_UNKNOWN);
    }
}
