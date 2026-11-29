//! One Lurt per profile. A second launch (a link clicked in another app, say) hands
//! its address to the running window and exits: two copies on one profile would fight
//! over the engine's data and overwrite each other's open tabs.

use std::{
    cell::RefCell,
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

use tao::event_loop::EventLoopProxy;
use windows::{
    Win32::{
        Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, WPARAM},
        System::{DataExchange::COPYDATASTRUCT, Threading::CreateMutexW},
        UI::WindowsAndMessaging::{
            AllowSetForegroundWindow, CreateWindowExW, DefWindowProcW, FindWindowExW, GetWindowThreadProcessId,
            HWND_MESSAGE, RegisterClassExW, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WINDOW_EX_STYLE, WINDOW_STYLE,
            WM_COPYDATA, WNDCLASSEXW,
        },
    },
    core::{HSTRING, PCWSTR},
};

use crate::Ev;

/// Marks a message as an address from another Lurt.
const OPEN: usize = 0x4C75_7274;

thread_local! {
    static PROXY: RefCell<Option<EventLoopProxy<Ev>>> = const { RefCell::new(None) };
}

static CLOSING: AtomicBool = AtomicBool::new(false);

/// Stop taking addresses: this Lurt is quitting, so a new launch waits for it to
/// end and then starts normally.
pub fn closing() {
    CLOSING.store(true, Ordering::Relaxed);
}

/// A name shared by every launch that uses the same profile folder.
fn name(profile: &Path) -> String {
    let mut h = DefaultHasher::new();
    profile.to_string_lossy().to_lowercase().hash(&mut h);
    format!("Lurt-{:016x}", h.finish())
}

/// Become the Lurt for this profile, or give `input` (an address, search words or
/// nothing) to the one already running. False: it was handed over, so exit.
pub fn claim(profile: &Path, input: &str, proxy: &EventLoopProxy<Ev>) -> bool {
    let name = HSTRING::from(name(profile));
    let deadline = Instant::now() + Duration::from_secs(8);
    loop {
        // The handle is kept open for as long as this process runs.
        let Ok(mutex) = (unsafe { CreateMutexW(None, false, &name) }) else { return true };
        if unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
            listen(&name, proxy);
            return true;
        }
        unsafe {
            let _ = CloseHandle(mutex);
        }
        if send(&name, input) {
            return false;
        }
        // The other one is still starting, or on its way out.
        if Instant::now() > deadline {
            return true;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// An invisible window that other launches send their address to. Its messages
/// arrive through the event loop of the thread that made it.
fn listen(name: &HSTRING, proxy: &EventLoopProxy<Ev>) {
    PROXY.with(|p| *p.borrow_mut() = Some(proxy.clone()));
    let class = PCWSTR(name.as_ptr());
    unsafe {
        let info = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            lpszClassName: class,
            ..Default::default()
        };
        RegisterClassExW(&info);
        let _ = CreateWindowExW(
            WINDOW_EX_STYLE(0), class, class, WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, None, None,
        );
    }
}

/// Hand `input` to the running Lurt. False if it didn't take it.
fn send(name: &HSTRING, input: &str) -> bool {
    unsafe {
        let Ok(hwnd) = FindWindowExW(Some(HWND_MESSAGE), None, PCWSTR(name.as_ptr()), PCWSTR::null()) else {
            return false;
        };
        // This launch came from the user, so it may pass the foreground on.
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let _ = AllowSetForegroundWindow(pid);
        let data = COPYDATASTRUCT { dwData: OPEN, cbData: input.len() as u32, lpData: input.as_ptr() as *mut _ };
        let mut reply = 0usize;
        let sent = SendMessageTimeoutW(
            hwnd,
            WM_COPYDATA,
            WPARAM(0),
            LPARAM(&data as *const _ as isize),
            SMTO_ABORTIFHUNG,
            3000,
            Some(&mut reply),
        );
        sent.0 != 0 && reply == 1
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_COPYDATA {
        // SAFETY: for WM_COPYDATA, Windows passes a valid COPYDATASTRUCT whose buffer
        // lives until this returns.
        let data = unsafe { &*(lp.0 as *const COPYDATASTRUCT) };
        if data.dwData != OPEN || CLOSING.load(Ordering::Relaxed) || data.cbData > 64 * 1024 {
            return LRESULT(0);
        }
        let bytes = if data.cbData == 0 {
            &[][..]
        } else {
            unsafe { std::slice::from_raw_parts(data.lpData as *const u8, data.cbData as usize) }
        };
        let input = String::from_utf8_lossy(bytes).into_owned();
        let taken = PROXY.with(|p| p.borrow().as_ref().is_some_and(|p| p.send_event(Ev::External(input)).is_ok()));
        return LRESULT(isize::from(taken));
    }
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}
