//! Telling Windows that Lurt is a web browser, so it can be picked under
//! Settings > Apps > Default apps. Everything is written for the current user only.
//! Windows doesn't let an app make itself the default: the user picks it there.

use windows::{
    Win32::{
        System::Registry::{
            HKEY_CURRENT_USER, REG_NONE, REG_SZ, RRF_RT_REG_SZ, RegDeleteKeyValueW, RegDeleteTreeW, RegGetValueW,
            RegSetKeyValueW,
        },
        UI::{
            Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify, ShellExecuteW},
            WindowsAndMessaging::SW_SHOWNORMAL,
        },
    },
    core::{HSTRING, PCWSTR, w},
};

const CLIENT: &str = r"Software\Clients\StartMenuInternet\Lurt";
const REGISTERED: &str = r"Software\RegisteredApplications";
/// What opens links, web files and PDFs.
const URL_ID: &str = "LurtURL";
const FILE_ID: &str = "LurtHTML";
const PDF_ID: &str = "LurtPDF";
const IDS: [(&str, &str); 3] = [(URL_ID, "Lurt URL"), (FILE_ID, "Lurt Document"), (PDF_ID, "Lurt PDF Document")];
const PROTOCOLS: [&str; 2] = ["http", "https"];
/// File types, and which of the above opens each.
const FILES: [(&str, &str); 8] = [
    (".htm", FILE_ID),
    (".html", FILE_ID),
    (".shtml", FILE_ID),
    (".xhtml", FILE_ID),
    (".svg", FILE_ID),
    (".url", FILE_ID),
    (".webloc", FILE_ID),
    (".pdf", PDF_ID),
];
/// Raise when what `register` writes changes, so earlier registrations are rewritten.
const LAYOUT: &str = "2";

/// The portable build (`--features portable`) writes nothing to the registry, so it
/// is never listed as a browser.
pub const PORTABLE: bool = cfg!(feature = "portable");

/// The Microsoft Store package declares all this in its manifest instead
/// (and what it writes to the registry stays inside the package).
pub fn packaged() -> bool {
    std::env::current_exe().is_ok_and(|p| p.to_string_lossy().contains(r"\WindowsApps\"))
}

fn read(key: &str, name: &str) -> Option<String> {
    let mut buf = [0u16; 1024];
    let mut size = size_of_val(&buf) as u32;
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            &HSTRING::from(name),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        )
    }
    .ok()
    .ok()?;
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Some(String::from_utf16_lossy(&buf[..len]))
}

/// Set a text value, creating the key if needed. The name "" is the key's default value.
fn write(key: &str, name: &str, value: &str) -> windows::core::Result<()> {
    let data: Vec<u16> = value.encode_utf16().chain([0]).collect();
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &HSTRING::from(key),
            &HSTRING::from(name),
            REG_SZ.0,
            Some(data.as_ptr().cast()),
            (data.len() * 2) as u32,
        )
    }
    .ok()
}

/// Whether Lurt is listed in Windows as a browser.
pub fn registered() -> bool {
    read(REGISTERED, "Lurt").is_some()
}

/// Whether Windows opens both kinds of web link with Lurt.
pub fn is_default() -> bool {
    PROTOCOLS.iter().all(|p| {
        let key = format!(r"Software\Microsoft\Windows\Shell\Associations\UrlAssociations\{p}\UserChoice");
        read(&key, "ProgId").as_deref() == Some(URL_ID)
    })
}

/// Whether Windows opens PDF files with Lurt.
pub fn is_pdf_default() -> bool {
    let key = r"Software\Microsoft\Windows\CurrentVersion\Explorer\FileExts\.pdf\UserChoice";
    // The first version registered PDFs as LurtHTML; a choice made then still counts.
    read(key, "ProgId").is_some_and(|id| id == PDF_ID || id == FILE_ID)
}

