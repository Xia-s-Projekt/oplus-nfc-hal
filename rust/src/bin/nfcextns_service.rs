//! vendor.oplus.hardware.nfcExtns-service — registers INfcExtns/default ONLY.
//! Threadpool 1 and OPLUS_NFCEXTNS_INSTANCE match the OS15 source entry point.

use std::sync::OnceLock;

use oplus_nfc_modular::adapter::{
    IPnscrAdapter, IPlatformProfileDetector, Method, NfcPlatformProfile, PnscrAdapter,
    PnscrRequest, ProfileDetector,
};
use oplus_nfc_modular::contract::{EXTNS_DESCRIPTOR, EXTNS_INSTANCE_ENV, EXTNS_LOG_TAG};
use oplus_nfc_modular::core::{self, INfcExtnsHandler, PnscrParcel};
use oplus_nfc_modular::wire::{
    log, AIBinder, AParcel, BinderStatus, TransactionCode, LOG_LEVEL_DEBUG, LOG_LEVEL_INFO,
    STATUS_FAILED_TRANSACTION,
};

static HANDLER: OnceLock<ExtnsHandler> = OnceLock::new();

struct ExtnsHandler {
    profile: NfcPlatformProfile,
    pnscr: PnscrAdapter,
}

impl ExtnsHandler {
    fn run(&self, method: Method) -> PnscrParcel {
        let result = self
            .pnscr
            .execute(&self.profile, &PnscrRequest { method });
        PnscrParcel {
            data: result.data,
            status: result.status,
        }
    }
}

impl INfcExtnsHandler for ExtnsHandler {
    fn current(&self) -> PnscrParcel {
        self.run(Method::Current)
    }
    fn freq(&self) -> PnscrParcel {
        self.run(Method::Freq)
    }
    fn ese3(&self) -> PnscrParcel {
        self.run(Method::Ese3)
    }
    fn spc(&self) -> PnscrParcel {
        self.run(Method::Spc)
    }
}

unsafe extern "C" fn on_transact(
    _binder: *mut AIBinder,
    code: TransactionCode,
    _in_parcel: *const AParcel,
    out_parcel: *mut AParcel,
) -> BinderStatus {
    match HANDLER.get() {
        Some(h) => core::on_extns_transact(h, code, out_parcel),
        None => STATUS_FAILED_TRANSACTION,
    }
}

fn main() {
    let profile = ProfileDetector.detect();
    log(
        LOG_LEVEL_DEBUG,
        EXTNS_LOG_TAG,
        &format!(
            "profile={:?} tms_node={} nxp_capable={}",
            profile.generation,
            profile.tms_node_present,
            PnscrAdapter.is_nxp_capable(&profile)
        ),
    );

    if HANDLER.set(ExtnsHandler {
        profile,
        pnscr: PnscrAdapter,
    }).is_err() {
        log(LOG_LEVEL_INFO, EXTNS_LOG_TAG, "handler already installed");
        std::process::exit(1);
    }

    if core::register_service(
        EXTNS_DESCRIPTOR,
        EXTNS_LOG_TAG,
        EXTNS_INSTANCE_ENV,
        1,
        on_transact,
    )
    .is_err()
    {
        std::process::exit(1);
    }
    core::join_thread_pool();
}
