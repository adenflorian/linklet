//! The debug window: a live log of each clicked link, where it went and why.
//!
//! Each clicked link starts its own short-lived linklet process, so those processes hand their
//! report to this window with WM_COPYDATA, a plain local window message. Nothing is written to
//! disk, and while the window is closed the reports go nowhere.

use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};

use crate::win32::{self as w, HWND};
use crate::{default_browser, paths, tray_icon_art};

const WINDOW_CLASS: &str = "linkletDebugWindow";
const WINDOW_TITLE: &str = "linklet debug";
/// Tags our WM_COPYDATA messages, so anything another app sends this window is ignored.
const REPORT_MESSAGE_TAG: usize = 0x6C6B_6C74;
/// A hung debug window must never hold up opening a link for longer than this.
const SEND_TIMEOUT_MILLISECONDS: u32 = 1000;

const BASE_DPI: i32 = 96;
const POINTS_PER_INCH: i32 = 72;
const WINDOW_WIDTH_AT_BASE_DPI: i32 = 780;
const WINDOW_HEIGHT_AT_BASE_DPI: i32 = 520;
const TEXT_MARGIN_AT_BASE_DPI: i32 = 10;
const FONT_SIZE_POINTS: i32 = 10;
const FONT_FACE: &str = "Consolas";
/// Lines after the first line up under the URL, past the "HH:MM:SS  " timestamp.
const CONTINUATION_INDENT: &str = "          ";

const PERSONALIZE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const DARK_COLORS: Colors = Colors { background: rgb(0x18, 0x19, 0x1C), text: rgb(0xE4, 0xE4, 0xE7) };
const LIGHT_COLORS: Colors = Colors { background: rgb(0xFF, 0xFF, 0xFF), text: rgb(0x1F, 0x1F, 0x23) };

static EDIT_CONTROL: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static FONT: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static BACKGROUND_BRUSH: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static USES_DARK_MODE: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Copy)]
struct Colors {
    background: u32,
    text: u32,
}

/// Win32 COLORREF order is 0x00BBGGRR.
const fn rgb(red: u8, green: u8, blue: u8) -> u32 {
    red as u32 | (green as u32) << 8 | (blue as u32) << 16
}

/// Sends one link's report to the debug window, if it's open. Never fails loudly: the link
/// matters more than the log.
pub fn report(url: &str, details: &[String]) {
    let class_name = w::wide(WINDOW_CLASS);
    let window = unsafe { w::FindWindowW(class_name.as_ptr(), null()) };
    if window.is_null() {
        return;
    }

    let text: Vec<u16> = std::iter::once(url.trim().to_string())
        .chain(details.iter().cloned())
        .collect::<Vec<_>>()
        .join("\n")
        .encode_utf16()
        .collect();
    let data = w::COPYDATASTRUCT {
        dwData: REPORT_MESSAGE_TAG,
        cbData: (text.len() * size_of::<u16>()) as u32,
        lpData: text.as_ptr().cast(),
    };
    unsafe {
        w::SendMessageTimeoutW(
            window,
            w::WM_COPYDATA,
            0,
            &data as *const w::COPYDATASTRUCT as isize,
            w::SMTO_ABORTIFHUNG,
            SEND_TIMEOUT_MILLISECONDS,
            null_mut(),
        );
    }
}

