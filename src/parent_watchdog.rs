//! Exit the plugin when the OpenDeck host process disappears.
//!
//! OpenDeck starts every plugin as a child process. When the host is killed
//! abruptly (crash, forced restart, updater) the plugin can keep running even
//! though its socket is gone, and it keeps the HID device open. A fresh
//! OpenDeck instance then fails to claim the device and the UI shows
//! "No devices detected" until the plugin processes are killed by hand.
//!
//! Waiting on the parent process handle is a kernel-level liveness check, so it
//! works even when the plugin is busy or stuck shutting down.

#[cfg(target_os = "windows")]
pub fn spawn() {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW,
        TH32CS_SNAPPROCESS,
    };
    use windows_sys::Win32::System::Threading::{
        INFINITE, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
    };

    std::thread::spawn(|| {
        let Some(parent) = parent_pid() else {
            log::warn!("Could not determine the OpenDeck process, skipping parent watchdog");
            return;
        };

        let handle = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, parent) };
        if handle.is_null() {
            log::warn!("Could not open the OpenDeck process handle, exiting");
            std::process::exit(0);
        }

        unsafe {
            WaitForSingleObject(handle, INFINITE);
            CloseHandle(handle);
        }

        log::info!("OpenDeck process {parent} exited, shutting down plugin");
        std::process::exit(0);
    });

    fn parent_pid() -> Option<u32> {
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if snapshot == INVALID_HANDLE_VALUE {
            return None;
        }

        let mut entry: PROCESSENTRY32W = unsafe { std::mem::zeroed() };
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;

        let current = std::process::id();
        let mut result = None;

        if unsafe { Process32FirstW(snapshot, &mut entry) } != 0 {
            loop {
                if entry.th32ProcessID == current {
                    result = Some(entry.th32ParentProcessID);
                    break;
                }
                if unsafe { Process32NextW(snapshot, &mut entry) } == 0 {
                    break;
                }
            }
        }

        unsafe { CloseHandle(snapshot) };
        result
    }
}

#[cfg(not(target_os = "windows"))]
pub fn spawn() {}
