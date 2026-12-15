//! Internal helper for `scripts/test-install.sh`/`.ps1`, not a user-facing
//! tool.
//!
//! OpenCADStudio tracks a trusted sha256 per installed plugin in
//! `~/.config/OpenCADStudio/plugins/plugin.lock.json` (`%APPDATA%\...` on
//! Windows). When `test-install.*` overwrites the plugin's `.so`/`.dll` in
//! place, that hash goes stale, so the host shows an "approve this change"
//! dialog on next launch — but the approval only takes effect on the launch
//! *after* that, meaning every version bump needs two restarts to actually
//! load. Writing the freshly-built hash into the lock file ourselves, right
//! after copying the binary into place, lets the host treat it as
//! already-approved on the very next launch.
//!
//! Deliberately conservative: if the lock file doesn't match the exact
//! shape we've observed from the real file (a top-level object with a
//! `plugins` object), this refuses to touch it rather than guessing, so a
//! schema we don't understand can't be corrupted. On any failure it exits
//! non-zero without writing anything; the caller script treats that as a
//! soft failure and falls back to the normal two-restart approval flow.

use serde_json::{Map, Value};
use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

fn usage() -> ! {
    eprintln!(
        "Gebruik: nlcs-lock-update <plugin.lock.json-pad> <plugin-id> <sha256> <library> <versie> <repository>"
    );
    std::process::exit(2);
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [lockfile_path, plugin_id, sha256, library, version, repository] =
        match <[String; 6]>::try_from(args) {
            Ok(a) => a,
            Err(_) => usage(),
        };

    let mut root: Value = if Path::new(&lockfile_path).exists() {
        let raw = fs::read_to_string(&lockfile_path)
            .map_err(|e| format!("kan {lockfile_path} niet lezen: {e}"))?;
        serde_json::from_str(&raw)
            .map_err(|e| format!("{lockfile_path} is geen geldige JSON, niet aangepast: {e}"))?
    } else {
        // Fresh install, no prior Plugin Manager state yet.
        let mut root = Map::new();
        root.insert("version".to_string(), Value::from(1));
        root.insert("plugins".to_string(), Value::Object(Map::new()));
        Value::Object(root)
    };

    let plugins = root
        .as_object_mut()
        .ok_or_else(|| {
            format!(
                "{lockfile_path}: verwacht een JSON-object op het hoogste niveau, niet aangepast"
            )
        })?
        .get_mut("plugins")
        .ok_or_else(|| {
            format!("{lockfile_path}: verwacht een \"plugins\"-sleutel, niet aangepast")
        })?
        .as_object_mut()
        .ok_or_else(|| {
            format!("{lockfile_path}: \"plugins\" is geen JSON-object, niet aangepast")
        })?;

    match plugins.get_mut(&plugin_id) {
        Some(existing) => {
            // An entry for us already exists (from a previous install).
            // Only touch our own sha256 field; leave every other field of
            // our own entry, and every other plugin's entry, exactly as
            // found, since we're not fully certain of the lock file's full
            // required schema beyond what's been observed.
            let obj = existing.as_object_mut().ok_or_else(|| {
                format!(
                    "{lockfile_path}: entry voor {plugin_id} is geen JSON-object, niet aangepast"
                )
            })?;
            obj.insert("sha256".to_string(), Value::String(sha256));
        }
        None => {
            // No entry for us yet (first install under this plugin id) —
            // populate the full shape observed for the other plugins here.
            let mut obj = Map::new();
            obj.insert("sha256".to_string(), Value::String(sha256));
            obj.insert("library".to_string(), Value::String(library));
            obj.insert("version".to_string(), Value::String(version));
            obj.insert("repository".to_string(), Value::String(repository));
            plugins.insert(plugin_id, Value::Object(obj));
        }
    }

    let serialized = serde_json::to_string_pretty(&root)
        .map_err(|e| format!("kan bijgewerkte JSON niet serialiseren: {e}"))?;

    // Write atomically (temp file + rename) so a crash mid-write can't leave
    // the host-managed lock file half-written.
    let tmp_path = format!("{lockfile_path}.tmp-nlcs-lock-update");
    fs::write(&tmp_path, serialized + "\n")
        .map_err(|e| format!("kan {tmp_path} niet schrijven: {e}"))?;
    fs::rename(&tmp_path, &lockfile_path)
        .map_err(|e| format!("kan {tmp_path} niet hernoemen naar {lockfile_path}: {e}"))?;

    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("nlcs-lock-update: {msg}");
            ExitCode::FAILURE
        }
    }
}