/// `--debug`: shows the window, or brings an already open one to the front.
pub fn run() {
    if bring_existing_window_forward() {
        return;
    }

    unsafe {
        w::SetProcessDpiAwarenessContext(w::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    let uses_dark_mode = w::read_user_registry_dword(PERSONALIZE_KEY, "AppsUseLightTheme") == Some(0);
    USES_DARK_MODE.store(uses_dark_mode, Ordering::Relaxed);
    BACKGROUND_BRUSH.store(unsafe { w::CreateSolidBrush(colors().background) }, Ordering::Relaxed);

    let window = create_window();
    if window.is_null() {
        w::show_error("Couldn't open the debug window.");
        return;
    }
    run_message_loop();
}

fn colors() -> Colors {
    if USES_DARK_MODE.load(Ordering::Relaxed) {
        DARK_COLORS
    } else {
        LIGHT_COLORS
    }
}

fn bring_existing_window_forward() -> bool {
    let class_name = w::wide(WINDOW_CLASS);
    unsafe {
        let existing = w::FindWindowW(class_name.as_ptr(), null());
        if existing.is_null() {
            return false;
        }
        w::ShowWindow(existing, w::SW_RESTORE);
        w::SetForegroundWindow(existing);
    }
    true
}

fn create_window() -> HWND {
    let class_name = w::wide(WINDOW_CLASS);
    let title = w::wide(WINDOW_TITLE);
    unsafe {
        let instance = w::GetModuleHandleW(null());
        let icon = tray_icon_art::create_icon();
        let class = w::WNDCLASSEXW {
            cbSize: size_of::<w::WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: window_proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: icon,
            hCursor: w::LoadCursorW(null_mut(), w::IDC_ARROW as *const u16),
            hbrBackground: BACKGROUND_BRUSH.load(Ordering::Relaxed),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: icon,
        };
        w::RegisterClassExW(&class);

        let window = w::CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            w::WS_OVERLAPPEDWINDOW,
            w::CW_USEDEFAULT,
            w::CW_USEDEFAULT,
            WINDOW_WIDTH_AT_BASE_DPI,
            WINDOW_HEIGHT_AT_BASE_DPI,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if window.is_null() {
            return window;
        }

        // Size for the monitor's scale before showing, so the window doesn't visibly jump.
        let dpi = w::GetDpiForWindow(window) as i32;
        let width = scale(WINDOW_WIDTH_AT_BASE_DPI, dpi);
        let height = scale(WINDOW_HEIGHT_AT_BASE_DPI, dpi);
        w::SetWindowPos(window, null_mut(), 0, 0, width, height, w::SWP_NOZORDER | w::SWP_NOACTIVATE | w::SWP_NOMOVE);
        if USES_DARK_MODE.load(Ordering::Relaxed) {
            let enabled: i32 = 1;
            w::DwmSetWindowAttribute(window, w::DWMWA_USE_IMMERSIVE_DARK_MODE, (&enabled as *const i32).cast(), 4);
        }
        w::ShowWindow(window, w::SW_SHOWNORMAL);
        w::SetForegroundWindow(window);
        window
    }
}

fn scale(pixels_at_base_dpi: i32, dpi: i32) -> i32 {
    pixels_at_base_dpi * dpi / BASE_DPI
}

fn run_message_loop() {
    unsafe {
        let mut message: w::MSG = std::mem::zeroed();
        while w::GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            w::TranslateMessage(&message);
            w::DispatchMessageW(&message);
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, wparam: usize, lparam: isize) -> isize {
    match message {
        w::WM_CREATE => {
            create_log_control(hwnd);
            append_text(&intro_text());
            0
        }
        w::WM_SIZE => {
            let width = (lparam & 0xFFFF) as i32;
            let height = ((lparam >> 16) & 0xFFFF) as i32;
            w::MoveWindow(EDIT_CONTROL.load(Ordering::Relaxed), 0, 0, width, height, 1);
            0
        }
        w::WM_SETFOCUS => {
            w::SetFocus(EDIT_CONTROL.load(Ordering::Relaxed));
            0
        }
        w::WM_DPICHANGED => {
            let suggested = &*(lparam as *const w::RECT);
            let width = suggested.right - suggested.left;
            let height = suggested.bottom - suggested.top;
            w::SetWindowPos(hwnd, null_mut(), suggested.left, suggested.top, width, height, w::SWP_NOZORDER | w::SWP_NOACTIVATE);
            apply_font_for_dpi((wparam & 0xFFFF) as i32);
            0
        }
        // A read-only edit control asks for "static" colors.
        w::WM_CTLCOLORSTATIC | w::WM_CTLCOLOREDIT => {
            let device_context = wparam as w::HDC;
            w::SetTextColor(device_context, colors().text);
            w::SetBkColor(device_context, colors().background);
            BACKGROUND_BRUSH.load(Ordering::Relaxed) as isize
        }
        w::WM_COPYDATA => {
            let data = &*(lparam as *const w::COPYDATASTRUCT);
            let is_our_report = data.dwData == REPORT_MESSAGE_TAG && !data.lpData.is_null();
            if !is_our_report {
                return 0;
            }
            let units = std::slice::from_raw_parts(data.lpData as *const u16, data.cbData as usize / size_of::<u16>());
            append_report(&String::from_utf16_lossy(units));
            1
        }
        w::WM_DESTROY => {
            w::PostQuitMessage(0);
            0
        }
        _ => w::DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

unsafe fn create_log_control(parent: HWND) {
    let edit_class = w::wide("EDIT");
    let style = w::WS_CHILD | w::WS_VISIBLE | w::WS_VSCROLL | w::ES_MULTILINE | w::ES_AUTOVSCROLL | w::ES_READONLY;
    let edit = w::CreateWindowExW(0, edit_class.as_ptr(), null(), style, 0, 0, 0, 0, parent, null_mut(), w::GetModuleHandleW(null()), null());
    EDIT_CONTROL.store(edit, Ordering::Relaxed);

    // Lift the default 32K character limit so a long session keeps logging.
    w::SendMessageW(edit, w::EM_SETLIMITTEXT, 0, 0);
    if USES_DARK_MODE.load(Ordering::Relaxed) {
        let dark_theme = w::wide("DarkMode_Explorer");
        w::SetWindowTheme(edit, dark_theme.as_ptr(), null());
    }
    apply_font_for_dpi(w::GetDpiForWindow(parent) as i32);
}

unsafe fn apply_font_for_dpi(dpi: i32) {
    let face = w::wide(FONT_FACE);
    let height = -(FONT_SIZE_POINTS * dpi / POINTS_PER_INCH);
    let font = w::CreateFontW(height, 0, 0, 0, w::FW_NORMAL, 0, 0, 0, w::DEFAULT_CHARSET, 0, 0, w::CLEARTYPE_QUALITY, 0, face.as_ptr());

    let edit = EDIT_CONTROL.load(Ordering::Relaxed);
    w::SendMessageW(edit, w::WM_SETFONT, font as usize, 1);
    let margin = scale(TEXT_MARGIN_AT_BASE_DPI, dpi) as isize;
    w::SendMessageW(edit, w::EM_SETMARGINS, w::EC_LEFTMARGIN | w::EC_RIGHTMARGIN, margin | (margin << 16));

    let old_font = FONT.swap(font, Ordering::Relaxed);
    if !old_font.is_null() {
        w::DeleteObject(old_font);
    }
}

fn intro_text() -> String {
    let default_browser_line = match default_browser::other_handler() {
        None => "Default browser: linklet".to_string(),
        Some(other) => format!(
            "WARNING: Windows sends links to {other}, not linklet, so clicks won't show up here.\n\
             Fix it from the tray menu: Make linklet the default browser."
        ),
    };
    format!(
        "linklet debug window\n\
         Rules: {}\n\
         {default_browser_line}\n\
         Click links in other apps and each one shows up here with where it went and why.\n\
         Nothing is saved. Closing this window stops the log.\n\n",
        paths::rules_file().display()
    )
}

fn append_report(report: &str) {
    let mut lines = report.lines();
    let first_line = lines.next().unwrap_or_default();
    let mut text = format!("{}  {first_line}", local_time_text());
    for line in lines {
        text.push('\n');
        text.push_str(CONTINUATION_INDENT);
        text.push_str(line);
    }
    text.push_str("\n\n");
    append_text(&text);
}

fn local_time_text() -> String {
    let mut time = w::SYSTEMTIME::default();
    unsafe {
        w::GetLocalTime(&mut time);
    }
    format!("{:02}:{:02}:{:02}", time.wHour, time.wMinute, time.wSecond)
}

/// Adds text at the end of the log and scrolls to it.
fn append_text(text: &str) {
    let edit = EDIT_CONTROL.load(Ordering::Relaxed);
    let text = w::wide(&text.replace('\n', "\r\n"));
    unsafe {
        let end = w::GetWindowTextLengthW(edit) as usize;
        w::SendMessageW(edit, w::EM_SETSEL, end, end as isize);
        w::SendMessageW(edit, w::EM_REPLACESEL, 0, text.as_ptr() as isize);
        w::SendMessageW(edit, w::EM_SCROLLCARET, 0, 0);
    }
}
