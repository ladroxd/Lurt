//! Updates from GitHub releases: looked for once at each start; installed only when
//! you say so. The running program is renamed aside and the new one takes its place.

use std::{
    path::PathBuf,
    sync::{
        Once, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

use tao::event_loop::EventLoopProxy;
use windows::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};

use crate::Ev;

const LATEST: &str = "https://api.github.com/repos/ladroxd/Lurt/releases/latest";
const DOWNLOADS: &str = "https://github.com/ladroxd/Lurt/releases/download";

/// The release file that replaces this program: each build updates to its own kind.
const ASSET: &str = if crate::defaults::PORTABLE { "Lurt-Portable.exe" } else { "Lurt.exe" };

/// The newer version `check` found.
static FOUND: OnceLock<String> = OnceLock::new();
/// Where this program was started from, read before an update renames it.
static EXE: OnceLock<PathBuf> = OnceLock::new();
static BUSY: AtomicBool = AtomicBool::new(false);
/// Start Lurt again once it has quit.
pub static RESTART: AtomicBool = AtomicBool::new(false);

fn numbers(v: &str) -> Option<[u32; 3]> {
    let mut parts = v.split('.').map(|p| p.parse().ok());
    let n = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(n)
}

fn newer(found: &str, current: &str) -> bool {
    matches!((numbers(found), numbers(current)), (Some(f), Some(c)) if f > c)
}

fn get(url: &str) -> Result<Vec<u8>, String> {
    ureq::get(url)
        .header("User-Agent", "Lurt")
        .call()
        .map_err(|e| e.to_string())?
        .body_mut()
        .with_config()
        .limit(100 * 1024 * 1024)
        .read_to_vec()
        .map_err(|e| e.to_string())
}

/// Look for a newer release, once per run. Only a newer one is reported (`Ev::Update`);
/// being up to date, offline or anything else says nothing.
pub fn check(proxy: EventLoopProxy<Ev>) {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let Ok(exe) = std::env::current_exe() else { return };
        // What the last update left behind.
        let _ = std::fs::remove_file(exe.with_extension("old"));
        // The Microsoft Store updates its own copy.
        let store = exe.components().any(|c| c.as_os_str() == "WindowsApps");
        if store || EXE.set(exe).is_err() {
            return;
        }
        std::thread::spawn(move || {
            let Ok(body) = get(LATEST) else { return };
            let Ok(v) = serde_json::from_slice::<serde_json::Value>(&body) else { return };
            let Some(version) = v["tag_name"].as_str().map(|t| t.trim_start_matches('v')) else { return };
            if newer(version, env!("CARGO_PKG_VERSION")) && FOUND.set(version.to_string()).is_ok() {
                let _ = proxy.send_event(Ev::Update(version.to_string()));
            }
        });
    });
}

/// Download the release found by `check` and put it in place; answers `Ev::Updated`.
pub fn install(proxy: EventLoopProxy<Ev>) {
    let (Some(version), Some(exe)) = (FOUND.get(), EXE.get()) else { return };
    if BUSY.swap(true, Ordering::Relaxed) {
        return;
    }
    std::thread::spawn(move || {
        let result = replace(version, exe);
        // After a success BUSY stays set: the new program is already in place.
        BUSY.store(result.is_ok(), Ordering::Relaxed);
        let _ = proxy.send_event(Ev::Updated(result));
    });
}

fn sha256(data: &[u8]) -> Option<String> {
    let mut out = [0u8; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut out) }.ok().ok()?;
    Some(out.iter().map(|b| format!("{b:02x}")).collect())
}

fn replace(version: &str, exe: &PathBuf) -> Result<(), String> {
    let url = format!("{DOWNLOADS}/v{version}/{ASSET}");
    let sum = get(&format!("{url}.sha256"))?;
    let program = get(&url)?;
    let want = String::from_utf8_lossy(&sum).split_whitespace().next().unwrap_or("").to_lowercase();
    if sha256(&program).is_none_or(|got| got != want) {
        return Err("the download didn't match its checksum".into());
    }
    let (new, old) = (exe.with_extension("new"), exe.with_extension("old"));
    std::fs::write(&new, &program).map_err(|e| e.to_string())?;
    // A running program can be renamed, but not overwritten.
    let _ = std::fs::remove_file(&old);
    std::fs::rename(exe, &old).map_err(|e| e.to_string())?;
    if let Err(e) = std::fs::rename(&new, exe) {
        let _ = std::fs::rename(&old, exe);
        return Err(e.to_string());
    }
    Ok(())
}

/// Called as Lurt exits.
pub fn restart_if_updated() {
    if RESTART.load(Ordering::Relaxed)
        && let Some(exe) = EXE.get()
    {
        let _ = std::process::Command::new(exe).spawn();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn compares_versions() {
        assert!(super::newer("0.8.15", "0.8.14"));
        assert!(super::newer("0.10.0", "0.9.9"));
        assert!(!super::newer("0.8.14", "0.8.14"));
        assert!(!super::newer("0.8.13", "0.8.14"));
        assert!(!super::newer("nightly", "0.8.14"));
    }

    /// Downloads a real release over a stand-in file: `cargo test -- --ignored installs`.
    #[test]
    #[ignore = "needs the network"]
    fn installs_a_release() {
        let exe = std::env::temp_dir().join("lurt-update-test.exe");
        std::fs::write(&exe, b"old program").unwrap();
        super::replace("0.8.13", &exe).unwrap();
        assert!(std::fs::read(&exe).unwrap().starts_with(b"MZ"));
        assert_eq!(std::fs::read(exe.with_extension("old")).unwrap(), b"old program");
        let _ = std::fs::remove_file(exe.with_extension("old"));
        let _ = std::fs::remove_file(exe);
    }

    #[test]
    fn hashes() {
        assert_eq!(super::sha256(b"abc").unwrap(), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
}
