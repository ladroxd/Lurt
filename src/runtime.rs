//! Lurt draws its pages with the WebView2 runtime. It is part of Windows 11 and most
//! Windows 10 PCs, but not all, and can't be built into the exe: say so and point to
//! Microsoft's download instead of closing without a word.

use webview2_com::{Microsoft::Web::WebView2::Win32::GetAvailableCoreWebView2BrowserVersionString, take_pwstr};
use windows::{
    Win32::UI::{
        Shell::ShellExecuteW,
        WindowsAndMessaging::{IDOK, MB_ICONERROR, MB_OKCANCEL, MessageBoxW, SW_SHOWNORMAL},
    },
    core::{PCWSTR, PWSTR, w},
};

const DOWNLOAD: PCWSTR = w!("https://developer.microsoft.com/microsoft-edge/webview2/");

fn installed() -> bool {
    let mut version = PWSTR::null();
    let found = unsafe { GetAvailableCoreWebView2BrowserVersionString(PCWSTR::null(), &mut version) };
    found.is_ok() && !version.is_null() && !take_pwstr(version).is_empty()
}

/// Whether Lurt can start. If not, the user has been told why.
pub fn available() -> bool {
    if installed() {
        return true;
    }
    let text = w!(
        "Lurt needs the Microsoft Edge WebView2 Runtime, which isn't installed on this PC.\n\n\
         Download it from Microsoft (Evergreen Bootstrapper), install it, then start Lurt again:\n\
         https://developer.microsoft.com/microsoft-edge/webview2/\n\n\
         Press OK to open that page."
    );
    unsafe {
        if MessageBoxW(None, text, w!("Lurt"), MB_OKCANCEL | MB_ICONERROR) == IDOK {
            ShellExecuteW(None, w!("open"), DOWNLOAD, PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL);
        }
    }
    false
}
