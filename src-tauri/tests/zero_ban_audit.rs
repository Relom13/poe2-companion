//! Automated Zero-Ban Compliance Audit
//!
//! Fails immediately if any forbidden crate, Win32 input/memory/hook/capture symbol,
//! or POESESSID session cookie reference enters Cargo manifests or Rust source files.

use std::fs;
use std::path::{Path, PathBuf};

const FORBIDDEN_CRATES: &[&str] = &[
    "enigo",
    "rdev",
    "autopilot",
    "device_query",
    "screenshots",
    "xcap",
    "scrap",
    "sysinfo",
    "pcap",
    "libpcap",
];

const FORBIDDEN_SYMBOLS: &[&str] = &[
    "SendInput",
    "keybd_event",
    "mouse_event",
    "SetWindowsHookEx",
    "WH_KEYBOARD_LL",
    "WH_MOUSE_LL",
    "OpenProcess",
    "ReadProcessMemory",
    "WriteProcessMemory",
    "CreateToolhelp32Snapshot",
    "VirtualAllocEx",
    "WriteProcessMemory",
    "CreateRemoteThread",
    "BitBlt",
    "PrintWindow",
    "DXGI_OUTDUPL",
    "cookie_store",
    "POESESSID",
];

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_rs_files(&path, out);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                out.push(path);
            }
        }
    }
}

#[test]
fn audit_cargo_manifest_has_no_forbidden_crates() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let cargo_toml = fs::read_to_string(manifest_dir.join("Cargo.toml"))
        .expect("Cargo.toml should be readable");

    for crate_name in FORBIDDEN_CRATES {
        let needle_eq = format!("{crate_name} =");
        let needle_tbl = format!("dependencies.{crate_name}");
        assert!(
            !cargo_toml.contains(&needle_eq) && !cargo_toml.contains(&needle_tbl),
            "ZERO-BAN VIOLATION: forbidden crate `{crate_name}` found in Cargo.toml"
        );
    }

    // Ensure reqwest never enables cookie store support
    assert!(
        !cargo_toml.contains("\"cookies\""),
        "ZERO-BAN VIOLATION: reqwest `cookies` feature is forbidden (no POESESSID allowed)"
    );
}

#[test]
fn audit_source_files_have_no_forbidden_symbols() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let src_dir = manifest_dir.join("src");
    let mut files = Vec::new();
    collect_rs_files(&src_dir, &mut files);
    assert!(!files.is_empty(), "Expected Rust source files under src/");

    for file in files {
        let content = fs::read_to_string(&file).expect("source file should be readable");
        for symbol in FORBIDDEN_SYMBOLS {
            assert!(
                !content.contains(symbol),
                "ZERO-BAN VIOLATION: forbidden symbol `{symbol}` found in {}",
                file.display()
            );
        }
    }
}

#[test]
fn audit_cargo_lock_when_present_has_no_forbidden_crates() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let lock_path = manifest_dir.join("Cargo.lock");
    if !lock_path.exists() {
        return;
    }
    let lock = fs::read_to_string(lock_path).expect("Cargo.lock should be readable");
    for crate_name in FORBIDDEN_CRATES {
        let needle = format!("name = \"{crate_name}\"");
        assert!(
            !lock.contains(&needle),
            "ZERO-BAN VIOLATION: forbidden crate `{crate_name}` found in Cargo.lock"
        );
    }
}
