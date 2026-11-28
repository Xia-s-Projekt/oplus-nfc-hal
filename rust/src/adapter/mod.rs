//! A0-A4 — every OS15/OS16 divergence lives here. The AIDL core sees only
//! the handler traits in `crate::core`, never a path, property, ioctl or dlsym.

pub mod chipset;
pub mod config;
pub mod packaging;
pub mod pnscr;
pub mod profile;

pub use chipset::{ChipDetection, ChipId, ChipsetAdapter, IChipsetAdapter};
pub use config::{ConfigAdapter, ConfigSelection, IConfigAdapter, ProjectIdentity};
pub use packaging::{IPackagingAdapter, PackagePaths, PackagingAdapter};
pub use pnscr::{
    IPnscrAdapter, Method, PnscrAdapter, PnscrRequest, PnscrResult,
};
pub use profile::{
    IPlatformProfileDetector, NfcPlatformProfile, OsGeneration, ProfileDetector,
};

use std::path::Path;

pub fn path_exists(path: &str) -> bool {
    Path::new(path).exists()
}

pub fn read_first_line(path: &str) -> Option<String> {
    std::fs::read_to_string(path)
        .ok()?
        .lines()
        .next()
        .map(|s| s.trim().to_string())
}
