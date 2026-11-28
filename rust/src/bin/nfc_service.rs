//! vendor.oplus.hardware.nfc_aidl-service — registers IOplusNfc/default ONLY.
//! Threadpool 0 and OPLUS_NFC_INSTANCE match the OS15 source entry point.

use std::sync::OnceLock;

use oplus_nfc_modular::adapter::{
    ChipsetAdapter, ConfigAdapter, IChipsetAdapter, IConfigAdapter, IPackagingAdapter,
    IPlatformProfileDetector, NfcPlatformProfile, PackagingAdapter, ProfileDetector,
};
use oplus_nfc_modular::contract::{
    NFC_DESCRIPTOR, NFC_INSTANCE_ENV, NFC_LOG_TAG,
};
use oplus_nfc_modular::core::{
    self, ChipResult, InitResult, IOplusNfcHandler,
};
use oplus_nfc_modular::wire::{
    log, AIBinder, AParcel, BinderStatus, TransactionCode, LOG_LEVEL_DEBUG, LOG_LEVEL_INFO,
    STATUS_FAILED_TRANSACTION,
};

static HANDLER: OnceLock<NfcHandler> = OnceLock::new();

struct NfcHandler {
    profile: NfcPlatformProfile,
    chip: ChipsetAdapter,
    config_summary: String,
}

impl IOplusNfcHandler for NfcHandler {
    fn get_chip_version(&self) -> ChipResult {
        ChipResult {
            chip: self.chip.detect(&self.profile).id,
        }
    }

    fn initialize(&self) -> InitResult {
        log(
            LOG_LEVEL_DEBUG,
            NFC_LOG_TAG,
            &format!("initialize: {}", self.config_summary),
        );
        InitResult { status: 0 }
    }
}

unsafe extern "C" fn on_transact(
    _binder: *mut AIBinder,
    code: TransactionCode,
    _in_parcel: *const AParcel,
    out_parcel: *mut AParcel,
) -> BinderStatus {
    match HANDLER.get() {
        Some(h) => core::on_nfc_transact(h, code, out_parcel),
        None => STATUS_FAILED_TRANSACTION,
    }
}

fn main() {
    let profile = ProfileDetector.detect();
    let chip = ChipsetAdapter;
    let config = ConfigAdapter;

    let identity = config.read_project_identity();
    let selection = config.select(&profile, &identity);
    let detection = chip.detect(&profile);
    let paths = PackagingAdapter.paths(&profile);

    log(
        LOG_LEVEL_DEBUG,
        NFC_LOG_TAG,
        &format!(
            "profile={:?} chip={} ({}/{}) config={:?} fw={:?} rc_path={}",
            profile.generation,
            detection.id,
            detection.source,
            detection.name,
            selection.config_path,
            selection.firmware_target,
            paths.nfc_service
        ),
    );
    let config_summary = if selection.config_path.is_empty() {
        selection.fallback_reason.clone()
    } else {
        selection.config_path.clone()
    };

    if HANDLER
        .set(NfcHandler {
            profile,
            chip,
            config_summary,
        })
        .is_err()
    {
        log(LOG_LEVEL_INFO, NFC_LOG_TAG, "handler already installed");
        std::process::exit(1);
    }

    if core::register_service(NFC_DESCRIPTOR, NFC_LOG_TAG, NFC_INSTANCE_ENV, 0, on_transact).is_err()
    {
        std::process::exit(1);
    }
    core::set_config_ready(selection.ready);
    core::join_thread_pool();
}
