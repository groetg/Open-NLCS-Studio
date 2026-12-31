//! Captures the pinned `data/nlcs` submodule commit at build time, so
//! `NLCS_DIAG` can report exactly which NLCS data version the running
//! plugin was built against (section 5.3.5 of the opdracht: replace
//! "send me a screenshot" with "send me this command's output").

use std::process::Command;

fn main() {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let nlcs_dir = format!("{manifest_dir}/../../data/nlcs");

    let commit = Command::new("git")
        .args(["-C", &nlcs_dir, "rev-parse", "--short=12", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "onbekend".to_string());

    println!("cargo:rustc-env=NLCS_DATA_COMMIT={commit}");
    println!("cargo:rerun-if-changed={manifest_dir}/../../.git/modules/data/nlcs/HEAD");

    // Embed a snapshot of the NLCS data (statuses/hoofdgroepen/objects) in
    // the compiled plugin, since the installed cdylib lives far away from
    // this repo's data/nlcs submodule and cannot parse CSVs at runtime.
    // One snapshot per NLCS version; `src/versie.rs` lists the same versions.
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let old_dir = format!("{manifest_dir}/../../data/nlcs-5.0.2");
    println!("cargo:rerun-if-changed={old_dir}");
    for (version, dir) in [("5.0.2", &old_dir), ("5.2", &nlcs_dir)] {
        let db = nlcs_core::NlcsDatabase::load(std::path::Path::new(dir)).unwrap_or_else(|e| {
            panic!("nlcs_ocs_plugin build.rs: could not load NLCS data from {dir}: {e}")
        });
        let snapshot = nlcs_core::snapshot::NlcsSnapshot::from_database(&db);
        std::fs::write(
            format!("{out_dir}/nlcs_snapshot_{version}.json"),
            snapshot.to_json(),
        )
        .expect("writing the embedded NLCS snapshot must succeed");
    }

    let legacy = std::path::Path::new(&nlcs_dir)
        .join("tabellen/publicatie")
        .is_dir();
    if legacy {
        println!("cargo:rerun-if-changed={nlcs_dir}/tabellen/publicatie");
    } else {
        println!("cargo:rerun-if-changed={nlcs_dir}/tabellen/objectentabellen");
        for file in [
            "statussen-5-2.csv",
            "disciplines-5-2.csv",
            "hoofdgroepen-5-2.csv",
            "sbibliotheken-5-2.csv",
            "symbolen-5-2.csv",
            "abibliotheken-5-2.csv",
            "arceringen-5-2.csv",
        ] {
            println!("cargo:rerun-if-changed={nlcs_dir}/tabellen/{file}");
        }
    }
}
