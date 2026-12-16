//! The tray icon: shows the last link and lets you send that site to a different browser.

use std::process::Command;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicPtr, AtomicU32, Ordering};

use crate::config::{self, Config, Destination};
use crate::win32::{self as w, HWND};
use crate::{debug_window, default_browser, last_link, launch, paths, routing_report, rule_editor, tray_icon_art, url_match};

const TRAY_CALLBACK_MESSAGE: u32 = w::WM_APP + 1;
const TRAY_ICON_ID: u32 = 1;
const SINGLE_INSTANCE_MUTEX: &str = "Local\\linkletTray";
const WINDOW_CLASS: &str = "linkletTrayWindow";
const MAX_SHOWN_URL_CHARS: usize = 70;

const COMMAND_EDIT_RULES: u32 = 1;
const COMMAND_EXIT: u32 = 2;
const COMMAND_DEFAULT_BROWSER: u32 = 3;
const COMMAND_DEBUG_WINDOW: u32 = 4;
// Menu ids for "send pattern N to destination M" are SEND_BASE + N * SEND_STRIDE + M.
const COMMAND_SEND_BASE: u32 = 1000;
const COMMAND_SEND_STRIDE: u32 = 100;

static TRAY_ICON: AtomicPtr<std::ffi::c_void> = AtomicPtr::new(null_mut());
static TASKBAR_CREATED_MESSAGE: AtomicU32 = AtomicU32::new(0);

pub fn run() {
    if another_tray_is_running() {
        return;
    }

    let hwnd = create_hidden_window();
    if hwnd.is_null() {
        w::show_error("Couldn't start the tray icon.");
        return;
    }
    TRAY_ICON.store(tray_icon_art::create_icon(), Ordering::Relaxed);
    add_tray_icon(hwnd);

    run_message_loop();
}

fn another_tray_is_running() -> bool {
    let name = w::wide(SINGLE_INSTANCE_MUTEX);
    unsafe {
        // The handle is intentionally kept open for the life of the process.
        w::CreateMutexW(null_mut(), 0, name.as_ptr());
        w::GetLastError() == w::ERROR_ALREADY_EXISTS
    }
}

