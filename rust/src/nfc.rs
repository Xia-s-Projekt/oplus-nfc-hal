// IOplusNfc implementation.
//
// Interface: vendor.oplus.hardware.nfc.IOplusNfc
// Version: 2
// Hash: 0cb837fe7b895e8d294b19622baae77f0e377bda

use std::ffi::{c_ulong, c_void, CString};
use std::fs;
use std::path::Path;

use crate::wire::{
    close, get_errno, ioctl, log, open, write_status_ok, write_string, AIBinder, AParcel,
    AParcel_writeByte, AParcel_writeInt32, BinderStatus, TransactionCode, LOG_LEVEL_DEBUG,
    LOG_LEVEL_ERROR, O_RDWR, STATUS_OK, STATUS_UNKNOWN_TRANSACTION,
    TRANSACTION_GET_INTERFACE_HASH, TRANSACTION_GET_INTERFACE_VERSION,
};

pub const DESCRIPTOR: &str = "vendor.oplus.hardware.nfc.IOplusNfc";
pub const INTERFACE_VERSION: i32 = 2;
pub const INTERFACE_HASH: &str = "0cb837fe7b895e8d294b19622baae77f0e377bda";
pub const LOG_TAG: &str = "vendor.oplus.hardware.nfc_aidl-V1-service";

pub const CHIP_NQ330: i8 = 0;
pub const CHIP_NQ310: i8 = 1;
pub const CHIP_SN100T: i8 = 2;
pub const CHIP_SN100F: i8 = 3;
pub const CHIP_SN100U: i8 = 4;
pub const CHIP_ST21H: i8 = 5;
pub const CHIP_ST54H: i8 = 6;
pub const CHIP_ST54J: i8 = 7;
pub const CHIP_CXD2248: i8 = 8;
pub const CHIP_CXD2252: i8 = 9;
pub const CHIP_PN557: i8 = 10;
pub const CHIP_SN110T: i8 = 11;
pub const CHIP_PN560: i8 = 12;
pub const CHIP_SN220T: i8 = 13;
pub const CHIP_THN31: i8 = 14;
pub const CHIP_GSN11: i8 = 15;
pub const CHIP_MAX: i8 = 16;
pub const CHIP_NONE: i8 = 17;
pub const CHIP_SN220F: i8 = 18;
pub const CHIP_SN220P: i8 = 19;
pub const CHIP_SN220U: i8 = 20;

const NQ_NCI_CHIP_TYPE_IOCTL: u64 = 0x4004e909;
const NQ_NCI_ID_SN220T: u8 = 0xc1;
const NQ_NCI_ID_PN560: u8 = 0xca;

const NAME_TABLE: &[(&str, i8)] = &[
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
];

fn name_to_chip(name: &str) -> i8 {
    let lower = name.trim().to_lowercase();
    for &(entry_name, val) in NAME_TABLE {
        if lower == entry_name {
            return val;
        }
    }
    -1
}

fn read_first_line(path: &str) -> Option<String> {
    let content = fs::read_to_string(path).ok()?;
    content.lines().next().map(|s| s.trim().to_string())
}

fn scan_driver_nodes() -> i8 {
    if Path::new("/dev/nq-nci").exists() {
        let path_c = CString::new("/dev/nq-nci").unwrap();
        let fd = unsafe { open(path_c.as_ptr(), O_RDWR) };
        if fd < 0 {
            log(
                LOG_LEVEL_ERROR,
                LOG_TAG,
                &format!("NQ open error retcode = {}, errno = {}", fd, get_errno()),
            );
            return CHIP_SN100T;
        }
        let rc = unsafe { ioctl(fd, NQ_NCI_CHIP_TYPE_IOCTL as c_ulong, std::ptr::null_mut::<c_void>()) };
        unsafe { close(fd) };
        if rc < 0 {
            log(
                LOG_LEVEL_ERROR,
                LOG_TAG,
                &format!("Ioctl call fail with errno = {}", get_errno()),
            );
            return CHIP_SN100T;
        }
        let chip = (rc & 0xff) as u8;
        log(
            LOG_LEVEL_DEBUG,
            LOG_TAG,
            &format!("/dev/nq-nci exist, chip type is 0x{:02x}", chip),
        );
        if chip == NQ_NCI_ID_SN220T {
            return CHIP_SN220T;
        }
        if chip == NQ_NCI_ID_PN560 {
            return CHIP_PN560;
        }
        log(
            LOG_LEVEL_DEBUG,
            LOG_TAG,
            "/dev/nq-nci exist, chip type is SN100T",
        );
        return CHIP_SN100T;
    }
    if Path::new("/dev/pn553").exists() {
        log(
            LOG_LEVEL_DEBUG,
            LOG_TAG,
            "/dev/pn553 exist, chip type is NQ330",
        );
        return CHIP_NQ330;
    }
    if Path::new("/dev/st54spi").exists() {
        log(
            LOG_LEVEL_DEBUG,
            LOG_TAG,
            "/dev/st54spi exist, chip type is ST54H",
        );
        return CHIP_ST54H;
    }
    if Path::new("/dev/st21nfc").exists() {
        log(
            LOG_LEVEL_DEBUG,
            LOG_TAG,
            "/dev/st21nfc exist, chip type is ST21H",
        );
        return CHIP_ST21H;
    }

    log(
        LOG_LEVEL_ERROR,
        LOG_TAG,
        "No nfc driver found, device not support nfc!!!",
    );
    CHIP_MAX
}

pub fn get_chipset() -> i8 {
    // 1. Proc nodes
    let proc_nodes = ["/proc/oplus_nfc/chipset", "/proc/oppo_nfc/chipset"];
    let mut node_present = false;
    for node in &proc_nodes {
        if Path::new(node).exists() {
            node_present = true;
            if let Some(line) = read_first_line(node) {
                log(
                    LOG_LEVEL_DEBUG,
                    LOG_TAG,
                    &format!("Read from file feature = {}", line),
                );
                let chip = name_to_chip(&line);
                if chip >= 0 {
                    return chip;
                }
            } else {
                log(
                    LOG_LEVEL_DEBUG,
                    LOG_TAG,
                    &format!("Onfc chipset node {}, don't exist, using next plan", node),
                );
            }
            break;
        }
    }
    if !node_present {
        log(
            LOG_LEVEL_DEBUG,
            LOG_TAG,
            "Chipset node not found, using ref file",
        );
    }

    // 2. ODM reference file
    let ref_file = "/odm/etc/nfc/nfc_chipset_ref";
    if let Some(line) = read_first_line(ref_file) {
        log(
            LOG_LEVEL_DEBUG,
            LOG_TAG,
            &format!("getChipset without cdt, chipset = {}", line),
        );
        let chip = name_to_chip(&line);
        if chip >= 0 {
            return chip;
        }
        log(
            LOG_LEVEL_DEBUG,
            LOG_TAG,
            "Didn't find any chipset, return from driver",
        );
    } else {
        log(LOG_LEVEL_DEBUG, LOG_TAG, "Ref file is null, return");
    }

    // 3. Scan driver nodes
    scan_driver_nodes()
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
            // byte getChipVersion()
            let chip = get_chipset();
            write_status_ok(out_parcel);
            AParcel_writeByte(out_parcel, chip);
            STATUS_OK
        }
        2 => {
            // int initialize()
            write_status_ok(out_parcel);
            AParcel_writeInt32(out_parcel, 0);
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
