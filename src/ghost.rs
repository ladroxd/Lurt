//! The little window that follows the pointer while a tab is dragged out of its strip.
//! The browser UI can't draw outside its own window, so this one is native.

use std::cell::{Cell, RefCell};

use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Gdi::{
            BeginPaint, CLEARTYPE_QUALITY, CreateFontW, CreateRoundRectRgn, CreateSolidBrush, DEFAULT_CHARSET,
            DT_CENTER, DT_END_ELLIPSIS, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DeleteObject, DrawTextW, EndPaint,
            FillRect, HDC, InvalidateRect, PAINTSTRUCT, SelectObject, SetBkMode, SetTextColor, SetWindowRgn, TRANSPARENT,
        },
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, HWND_TOPMOST, LWA_ALPHA, RegisterClassExW, SW_HIDE, SWP_NOACTIVATE,
            SWP_SHOWWINDOW, SetLayeredWindowAttributes, SetWindowPos, ShowWindow, WM_PAINT, WNDCLASSEXW, WS_EX_LAYERED,
            WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
        },
    },
    core::w,
};

/// Size in CSS pixels.
const SIZE: (f64, f64) = (260.0, 150.0);

#[derive(Default, PartialEq, Clone)]
struct Look {
    scale: f64,
    dark: bool,
    title: String,
    /// What letting go will do.
    caption: &'static str,
}

thread_local! {
    static WINDOW: Cell<isize> = const { Cell::new(0) };
    static LOOK: RefCell<Look> = RefCell::default();
}

fn create() -> Option<HWND> {
    unsafe {
        let module = GetModuleHandleW(None).ok()?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: module.into(),
            lpszClassName: w!("LurtTabGhost"),
            ..Default::default()
        };
        RegisterClassExW(&class);
        let hwnd = CreateWindowExW(
            // Click-through, so the window under the pointer can still be found.
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            w!("LurtTabGhost"),
            w!(""),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(module.into()),
            None,
        )
        .ok()?;
        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 225, LWA_ALPHA);
        Some(hwnd)
    }
}

/// Show it, or move it, with its top left corner at (`x`, `y`) in physical pixels.
pub fn show(x: i32, y: i32, scale: f64, dark: bool, title: &str, caption: &'static str) {
    let hwnd = match WINDOW.get() {
        0 => {
            let Some(hwnd) = create() else { return };
            WINDOW.set(hwnd.0 as isize);
            hwnd
        }
        h => HWND(h as _),
    };
    let look = Look { scale, dark, title: title.to_string(), caption };
    let changed = LOOK.with(|l| {
        let changed = *l.borrow() != look;
        *l.borrow_mut() = look;
        changed
    });
    let (w, h) = ((SIZE.0 * scale) as i32, (SIZE.1 * scale) as i32);
    unsafe {
        if changed {
            let round = (24.0 * scale) as i32;
            // The system owns the region after this call.
            SetWindowRgn(hwnd, Some(CreateRoundRectRgn(0, 0, w + 1, h + 1, round, round)), false);
        }
        let _ = SetWindowPos(hwnd, Some(HWND_TOPMOST), x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        if changed {
            let _ = InvalidateRect(Some(hwnd), None, true);
        }
    }
}

pub fn hide() {
    let h = WINDOW.get();
    if h != 0 {
        unsafe {
            let _ = ShowWindow(HWND(h as _), SW_HIDE);
        }
    }
}

fn rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF(u32::from(r) | u32::from(g) << 8 | u32::from(b) << 16)
}

/// A tab on top of an empty window.
unsafe fn paint(dc: HDC, look: &Look) {
    let px = |n: f64| (n * look.scale).round() as i32;
    let (body, tab, ink, faint) = if look.dark {
        (rgb(22, 24, 30), rgb(52, 56, 68), rgb(240, 242, 248), rgb(160, 166, 180))
    } else {
        (rgb(228, 231, 238), rgb(255, 255, 255), rgb(24, 26, 32), rgb(92, 98, 112))
    };
    let all = RECT { left: 0, top: 0, right: px(SIZE.0), bottom: px(SIZE.1) };
    let strip = RECT { left: px(8.0), top: px(8.0), right: px(SIZE.0 - 8.0), bottom: px(42.0) };
    unsafe {
        for (rect, color) in [(all, body), (strip, tab)] {
            let brush = CreateSolidBrush(color);
            FillRect(dc, &rect, brush);
            let _ = DeleteObject(brush.into());
        }
        let font = CreateFontW(-px(13.0), 0, 0, 0, 600, 0, 0, 0, DEFAULT_CHARSET, Default::default(), Default::default(), CLEARTYPE_QUALITY, 0, w!("Segoe UI"));
        let old = SelectObject(dc, font.into());
        SetBkMode(dc, TRANSPARENT);
        let flags = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS | DT_NOPREFIX;
        let mut title: Vec<u16> = look.title.encode_utf16().collect();
        let mut at = RECT { left: strip.left + px(12.0), right: strip.right - px(12.0), ..strip };
        SetTextColor(dc, ink);
        DrawTextW(dc, &mut title, &mut at, flags);
        let mut caption: Vec<u16> = look.caption.encode_utf16().collect();
        let mut at = RECT { top: strip.bottom, ..all };
        SetTextColor(dc, faint);
        DrawTextW(dc, &mut caption, &mut at, flags | DT_CENTER);
        SelectObject(dc, old);
        let _ = DeleteObject(font.into());
    }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_PAINT {
        let mut ps = PAINTSTRUCT::default();
        unsafe {
            let dc = BeginPaint(hwnd, &mut ps);
            LOOK.with(|l| paint(dc, &l.borrow()));
            let _ = EndPaint(hwnd, &ps);
        }
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(hwnd, msg, wp, lp) }
}
