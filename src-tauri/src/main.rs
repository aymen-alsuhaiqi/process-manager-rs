// Prevent opening a console window on Windows release builds
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use process_manager_rs_lib::cli::handle_cli;
use process_manager_rs_lib::clipboard::ClipboardWatcher;
use process_manager_rs_lib::credentials::CredentialStore;
use process_manager_rs_lib::manager::ProcessManager;
use process_manager_rs_lib::todo::TodoStore;
use process_manager_rs_lib::win32::check_single_instance;
use process_manager_rs_lib::ytdl::YtDlpEngine;
use std::sync::Arc;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};

const ATTACH_PARENT_PROCESS: u32 = u32::MAX;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetConsoleWindow() -> HWND;
    fn AttachConsole(dw_process_id: u32) -> i32;
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    // If invoked with CLI arguments (not GUI), attach to parent terminal so stdout is visible
    let is_cli_call = args.len() > 1 && !args[1].eq_ignore_ascii_case("gui");
    if is_cli_call {
        unsafe {
            let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }

    // Check CLI first
    let pm = Arc::new(ProcessManager::new());
    let cred = Arc::new(CredentialStore::new());
    let clips = Arc::new(ClipboardWatcher::new());
    let todo = Arc::new(TodoStore::new());
    let ytdl = Arc::new(YtDlpEngine::new());

    if handle_cli(&args, &pm, &cred, &clips, &todo, &ytdl) {
        return;
    }

    // Hide console window if running in a debug build or launched with an existing console
    unsafe {
        let hwnd = GetConsoleWindow();
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_HIDE);
        }
    }

    // Single-instance check for desktop GUI
    const MUTEX_NAME: &str = "Local\\ProcessManager_RustGUI_SingleInstance";
    const WIN_TITLE: &str = "Windows Process Manager & Service Supervisor (Rust)";

    if !check_single_instance(MUTEX_NAME, WIN_TITLE) {
        return;
    }

    process_manager_rs_lib::run();
}
