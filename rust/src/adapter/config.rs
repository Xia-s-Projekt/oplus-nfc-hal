//! A2 — PID config / firmware adapter driven by nfc_conf_ref + nfc_fw_ref.
//! The ref grammar and PID/firmware families are observed in OS16 etc/nfc/;
//! the exact OS16 branch conditions are [I] (no decompiler was available).

use super::{path_exists, read_first_line, NfcPlatformProfile, OsGeneration};
use crate::wire::get_prop;

pub struct ProjectIdentity {
    pub separate_soft: String,
    pub build_product: String,
    pub prj_name: String,
    pub prj_version: String,
    pub region: String,
}

pub struct ConfigSelection {
    pub config_path: String,
    pub firmware_target: String,
    pub ready: bool,
    pub fallback_reason: String,
}

pub trait IConfigAdapter {
    fn read_project_identity(&self) -> ProjectIdentity;
    fn select(&self, profile: &NfcPlatformProfile, id: &ProjectIdentity) -> ConfigSelection;
}

pub struct ConfigAdapter;

impl IConfigAdapter for ConfigAdapter {
    fn read_project_identity(&self) -> ProjectIdentity {
        ProjectIdentity {
            separate_soft: get_prop("ro.separate.soft"),
            build_product: get_prop("ro.build.product"),
            prj_name: read_first_line("/proc/oplusVersion/prjName").unwrap_or_default(),
            prj_version: read_first_line("/proc/oplusVersion/prjVersion").unwrap_or_default(),
            region: get_prop("persist.sys.oplus.region"),
        }
    }

