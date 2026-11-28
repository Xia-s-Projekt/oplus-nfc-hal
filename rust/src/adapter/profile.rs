//! A0 — OS generation / capability detection from audit signals 1-3, 5.

use super::path_exists;
use crate::wire::get_prop;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsGeneration {
    Os15,
    Os16,
}

#[derive(Debug, Clone)]
pub struct NfcPlatformProfile {
    pub generation: OsGeneration,
    pub nxp_aidl_stack_present: bool,
    pub esepower_present: bool,
    pub config_ref_present: bool,
    pub pnscr_dir_present: bool,
    pub tms_node_present: bool,
    pub generated_ndk_sidecars: bool,
}

impl Default for NfcPlatformProfile {
    fn default() -> Self {
        Self {
            generation: OsGeneration::Os15,
            nxp_aidl_stack_present: false,
            esepower_present: false,
            config_ref_present: false,
            pnscr_dir_present: false,
            tms_node_present: false,
            generated_ndk_sidecars: false,
        }
    }
}

pub trait IPlatformProfileDetector {
    fn detect(&self) -> NfcPlatformProfile;
}

pub struct ProfileDetector;

impl IPlatformProfileDetector for ProfileDetector {
    fn detect(&self) -> NfcPlatformProfile {
        let mut p = NfcPlatformProfile::default();
        p.config_ref_present = path_exists("/odm/etc/nfc/nfc_conf_ref")
            || path_exists("/odm/etc/nfc/nfc_fw_ref");
        p.pnscr_dir_present = path_exists("/odm/etc/nfc/pnscr/libnfc-nxp-pnscr.conf");
        p.nxp_aidl_stack_present = path_exists("/odm/etc/vintf/manifest/nfc-service-nxp.xml")
            || path_exists("/odm/lib64/vendor.nxp.nxpnfc_aidl-V1-ndk.so");
        p.esepower_present = path_exists("/odm/lib64/vendor.oplus.hardware.nfc.esepower@1.0.so")
            || path_exists("/odm/etc/vintf/manifest/manifest-esepower-service.xml");
        p.tms_node_present = path_exists("/dev/tms_nfc");
        p.generated_ndk_sidecars =
            path_exists("/odm/lib64/vendor.oplus.hardware.nfc_aidl-V2-ndk.so")
                || path_exists("/odm/lib64/vendor.oplus.hardware.nfcExtns-V1-ndk.so");

        // Any OS16-only artifact wins (audit §4 signals 1-3, 5).
        if p.config_ref_present
            || p.pnscr_dir_present
            || p.nxp_aidl_stack_present
            || p.tms_node_present
            || p.generated_ndk_sidecars
        {
            p.generation = OsGeneration::Os16;
        }

        // Coarse qualifier, not a detection input (audit signal 6 is [U]).
        let _ = get_prop("ro.build.version.release");
        p
    }
}
