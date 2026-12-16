//! The few Win32 calls this app needs, declared by hand instead of pulling in a crate.
//! Everything here is UI and local settings: windows, menus, the tray icon, message boxes and
//! reading a few per-user registry values. No networking.

#![allow(non_snake_case, clippy::upper_case_acronyms)]

use std::ffi::c_void;

pub type HANDLE = *mut c_void;
pub type HWND = HANDLE;
pub type HMENU = HANDLE;
pub type HICON = HANDLE;
pub type HBITMAP = HANDLE;
pub type HINSTANCE = HANDLE;
pub type HDC = HANDLE;
pub type HFONT = HANDLE;
pub type HBRUSH = HANDLE;
pub type WndProc = unsafe extern "system" fn(HWND, u32, usize, isize) -> isize;

pub const WM_NULL: u32 = 0x0000;
pub const WM_CREATE: u32 = 0x0001;
pub const WM_DESTROY: u32 = 0x0002;
pub const WM_SIZE: u32 = 0x0005;
pub const WM_SETFOCUS: u32 = 0x0007;
pub const WM_SETFONT: u32 = 0x0030;
pub const WM_COPYDATA: u32 = 0x004A;
pub const WM_CTLCOLOREDIT: u32 = 0x0133;
pub const WM_CTLCOLORSTATIC: u32 = 0x0138;
pub const WM_LBUTTONUP: u32 = 0x0202;
pub const WM_RBUTTONUP: u32 = 0x0205;
pub const WM_DPICHANGED: u32 = 0x02E0;
pub const WM_APP: u32 = 0x8000;

pub const MF_STRING: u32 = 0x0000;
pub const MF_GRAYED: u32 = 0x0001;
pub const MF_CHECKED: u32 = 0x0008;
pub const MF_POPUP: u32 = 0x0010;
pub const MF_SEPARATOR: u32 = 0x0800;
pub const TPM_RIGHTBUTTON: u32 = 0x0002;
pub const TPM_NONOTIFY: u32 = 0x0080;
pub const TPM_RETURNCMD: u32 = 0x0100;

pub const WS_OVERLAPPEDWINDOW: u32 = 0x00CF_0000;
pub const WS_VISIBLE: u32 = 0x1000_0000;
pub const WS_CHILD: u32 = 0x4000_0000;
pub const WS_VSCROLL: u32 = 0x0020_0000;
pub const ES_MULTILINE: u32 = 0x0004;
pub const ES_AUTOVSCROLL: u32 = 0x0040;
pub const ES_READONLY: u32 = 0x0800;
pub const EM_SETSEL: u32 = 0x00B1;
pub const EM_SCROLLCARET: u32 = 0x00B7;
pub const EM_REPLACESEL: u32 = 0x00C2;
pub const EM_SETLIMITTEXT: u32 = 0x00C5;
pub const EM_SETMARGINS: u32 = 0x00D3;
pub const EC_LEFTMARGIN: usize = 0x1;
pub const EC_RIGHTMARGIN: usize = 0x2;
pub const CW_USEDEFAULT: i32 = i32::MIN;
pub const SW_SHOWNORMAL: i32 = 1;
pub const SW_RESTORE: i32 = 9;
pub const SWP_NOMOVE: u32 = 0x0002;
pub const SWP_NOZORDER: u32 = 0x0004;
pub const SWP_NOACTIVATE: u32 = 0x0010;
pub const SMTO_ABORTIFHUNG: u32 = 0x0002;
pub const IDC_ARROW: usize = 32512;
pub const DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: isize = -4;
pub const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
pub const FW_NORMAL: i32 = 400;
pub const DEFAULT_CHARSET: u32 = 1;
pub const CLEARTYPE_QUALITY: u32 = 5;

pub const NIM_ADD: u32 = 0;
pub const NIM_DELETE: u32 = 2;
pub const NIF_MESSAGE: u32 = 0x1;
pub const NIF_ICON: u32 = 0x2;
pub const NIF_TIP: u32 = 0x4;

pub const SM_CXSMICON: i32 = 49;
pub const ERROR_ALREADY_EXISTS: u32 = 183;
const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
const MB_ICONWARNING: u32 = 0x30;
const HKEY_CURRENT_USER: usize = 0x8000_0001;
const RRF_RT_REG_SZ: u32 = 0x0000_0002;
const RRF_RT_REG_DWORD: u32 = 0x0000_0010;

#[repr(C)]
#[derive(Default)]
pub struct POINT {
    pub x: i32,
    pub y: i32,
}

#[repr(C)]
#[derive(Default)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[repr(C)]
pub struct MSG {
    pub hwnd: HWND,
    pub message: u32,
    pub wParam: usize,
    pub lParam: isize,
    pub time: u32,
    pub pt: POINT,
    pub lPrivate: u32,
}

