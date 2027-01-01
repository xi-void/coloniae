//! Win32 adapters for the UI thread. No OS handles enter the engine.
use std::{
    env, io,
    os::windows::io::IntoRawHandle,
    path::{Path, PathBuf},
    ptr::null_mut,
};
use windows_sys::Win32::{
    Security::Cryptography::{BCryptGenRandom, BCRYPT_USE_SYSTEM_PREFERRED_RNG},
    System::Console::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

pub mod installation;
pub mod pointer;

pub fn config_dir() -> Option<PathBuf> {
    coloniae::storage::local_data()
}
pub fn state_dir() -> Option<PathBuf> {
    config_dir().map(|p| p.join("state"))
}

pub fn initialize() {
    // SAFETY: process initialization before creating windows or writing output.
    unsafe {
        SetProcessDPIAware();
        if GetStdHandle(STD_OUTPUT_HANDLE).is_null() {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

pub fn start_log(root: &Path) -> io::Result<()> {
    // Preserve redirected streams and an attached developer console.
    // SAFETY: inspect process standard handles only.
    if !unsafe { GetStdHandle(STD_ERROR_HANDLE) }.is_null() {
        return Ok(());
    }
    let dir = config_dir().ok_or_else(|| io::Error::other("Missing LOCALAPPDATA"))?;
    let dir = coloniae::sim::replay::save::state_directory(&dir, root)?;
    let path = dir.join("coloniae.log");
    let temp = dir.join(format!(".log-{}.tmp", std::process::id()));
    let file = coloniae::storage::private_file().open(&temp)?;
    std::fs::rename(temp, path)?;
    // SAFETY: the process owns this writable handle until exit.
    unsafe {
        SetStdHandle(STD_ERROR_HANDLE, file.into_raw_handle());
    }
    eprintln!("Coloniae II {} | Windows CPU", env!("CARGO_PKG_VERSION"));
    Ok(())
}

pub fn message(text: &str) {
    let text: Vec<_> = text.encode_utf16().chain([0]).collect();
    // SAFETY: both UTF-16 buffers live until this modal call returns.
    unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            windows_sys::w!("Coloniae II"),
            MB_OK | MB_ICONWARNING,
        );
    }
}

pub fn alt() -> bool {
    // minifb 0.28 forwards WM_SYSKEYDOWN but omits both Alt scan codes.
    // SAFETY: read the modifier for the current thread's dispatched message.
    unsafe { GetKeyState(VK_MENU.into()) < 0 }
}

pub fn seed() -> io::Result<u32> {
    let mut bytes = [0; 4];
    // SAFETY: the system provider writes exactly four bytes of host entropy.
    let status = unsafe {
        BCryptGenRandom(
            null_mut(),
            bytes.as_mut_ptr(),
            4,
            BCRYPT_USE_SYSTEM_PREFERRED_RNG,
        )
    };
    if status < 0 {
        return Err(io::Error::other("Cannot choose randomized start positions"));
    }
    Ok(u32::from_le_bytes(bytes))
}

pub fn library(name: &str) -> Result<PathBuf, String> {
    env::current_exe()
        .map(|p| p.with_file_name(name))
        .map_err(|e| e.to_string())
}
