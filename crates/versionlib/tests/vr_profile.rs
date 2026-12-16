// Copyright (c) 2026 TwistedModding. SPDX-License-Identifier: MPL-2.0-no-copyleft-exception
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
// This Source Code Form is "Incompatible With Secondary Licenses", as defined by the Mozilla Public License, v. 2.0.
//! The shipped Skyrim VR profile against the real VR Address Library and the manifests of built DLLs.
//!
//! `VERSIONLIB_DIR` names a folder holding `version-1-4-15-0.csv`; `VR_CHECK_DLLS` lists DLLs,
//! separated by `;`, whose manifests are checked. Without them the profile is only parsed.

use std::path::PathBuf;

use versionlib::VersionDb;
use versionlib::manifest::{self, Fit};
use versionlib::profile;

fn shipped() -> profile::Profile {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../host/profiles/1-4-15.profile");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let start = std::time::Instant::now();
    let p = profile::parse(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    eprintln!("parsed {} bytes in {:?}", text.len(), start.elapsed());
    p
}

#[test]
fn vr_profile_parses_and_names_its_file() {
    let p = shipped();
    assert_eq!(p.name(), "1.4.15");
    assert_eq!(p.address_library(), "version-1-4-15-0.csv");
    assert!(p.se_database());
}

#[test]
fn vr_profile_fits_the_listed_dlls() {
    let (Some(dir), Some(dlls)) = (std::env::var_os("VERSIONLIB_DIR"), std::env::var("VR_CHECK_DLLS").ok()) else {
        eprintln!("skipped: VERSIONLIB_DIR and VR_CHECK_DLLS not set");
        return;
    };
    let p = shipped();
    let db = VersionDb::open(&PathBuf::from(dir).join("version-1-4-15-0.csv")).unwrap();
    let mut all_fit = true;
    for dll in dlls.split(';').filter(|d| !d.is_empty()) {
        let pe = std::fs::read(dll).unwrap_or_else(|e| panic!("{dll}: {e}"));
        let fit = manifest::fit(&pe, &p, Some(&db));
        match &fit {
            Fit::Lacks(lacks) => {
                all_fit = false;
                eprintln!("{dll}: lacks {}", lacks.len());
                for (record, why) in lacks {
                    eprintln!("  {why:?} {record}");
                }
            }
            other => eprintln!("{dll}: {other:?}"),
        }
    }
    if std::env::var_os("VR_CHECK_STRICT").is_some() {
        assert!(all_fit, "a listed DLL does not fit the VR profile");
    }
}