#[repr(C)]
pub struct WNDCLASSEXW {
    pub cbSize: u32,
    pub style: u32,
    pub lpfnWndProc: WndProc,
    pub cbClsExtra: i32,
    pub cbWndExtra: i32,
    pub hInstance: HINSTANCE,
    pub hIcon: HICON,
    pub hCursor: HANDLE,
    pub hbrBackground: HANDLE,
    pub lpszMenuName: *const u16,
    pub lpszClassName: *const u16,
    pub hIconSm: HICON,
}

#[repr(C)]
pub struct NOTIFYICONDATAW {
    pub cbSize: u32,
    pub hWnd: HWND,
    pub uID: u32,
    pub uFlags: u32,
    pub uCallbackMessage: u32,
    pub hIcon: HICON,
    pub szTip: [u16; 128],
    pub dwState: u32,
    pub dwStateMask: u32,
    pub szInfo: [u16; 256],
    pub uVersion: u32,
    pub szInfoTitle: [u16; 64],
    pub dwInfoFlags: u32,
    pub guidItem: [u8; 16],
    pub hBalloonIcon: HICON,
}

#[repr(C)]
pub struct ICONINFO {
    pub fIcon: i32,
    pub xHotspot: u32,
    pub yHotspot: u32,
    pub hbmMask: HBITMAP,
    pub hbmColor: HBITMAP,
}

#[repr(C)]
pub struct COPYDATASTRUCT {
    pub dwData: usize,
    pub cbData: u32,
    pub lpData: *const c_void,
}

#[repr(C)]
#[derive(Default)]
pub struct SYSTEMTIME {
    pub wYear: u16,
    pub wMonth: u16,
    pub wDayOfWeek: u16,
    pub wDay: u16,
    pub wHour: u16,
    pub wMinute: u16,
    pub wSecond: u16,
    pub wMilliseconds: u16,
}

#[link(name = "kernel32")]
extern "system" {
    fn AttachConsole(process_id: u32) -> i32;
    pub fn GetModuleHandleW(module_name: *const u16) -> HINSTANCE;
    pub fn CreateMutexW(attributes: *const c_void, initial_owner: i32, name: *const u16) -> HANDLE;
    pub fn GetLastError() -> u32;
    pub fn GetLocalTime(time: *mut SYSTEMTIME);
}

#[link(name = "user32")]
extern "system" {
    fn MessageBoxW(hwnd: HWND, text: *const u16, caption: *const u16, kind: u32) -> i32;
    pub fn RegisterClassExW(class: *const WNDCLASSEXW) -> u16;
    pub fn CreateWindowExW(
        ex_style: u32,
        class_name: *const u16,
        window_name: *const u16,
        style: u32,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: HWND,
        menu: HMENU,
        instance: HINSTANCE,
        param: *const c_void,
    ) -> HWND;
    pub fn DefWindowProcW(hwnd: HWND, message: u32, wparam: usize, lparam: isize) -> isize;
    pub fn GetMessageW(msg: *mut MSG, hwnd: HWND, filter_min: u32, filter_max: u32) -> i32;
    pub fn TranslateMessage(msg: *const MSG) -> i32;
    pub fn DispatchMessageW(msg: *const MSG) -> isize;
    pub fn PostQuitMessage(exit_code: i32);
    pub fn DestroyWindow(hwnd: HWND) -> i32;
    pub fn RegisterWindowMessageW(name: *const u16) -> u32;
    pub fn CreatePopupMenu() -> HMENU;
    pub fn AppendMenuW(menu: HMENU, flags: u32, id_or_submenu: usize, text: *const u16) -> i32;
    pub fn TrackPopupMenu(menu: HMENU, flags: u32, x: i32, y: i32, reserved: i32, hwnd: HWND, rect: *const c_void) -> i32;
    pub fn DestroyMenu(menu: HMENU) -> i32;
    pub fn GetCursorPos(point: *mut POINT) -> i32;
    pub fn SetForegroundWindow(hwnd: HWND) -> i32;
    pub fn PostMessageW(hwnd: HWND, message: u32, wparam: usize, lparam: isize) -> i32;
    pub fn GetSystemMetrics(index: i32) -> i32;
    pub fn CreateIconIndirect(info: *const ICONINFO) -> HICON;
    pub fn FindWindowW(class_name: *const u16, window_name: *const u16) -> HWND;
    pub fn SendMessageW(hwnd: HWND, message: u32, wparam: usize, lparam: isize) -> isize;
    pub fn SendMessageTimeoutW(
        hwnd: HWND,
        message: u32,
        wparam: usize,
        lparam: isize,
        flags: u32,
        timeout_milliseconds: u32,
        result: *mut usize,
    ) -> isize;
    pub fn ShowWindow(hwnd: HWND, command: i32) -> i32;
    pub fn MoveWindow(hwnd: HWND, x: i32, y: i32, width: i32, height: i32, repaint: i32) -> i32;
    pub fn SetWindowPos(hwnd: HWND, insert_after: HWND, x: i32, y: i32, width: i32, height: i32, flags: u32) -> i32;
    pub fn SetFocus(hwnd: HWND) -> HWND;
    pub fn GetWindowTextLengthW(hwnd: HWND) -> i32;
    pub fn LoadCursorW(instance: HINSTANCE, name: *const u16) -> HANDLE;
    pub fn SetProcessDpiAwarenessContext(context: isize) -> i32;
    pub fn GetDpiForWindow(hwnd: HWND) -> u32;
}

