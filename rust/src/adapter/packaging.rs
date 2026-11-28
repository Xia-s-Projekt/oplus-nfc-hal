//! A4 — init rc install-path adapter (D5, corrected by nfc_pilot_verify.md).
//! Diagnostic only: the binary never interprets these paths at runtime;
//! install/packaging resolves them. OS15 scripts and the OS15 zip both use
//! /vendor/bin/hw; OS16 etc/init/*.rc uses /odm/bin/hw.

use super::{NfcPlatformProfile, OsGeneration};

pub struct PackagePaths {
    pub nfc_service: &'static str,
    pub extns_service: &'static str,
}

pub trait IPackagingAdapter {
    fn paths(&self, profile: &NfcPlatformProfile) -> PackagePaths;
}

pub struct PackagingAdapter;

impl IPackagingAdapter for PackagingAdapter {
    fn paths(&self, profile: &NfcPlatformProfile) -> PackagePaths {
        if profile.generation == OsGeneration::Os16 {
            PackagePaths {
                nfc_service: "/odm/bin/hw/vendor.oplus.hardware.nfc_aidl-service",
                extns_service: "/odm/bin/hw/vendor.oplus.hardware.nfcExtns-service",
            }
        } else {
            PackagePaths {
                nfc_service: "/vendor/bin/hw/vendor.oplus.hardware.nfc_aidl-service",
                extns_service: "/vendor/bin/hw/vendor.oplus.hardware.nfcExtns-service",
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os16_rc_paths() {
        let p = NfcPlatformProfile {
            generation: OsGeneration::Os16,
            ..Default::default()
        };
        let paths = PackagingAdapter.paths(&p);
        assert!(paths.nfc_service.starts_with("/odm/bin/hw/"));
        assert!(paths.extns_service.starts_with("/odm/bin/hw/"));
    }

    #[test]
    fn os15_rc_paths() {
        let paths = PackagingAdapter.paths(&NfcPlatformProfile::default());
        assert!(paths.nfc_service.starts_with("/vendor/bin/hw/"));
    }
}
