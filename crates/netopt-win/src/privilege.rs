use netopt_core::{BackendError, PrivilegeLevel};
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Security::{
    GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

/// Checks the current process's Windows security token elevation state via Win32 API.
pub fn current_privilege_level() -> PrivilegeLevel {
    // SAFETY: Standard Win32 token query against the current process pseudo-handle.
    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return PrivilegeLevel::StandardUser;
        }

        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut returned_len: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            (&mut elevation as *mut TOKEN_ELEVATION).cast(),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned_len,
        );
        CloseHandle(token);

        if ok != 0 && elevation.TokenIsElevated != 0 {
            PrivilegeLevel::Administrator
        } else {
            PrivilegeLevel::StandardUser
        }
    }
}

/// Triggers a Windows UAC elevation prompt to relaunch the current binary as Administrator.
pub fn relaunch_elevated() -> Result<(), BackendError> {
    let exe = std::env::current_exe()?;
    let verb = to_wide("runas");
    let file = to_wide(exe.as_os_str());

    // SAFETY: `verb` and `file` are valid null-terminated UTF-16 strings for the call duration.
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };

    // Per Win32 docs, ShellExecuteW returns a value > 32 on success.
    if (result as isize) > 32 {
        Ok(())
    } else {
        Err(BackendError::Other(format!(
            "UAC elevation request was declined or failed (code {})",
            result as isize
        )))
    }
}

fn to_wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(std::iter::once(0)).collect()
}