#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(message: u32, data: *const NOTIFYICONDATAW) -> i32;
    fn ShellExecuteW(
        hwnd: HWND,
        operation: *const u16,
        file: *const u16,
        parameters: *const u16,
        directory: *const u16,
        show: i32,
    ) -> HINSTANCE;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn CreateBitmap(width: i32, height: i32, planes: u32, bits_per_pixel: u32, bits: *const c_void) -> HBITMAP;
    pub fn DeleteObject(object: HANDLE) -> i32;
    pub fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike_out: u32,
        char_set: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face_name: *const u16,
    ) -> HFONT;
    pub fn CreateSolidBrush(color: u32) -> HBRUSH;
    pub fn SetTextColor(hdc: HDC, color: u32) -> u32;
    pub fn SetBkColor(hdc: HDC, color: u32) -> u32;
}

#[link(name = "advapi32")]
extern "system" {
    fn RegGetValueW(
        key: HANDLE,
        sub_key: *const u16,
        value_name: *const u16,
        flags: u32,
        value_type: *mut u32,
        data: *mut c_void,
        data_size_bytes: *mut u32,
    ) -> i32;
}

#[link(name = "dwmapi")]
extern "system" {
    pub fn DwmSetWindowAttribute(hwnd: HWND, attribute: u32, value: *const c_void, value_size_bytes: u32) -> i32;
}

#[link(name = "uxtheme")]
extern "system" {
    pub fn SetWindowTheme(hwnd: HWND, app_name: *const u16, id_list: *const u16) -> i32;
}

/// UTF-16 with a trailing NUL, as Win32 expects.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Copies text into a fixed-size UTF-16 field, truncating and NUL-terminating.
pub fn copy_wide<const N: usize>(text: &str, field: &mut [u16; N]) {
    for (slot, unit) in field.iter_mut().zip(text.encode_utf16().take(N - 1)) {
        *slot = unit;
    }
}

pub fn show_error(text: &str) {
    let text = wide(text);
    let caption = wide("linklet");
    unsafe {
        MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), MB_ICONWARNING);
    }
}

/// Lets `--test` print to the terminal it was started from, despite the GUI subsystem.
pub fn attach_parent_console() {
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

/// Opens a Windows settings page such as `ms-settings:defaultapps`.
pub fn open_settings_page(uri: &str) {
    let operation = wide("open");
    let uri = wide(uri);
    unsafe {
        ShellExecuteW(std::ptr::null_mut(), operation.as_ptr(), uri.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL);
    }
}

/// Reads a per-user registry string, such as which app handles https links.
pub fn read_user_registry_string(sub_key: &str, value_name: &str) -> Option<String> {
    const MAX_VALUE_UNITS: usize = 512;
    let mut buffer = [0u16; MAX_VALUE_UNITS];
    let mut size_bytes = (MAX_VALUE_UNITS * 2) as u32;
    read_user_registry_value(sub_key, value_name, RRF_RT_REG_SZ, buffer.as_mut_ptr().cast(), &mut size_bytes)?;

    let length = buffer.iter().position(|&unit| unit == 0).unwrap_or(MAX_VALUE_UNITS);
    Some(String::from_utf16_lossy(&buffer[..length]))
}

pub fn read_user_registry_dword(sub_key: &str, value_name: &str) -> Option<u32> {
    let mut value = 0u32;
    let mut size_bytes = size_of::<u32>() as u32;
    read_user_registry_value(sub_key, value_name, RRF_RT_REG_DWORD, (&mut value as *mut u32).cast(), &mut size_bytes)?;
    Some(value)
}

fn read_user_registry_value(sub_key: &str, value_name: &str, kind: u32, data: *mut c_void, size_bytes: &mut u32) -> Option<()> {
    let sub_key = wide(sub_key);
    let value_name = wide(value_name);
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER as HANDLE,
            sub_key.as_ptr(),
            value_name.as_ptr(),
            kind,
            std::ptr::null_mut(),
            data,
            size_bytes,
        )
    };
    (status == 0).then_some(())
}
