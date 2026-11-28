//! C0 — frozen Oplus NFC AIDL contract. No device access, no OS branching.
//! Values are from nfc_pilot.md N1 (OS15 source == OS16 shipped manifests/bytes).

// IOplusNfc v2 — hash 0cb837fe...
pub const NFC_DESCRIPTOR: &str = "vendor.oplus.hardware.nfc.IOplusNfc";
pub const NFC_VERSION: i32 = 2;
pub const NFC_HASH: &str = "0cb837fe7b895e8d294b19622baae77f0e377bda";
pub const NFC_LOG_TAG: &str = "vendor.oplus.hardware.nfc_aidl-V1-service";
pub const TX_GET_CHIP_VERSION: u32 = 1; // byte getChipVersion()
pub const TX_INITIALIZE: u32 = 2;       // int initialize()

// INfcExtns v1 — hash 7315cc2a...
pub const EXTNS_DESCRIPTOR: &str = "vendor.oplus.hardware.nfcExtns.INfcExtns";
pub const EXTNS_VERSION: i32 = 1;
pub const EXTNS_HASH: &str = "7315cc2a1bd9a2d5ad60fc9763adc46e0734a15d";
pub const EXTNS_LOG_TAG: &str = "NfcExtns_HAL";
pub const TX_PNSCR_CURRENT: u32 = 1;
pub const TX_PNSCR_FREQ: u32 = 2;
pub const TX_PNSCR_ESE3: u32 = 3;
pub const TX_PNSCR_SPC: u32 = 4;

// AIDL reserved transactions (identical for both interfaces).
pub const TX_GET_INTERFACE_VERSION: u32 = 0xFFFFFF;
pub const TX_GET_INTERFACE_HASH: u32 = 0xFFFFFE;

// PnscrResultParcel { byte[] data; byte oplusPnscrStatus } wire framing.
pub const PNSCR_NESTED_MARKER: i32 = 1;
pub const PNSCR_STATUS_SUCCESS: i8 = 0;
pub const PNSCR_STATUS_FAILED: i8 = 1;
pub const PNSCR_STATUS_IOERROR: i8 = 3;
pub const PNSCR_LIB: &str = "libpnscr2_aidl.so";
pub const PNSCR_BUF_SIZE: usize = 512;

// Frozen symbols (identical OS15 source and OS16 imports).
pub const SYM_PNSCR_CURRENT: &str = "_Z27oplusEngineer_pnscr_currentiPPcPjPh";
pub const SYM_PNSCR_FREQ: &str = "_Z24oplusEngineer_pnscr_freqiPPcPjPh";
pub const SYM_PNSCR_ESE3: &str = "_Z24oplusEngineer_pnscr_ese3iPPcPjPh";
pub const SYM_PNSCR_SPC: &str = "_Z30oplusEngineer_pnscr_spc_felicaiPPcPjPh";

// Property shared by both services.
pub const CONFIG_READY_PROPERTY: &str = "vendor.nfc_se.config_ready";

// Service instance suffix overrides retained from OS15.
pub const NFC_INSTANCE_ENV: &str = "OPLUS_NFC_INSTANCE";
pub const EXTNS_INSTANCE_ENV: &str = "OPLUS_NFCEXTNS_INSTANCE";
