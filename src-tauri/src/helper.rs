//! The app once more, but with administrator rights, for what Windows doesn't allow without them.
//! It follows the app's settings and ends with the app.
use std::{mem, path::Path, sync::Mutex};
use windows_sys::Win32::{
    Foundation::{CloseHandle, GetLastError, ERROR_CANCELLED, HANDLE, WAIT_TIMEOUT},
    System::Threading::*,
    UI::{Shell::*, WindowsAndMessaging::GetForegroundWindow},
};

/// In the helper: the app's process, to wait for its end.
pub fn app_process(id: u32) -> Option<HANDLE> {
    let app = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, id) };
    (!app.is_null()).then_some(app)
}
/// The running helper's process, as a number because a static can't hold a pointer.
pub struct Helper(Mutex<usize>);
fn alive(helper: usize) -> bool {
    helper != 0 && unsafe { WaitForSingleObject(helper as HANDLE, 0) } == WAIT_TIMEOUT
}
impl Helper {
    pub const fn new() -> Self {
        Self(Mutex::new(0))
    }
    /// Not while Windows still asks.
    pub fn running(&self) -> bool {
        self.0.try_lock().is_ok_and(|h| alive(*h))
    }
    /// Starts it, after Windows asked the user. If it ends within `wait` milliseconds, `refused`
    /// says what its exit code means.
    pub fn start(
        &self,
        mode: &str,
        settings: &Path,
        wait: u32,
        refused: impl Fn(u32) -> String,
    ) -> Result<(), String> {
        let mut helper = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if alive(*helper) {
            return Ok(());
        }
        let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain([0]).collect() };
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let (verb, exe) = (wide("runas"), wide(&exe.to_string_lossy()));
        let args = format!("{mode} {} \"{}\"", std::process::id(), settings.display());
        let args = wide(&args);
        let process = unsafe {
            let mut info: SHELLEXECUTEINFOW = mem::zeroed();
            info.cbSize = mem::size_of::<SHELLEXECUTEINFOW>() as u32;
            info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
            // Otherwise the question can hide behind the taskbar.
            info.hwnd = GetForegroundWindow();
            info.lpVerb = verb.as_ptr();
            info.lpFile = exe.as_ptr();
            info.lpParameters = args.as_ptr();
            if ShellExecuteExW(&mut info) == 0 {
                return Err(match GetLastError() {
                    ERROR_CANCELLED => "Windows needs your OK for this. Nothing changed.".into(),
                    error => format!("Windows couldn't start it: error {error}"),
                });
            }
            info.hProcess
        };
        // It ends at once if it can't do its work.
        let mut code = 0;
        unsafe {
            if WaitForSingleObject(process, wait) != WAIT_TIMEOUT {
                GetExitCodeProcess(process, &mut code);
                CloseHandle(process);
                return Err(refused(code));
            }
            if *helper != 0 {
                CloseHandle(*helper as HANDLE);
            }
        }
        *helper = process as usize;
        Ok(())
    }
}