    fn select(&self, profile: &NfcPlatformProfile, id: &ProjectIdentity) -> ConfigSelection {
        let mut sel = ConfigSelection {
            config_path: String::new(),
            firmware_target: String::new(),
            ready: true,
            fallback_reason: String::new(),
        };
        if profile.generation != OsGeneration::Os16 || !profile.config_ref_present {
            sel.fallback_reason = "OS15: no PID config families shipped".to_string();
            return sel;
        }

        const REF: &str = "/odm/etc/nfc/nfc_conf_ref";
        const FW_REF: &str = "/odm/etc/nfc/nfc_fw_ref";
        const FAMILIES: &[&str] = &[
            "libnfc-nci.conf",
            "libnfc_default_config.conf",
            "libnfc-mtp-SN220.conf",
            "libnfc_car_config.conf",
            "libnfc_accesscard_config.conf",
            "libnfc_accesscard_index0_config.conf",
            "libnfc_accesscard_index1_config.conf",
            "libnfc_accesscard_index2_config.conf",
            "libnfc_accesscard_index3_config.conf",
            "libnfc_accesscard_index4_config.conf",
            "libnfc_SuperCard_config.conf",
            "libnfc_changsha_SuperCard_config.conf",
            "libnfc_haerbin_config.conf",
            "libnfc_hefei_config.conf",
            "libnfc_tap_config.conf",
        ];

        if let Ok(text) = std::fs::read_to_string(REF) {
            for line in text.lines() {
                let (target, projects) = match parse_ref_line(line) {
                    Some(v) => v,
                    None => continue,
                };
                if !projects.iter().any(|p| project_matches(p, id)) {
                    continue;
                }
                for fam in FAMILIES {
                    let candidate = format!("/odm/etc/nfc/{}_{}", fam, target);
                    if path_exists(&candidate) {
                        sel.config_path = candidate;
                        break;
                    }
                }
                if let Ok(fw) = std::fs::read_to_string(FW_REF) {
                    for fwline in fw.lines() {
                        let (fwtarget, fwprojects) = match parse_ref_line(fwline) {
                            Some(v) => v,
                            None => continue,
                        };
                        if fwprojects.iter().any(|p| project_matches(p, id)) {
                            sel.firmware_target = fwtarget;
                            break;
                        }
                    }
                }
                break;
            }
        }

        if sel.config_path.is_empty() {
            // OS16 string literal: /data/vendor/nfc/libnfc-mtp-SN100.conf_backup
            const BACKUP: &str = "/data/vendor/nfc/libnfc-mtp-SN100.conf_backup";
            if path_exists(BACKUP) {
                sel.config_path = BACKUP.to_string();
            }
            sel.fallback_reason = "PID unresolved; SN100 backup used or unavailable".to_string();
        }
        sel
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ProjectToken {
    pub name: String,
    pub qualifiers: Vec<(String, Vec<String>)>,
}

/// Parse `[target]:[project[(K=V1/V2;K2=V3)]] [project2] ...`.
/// Comment and blank lines return None.
pub fn parse_ref_line(line: &str) -> Option<(String, Vec<ProjectToken>)> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let (target, rest) = line.split_once(':')?;
    let target = target.trim();
    if target.is_empty() {
        return None;
    }
    let mut projects = Vec::new();
    for raw in rest.split_whitespace() {
        let (name, qualifiers) = match raw.find('(') {
            Some(open) => {
                let name = &raw[..open];
                let close = raw.rfind(')').unwrap_or(raw.len());
                let inside = &raw[open + 1..close];
                let mut q = Vec::new();
                for part in inside.split(';') {
                    if let Some((k, v)) = part.split_once('=') {
                        q.push((
                            k.trim().to_string(),
                            v.split('/').map(|s| s.trim().to_string()).collect(),
                        ));
                    }
                }
                (name, q)
            }
            None => (raw, Vec::new()),
        };
        if !name.is_empty() {
            projects.push(ProjectToken {
                name: name.to_string(),
                qualifiers,
            });
        }
    }
    Some((target.to_string(), projects))
}

/// Four identity sources are compared in the documented order; REGION is the
/// only qualifier consumed (FEATURE/OPERATOR are not available via props).
pub fn project_matches(p: &ProjectToken, id: &ProjectIdentity) -> bool {
    let identity = [
        id.separate_soft.as_str(),
        id.build_product.as_str(),
        id.prj_name.as_str(),
        id.prj_version.as_str(),
    ];
    if !identity.iter().any(|v| !v.is_empty() && *v == p.name) {
        return false;
    }
    for (key, values) in &p.qualifiers {
        if key == "REGION" && !id.region.is_empty() && !values.iter().any(|v| v == &id.region) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(product: &str, region: &str) -> ProjectIdentity {
        ProjectIdentity {
            separate_soft: String::new(),
            build_product: product.to_string(),
            prj_name: String::new(),
            prj_version: String::new(),
            region: region.to_string(),
        }
    }

    #[test]
    fn parses_shipped_conf_ref_lines() {
        let (target, projects) = parse_ref_line("24081:24081").unwrap();
        assert_eq!(target, "24081");
        assert_eq!(projects[0].name, "24081");
        let (target, projects) = parse_ref_line("sn220tu_fw_01_01_3F:24085 24207 24208").unwrap();
        assert_eq!(target, "sn220tu_fw_01_01_3F");
        assert_eq!(projects.len(), 3);
    }

    #[test]
    fn parses_region_qualifier() {
        let (_, projects) =
            parse_ref_line("19362_JP:19362(REGION=JP/TW;OPERATOR=VODAFONE)").unwrap();
        assert_eq!(projects[0].name, "19362");
        assert_eq!(projects[0].qualifiers[0].0, "REGION");
        assert_eq!(projects[0].qualifiers[0].1, vec!["JP", "TW"]);
        assert!(project_matches(&projects[0], &id("19362", "JP")));
        assert!(!project_matches(&projects[0], &id("19362", "CN")));
    }

    #[test]
    fn ignores_comments_and_malformed_lines() {
        assert!(parse_ref_line("# 24081:24081").is_none());
        assert!(parse_ref_line("   ").is_none());
        assert!(parse_ref_line("no-colon").is_none());
    }
}