/// List this copy of Lurt as a browser.
pub fn register() -> Result<(), String> {
    if PORTABLE {
        return Err("the portable version doesn't change Windows' settings".into());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    write_keys(&exe.to_string_lossy()).map_err(|e| e.message())?;
    notify();
    Ok(())
}

fn write_keys(exe: &str) -> windows::core::Result<()> {
    let icon = format!("{exe},0");
    let open = format!("\"{exe}\" \"%1\"");
    for (id, name) in IDS {
        let key = format!(r"Software\Classes\{id}");
        write(&key, "", name)?;
        write(&format!(r"{key}\DefaultIcon"), "", &icon)?;
        write(&format!(r"{key}\shell\open\command"), "", &open)?;
        let app = format!(r"{key}\Application");
        write(&app, "ApplicationName", "Lurt")?;
        write(&app, "ApplicationIcon", &icon)?;
        write(&app, "ApplicationCompany", "ladroxd")?;
    }
    write(&format!(r"Software\Classes\{URL_ID}"), "URL Protocol", "")?;

    write(CLIENT, "", "Lurt")?;
    write(&format!(r"{CLIENT}\DefaultIcon"), "", &icon)?;
    write(&format!(r"{CLIENT}\shell\open\command"), "", &format!("\"{exe}\""))?;
    let caps = format!(r"{CLIENT}\Capabilities");
    write(&caps, "ApplicationName", "Lurt")?;
    write(&caps, "ApplicationIcon", &icon)?;
    write(&caps, "ApplicationDescription", env!("CARGO_PKG_DESCRIPTION"))?;
    write(&format!(r"{caps}\StartMenu"), "StartMenuInternet", "Lurt")?;
    for p in PROTOCOLS {
        write(&format!(r"{caps}\URLAssociations"), p, URL_ID)?;
    }
    for (ext, id) in FILES {
        write(&format!(r"{caps}\FileAssociations"), ext, id)?;
        // Lists Lurt under "Open with" for these files.
        unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                &HSTRING::from(format!(r"Software\Classes\{ext}\OpenWithProgids")),
                &HSTRING::from(id),
                REG_NONE.0,
                None,
                0,
            )
        }
        .ok()?;
    }
    write(CLIENT, "Layout", LAYOUT)?;
    // Last, so Windows never sees a half-written entry.
    write(REGISTERED, "Lurt", &caps)
}

/// Remove everything `register` wrote.
pub fn unregister() {
    // An installed copy's registration is not the portable one's to remove.
    if PORTABLE {
        return;
    }
    unsafe {
        let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(REGISTERED), w!("Lurt"));
        for (ext, id) in FILES {
            let key = HSTRING::from(format!(r"Software\Classes\{ext}\OpenWithProgids"));
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, &key, &HSTRING::from(id));
        }
        let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(CLIENT));
        for (id, _) in IDS {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(format!(r"Software\Classes\{id}")));
        }
    }
    notify();
}

/// Keep an existing registration working. Lurt is a single file that can be moved: if
/// the registered copy is gone, point Windows at this one. While that file exists it
/// stays, so another copy (a test build, say) doesn't take over your links. A newer
/// registered copy also adds the file types an older version didn't list.
pub fn repair() {
    if PORTABLE || packaged() || !registered() {
        return;
    }
    let Some(command) = read(&format!(r"{CLIENT}\shell\open\command"), "") else { return };
    let path = std::path::Path::new(command.trim_matches('"'));
    let outdated = read(CLIENT, "Layout").as_deref() != Some(LAYOUT)
        && std::env::current_exe().is_ok_and(|me| me.as_os_str().eq_ignore_ascii_case(path));
    if outdated || !path.exists() {
        let _ = register();
    }
}

/// What `LurtSetup.exe` wrote for Windows' list of installed apps (see installer.iss).
const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{7E1B6C0A-4B0E-4E0B-9C57-2D9A1F6B8C31}_is1";

/// The updater only swaps Lurt.exe, so bring the version Windows shows under Installed apps
/// up to date. Only for the installed copy: another one (a test build, say) leaves it alone.
pub fn sync_installed_version() {
    let version = env!("CARGO_PKG_VERSION");
    let Some(dir) = read(UNINSTALL, "InstallLocation") else { return };
    let installed = std::env::current_exe().is_ok_and(|me| {
        me.parent().is_some_and(|p| p.as_os_str().eq_ignore_ascii_case(dir.trim_end_matches('\\')))
    });
    if installed && read(UNINSTALL, "DisplayVersion").as_deref() != Some(version) {
        let _ = write(UNINSTALL, "DisplayVersion", version);
        let _ = write(UNINSTALL, "DisplayName", &format!("Lurt version {version}"));
    }
}

/// Windows' page for choosing default apps.
pub fn open_settings() {
    unsafe {
        ShellExecuteW(None, w!("open"), w!("ms-settings:defaultapps"), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL);
    }
}

fn notify() {
    unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) }
}