fn create_hidden_window() -> HWND {
    let class_name = w::wide(WINDOW_CLASS);
    let taskbar_created = w::wide("TaskbarCreated");
    unsafe {
        let instance = w::GetModuleHandleW(null_mut());
        let class = w::WNDCLASSEXW {
            cbSize: size_of::<w::WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: window_proc,
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: instance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null_mut(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: null_mut(),
        };
        w::RegisterClassExW(&class);
        TASKBAR_CREATED_MESSAGE.store(w::RegisterWindowMessageW(taskbar_created.as_ptr()), Ordering::Relaxed);

        // A real (never shown) top-level window, because message-only windows don't get
        // the TaskbarCreated broadcast we need after Explorer restarts.
        w::CreateWindowExW(0, class_name.as_ptr(), class_name.as_ptr(), 0, 0, 0, 0, 0, null_mut(), null_mut(), instance, null_mut())
    }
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
    let mouse_event = (lparam as u32) & 0xFFFF;
    let is_tray_click = message == TRAY_CALLBACK_MESSAGE && (mouse_event == w::WM_LBUTTONUP || mouse_event == w::WM_RBUTTONUP);
    let explorer_restarted = message != 0 && message == TASKBAR_CREATED_MESSAGE.load(Ordering::Relaxed);

    if is_tray_click {
        show_menu(hwnd);
        0
    } else if explorer_restarted {
        add_tray_icon(hwnd);
        0
    } else if message == w::WM_DESTROY {
        remove_tray_icon(hwnd);
        w::PostQuitMessage(0);
        0
    } else {
        w::DefWindowProcW(hwnd, message, wparam, lparam)
    }
}

fn tray_icon_data(hwnd: HWND) -> w::NOTIFYICONDATAW {
    let mut data: w::NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    data.cbSize = size_of::<w::NOTIFYICONDATAW>() as u32;
    data.hWnd = hwnd;
    data.uID = TRAY_ICON_ID;
    data
}

fn add_tray_icon(hwnd: HWND) {
    let mut data = tray_icon_data(hwnd);
    data.uFlags = w::NIF_MESSAGE | w::NIF_ICON | w::NIF_TIP;
    data.uCallbackMessage = TRAY_CALLBACK_MESSAGE;
    data.hIcon = TRAY_ICON.load(Ordering::Relaxed);
    w::copy_wide("linklet", &mut data.szTip);
    unsafe {
        w::Shell_NotifyIconW(w::NIM_ADD, &data);
    }
}

fn remove_tray_icon(hwnd: HWND) {
    let data = tray_icon_data(hwnd);
    unsafe {
        w::Shell_NotifyIconW(w::NIM_DELETE, &data);
    }
}

/// What the menu offers, kept so the chosen command id can be turned back into an action.
struct MenuChoices {
    url: Option<String>,
    patterns: Vec<String>,
    destinations: Vec<Destination>,
}

fn show_menu(hwnd: HWND) {
    let config = config::load(&paths::rules_file());
    let last_url = last_link::load();

    let choices = MenuChoices {
        patterns: last_url.as_deref().map(url_match::suggested_patterns).unwrap_or_default(),
        destinations: config.as_ref().map(Config::destinations).unwrap_or_default(),
        url: last_url,
    };

    let chosen_command = unsafe {
        let menu = w::CreatePopupMenu();
        append_link_items(menu, &choices, config.as_ref());
        append_item(menu, w::MF_SEPARATOR, 0, "");
        append_default_browser_item(menu);
        append_item(menu, w::MF_STRING, COMMAND_DEBUG_WINDOW as usize, "Debug window…");
        append_item(menu, w::MF_STRING, COMMAND_EDIT_RULES as usize, "Edit rules…");
        append_item(menu, w::MF_STRING, COMMAND_EXIT as usize, "Exit");

        // Foreground + WM_NULL is the documented dance that makes the menu close when you click away.
        let mut cursor = w::POINT::default();
        w::GetCursorPos(&mut cursor);
        w::SetForegroundWindow(hwnd);
        let flags = w::TPM_RETURNCMD | w::TPM_NONOTIFY | w::TPM_RIGHTBUTTON;
        let command = w::TrackPopupMenu(menu, flags, cursor.x, cursor.y, 0, hwnd, null_mut());
        w::PostMessageW(hwnd, w::WM_NULL, 0, 0);
        w::DestroyMenu(menu);
        command as u32
    };

    handle_command(hwnd, chosen_command, &choices);
}

unsafe fn append_link_items(menu: w::HMENU, choices: &MenuChoices, config: Result<&Config, &String>) {
    let config = match config {
        Ok(config) => config,
        Err(error) => {
            append_item(menu, w::MF_GRAYED, 0, &format!("Rules file problem: {error}"));
            return;
        }
    };
    let Some(url) = &choices.url else {
        append_item(menu, w::MF_GRAYED, 0, "No links opened yet");
        return;
    };

    let opened_in = config.decide(url).label;
    append_item(menu, w::MF_GRAYED, 0, &format!("Last link: {}", shorten(url)));
    append_item(menu, w::MF_GRAYED, 0, &format!("Opened in {opened_in}"));

    for (pattern_index, pattern) in choices.patterns.iter().enumerate() {
        let submenu = w::CreatePopupMenu();
        for (destination_index, destination) in choices.destinations.iter().enumerate() {
            let id = COMMAND_SEND_BASE + pattern_index as u32 * COMMAND_SEND_STRIDE + destination_index as u32;
            let check = if destination.label == opened_in { w::MF_CHECKED } else { 0 };
            append_item(submenu, w::MF_STRING | check, id as usize, &destination.label);
        }
        append_item(menu, w::MF_POPUP, submenu as usize, &format!("Send {pattern} to"));
    }
}

/// Browsers like Firefox ask to become the default and take links away, so the menu says so.
unsafe fn append_default_browser_item(menu: w::HMENU) {
    let id = COMMAND_DEFAULT_BROWSER as usize;
    match default_browser::other_handler() {
        None => append_item(menu, w::MF_STRING | w::MF_CHECKED, id, "linklet is the default browser"),
        Some(other) => append_item(menu, w::MF_STRING, id, &format!("Make linklet the default browser (now {other})…")),
    }
}

unsafe fn append_item(menu: w::HMENU, flags: u32, id: usize, text: &str) {
    // `&` marks a keyboard shortcut in menus, so links need it doubled.
    let text = w::wide(&text.replace('&', "&&"));
    w::AppendMenuW(menu, flags, id, text.as_ptr());
}

fn shorten(url: &str) -> String {
    let without_scheme = url.split_once("://").map_or(url, |(_, rest)| rest);
    if without_scheme.chars().count() <= MAX_SHOWN_URL_CHARS {
        return without_scheme.to_string();
    }
    let kept: String = without_scheme.chars().take(MAX_SHOWN_URL_CHARS - 1).collect();
    format!("{kept}…")
}

fn handle_command(hwnd: HWND, command: u32, choices: &MenuChoices) {
    match command {
        0 => {}
        COMMAND_EXIT => unsafe {
            w::DestroyWindow(hwnd);
        },
        COMMAND_EDIT_RULES => edit_rules(),
        COMMAND_DEFAULT_BROWSER => default_browser::open_settings(),
        COMMAND_DEBUG_WINDOW => open_debug_window(),
        _ if command >= COMMAND_SEND_BASE => {
            let offset = command - COMMAND_SEND_BASE;
            let pattern = choices.patterns.get((offset / COMMAND_SEND_STRIDE) as usize);
            let destination = choices.destinations.get((offset % COMMAND_SEND_STRIDE) as usize);
            if let (Some(url), Some(pattern), Some(destination)) = (&choices.url, pattern, destination) {
                if let Err(error) = send_to(url, pattern, destination) {
                    w::show_error(&error);
                }
            }
        }
        _ => {}
    }
}

/// Saves a rule sending `pattern` to the destination, then reopens the link there.
fn send_to(url: &str, pattern: &str, destination: &Destination) -> Result<(), String> {
    let rules_path = paths::rules_file();
    let rules_text = std::fs::read_to_string(&rules_path).map_err(|e| format!("Can't read {}: {e}", rules_path.display()))?;

    let section_label = config::section_label_for(destination);
    let updated = rule_editor::add_rule(&rules_text, &section_label, &destination.target, pattern)?;
    let config = config::parse(&updated).map_err(|e| format!("The new rule didn't parse, so nothing was saved: {e}"))?;
    std::fs::write(&rules_path, updated).map_err(|e| format!("Can't save {}: {e}", rules_path.display()))?;

    let decision = config.decide(url);
    let launch_result = launch::open(&config, &decision.target, url);

    let mut details = routing_report::explain(url, &decision);
    details.push(format!("reopened from the tray after you sent `{pattern}` to {}", destination.label));
    if let Err(error) = &launch_result {
        details.push(format!("couldn't start the browser: {error}"));
    }
    debug_window::report(url, &details);

    launch_result.map_err(|e| format!("Saved the rule, but couldn't reopen the link: {e}"))
}

/// The debug window runs as its own process, so it keeps working even if the tray restarts.
fn open_debug_window() {
    let started = std::env::current_exe().and_then(|exe| Command::new(exe).arg("--debug").spawn());
    if let Err(error) = started {
        w::show_error(&format!("Couldn't open the debug window: {error}"));
    }
}

fn edit_rules() {
    let rules_path = paths::rules_file();
    if let Err(error) = Command::new("notepad.exe").arg(&rules_path).spawn() {
        w::show_error(&format!("Couldn't open {}: {error}", rules_path.display()));
    }
}
