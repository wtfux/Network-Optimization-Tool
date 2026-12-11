use netopt_core::BackendError;
use std::os::windows::process::CommandExt;
use std::process::{Command, Output};

/// Win32 `CREATE_NO_WINDOW` flag so background helper commands never flash a console window.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Runs a Windows executable invisibly and captures UTF-8/lossy stdout + stderr.
pub fn run_hidden(program: &str, args: &[&str]) -> Result<Output, BackendError> {
    Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|err| BackendError::CommandFailed {
            command: format!("{program} {}", args.join(" ")),
            detail: err.to_string(),
        })
}

/// Runs a hidden PowerShell snippet with `-NoProfile -NonInteractive`.
pub fn run_powershell(script: &str) -> Result<String, BackendError> {
    let output = run_hidden(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ],
    )?;

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if output.status.success() {
        Ok(stdout)
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        Err(BackendError::CommandFailed {
            command: "powershell.exe".into(),
            detail: if stderr.is_empty() { stdout } else { stderr },
        })
    }
}

/// Runs `netsh` silently and returns stdout (even on partial status when needed).
pub fn run_netsh(args: &[&str]) -> Result<(bool, String), BackendError> {
    let output = run_hidden("netsh.exe", args)?;
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let combined = if stderr.is_empty() {
        stdout
    } else if stdout.is_empty() {
        stderr
    } else {
        format!("{stdout}\n{stderr}")
    };
    Ok((output.status.success(), combined))
}
