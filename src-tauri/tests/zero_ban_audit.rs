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
    "PostMessage",
    "SendMessage",
    "SetWindowsHookEx",
    "WH_KEYBOARD_LL",
    "WH_MOUSE_LL",
    "OpenProcess",
    "ReadProcessMemory",
    "WriteProcessMemory",
    "CreateToolhelp32Snapshot",
    "VirtualAllocEx",
    "CreateRemoteThread",
    "BitBlt",
    "PrintWindow",
    "DXGI_OUTDUPL",
    ".set_text(",
    "Content.ggpk",
    ".bundle.bin",
    "cookie_store",
    "POESESSID",
];

const FORBIDDEN_NPM_PACKAGES: &[&str] = &[
    "robotjs",
    "iohook",
    "uiohook-napi",
    "screenshot-desktop",
];

fn collect_files_by_ext(dir: &Path, exts: &[&str], out: &mut Vec<PathBuf>) {
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_files_by_ext(&path, exts, out);
            } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if exts.contains(&ext) {
                    out.push(path);
                }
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

    // Ensure direct OS process/memory/hook Win32 crates are never added directly to Cargo.toml
    for direct_win_crate in ["winapi", "windows"] {
        let needle_eq = format!("{direct_win_crate} =");
        let needle_tbl = format!("dependencies.{direct_win_crate}");
        assert!(
            !cargo_toml.contains(&needle_eq) && !cargo_toml.contains(&needle_tbl),
            "ZERO-BAN VIOLATION: direct dependency `{direct_win_crate}` found in Cargo.toml"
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
    collect_files_by_ext(&src_dir, &["rs"], &mut files);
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

#[test]
fn audit_frontend_has_no_clipboard_writes_or_forbidden_packages() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .expect("src-tauri should have a repository root parent");

    let fe_src = repo_root.join("src");
    let mut fe_files = Vec::new();
    collect_files_by_ext(&fe_src, &["ts", "tsx"], &mut fe_files);
    assert!(!fe_files.is_empty(), "Expected frontend files under src/");

    for file in fe_files {
        let content = fs::read_to_string(&file).expect("frontend file should be readable");
        assert!(
            !content.contains("navigator.clipboard.write"),
            "ZERO-BAN VIOLATION: `navigator.clipboard.write` found in {}",
            file.display()
        );
        assert!(
            !content.contains("document.execCommand"),
            "ZERO-BAN VIOLATION: `document.execCommand` found in {}",
            file.display()
        );
    }

    let pkg_json = fs::read_to_string(repo_root.join("package.json"))
        .expect("package.json should be readable");
    for pkg in FORBIDDEN_NPM_PACKAGES {
        let needle = format!("\"{pkg}\"");
        assert!(
            !pkg_json.contains(&needle),
            "ZERO-BAN VIOLATION: forbidden npm package `{pkg}` found in package.json"
        );
    }
}
