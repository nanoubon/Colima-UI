use std::process::Command;

use thiserror::Error;

/// Errors thrown when executing an AppleScript via `TerminalLauncher`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TerminalLaunchError {
    #[error("Failed to launch osascript: {0}")]
    LaunchFailed(String),

    #[error("{}", format_exec_error(*error_number, message))]
    ExecutionFailed {
        message: String,
        error_number: Option<i32>,
    },
}

fn format_exec_error(error_number: Option<i32>, message: &str) -> String {
    match error_number {
        Some(num) => format!("AppleScript failed ({num}): {message}"),
        None => format!("AppleScript failed: {message}"),
    }
}

/// Runs generated AppleScript snippets against Terminal.app via `/usr/bin/osascript`.
pub struct TerminalLauncher;

impl TerminalLauncher {
    pub fn run_applescript(script: &str) -> Result<(), TerminalLaunchError> {
        let output = Command::new("/usr/bin/osascript")
            .args(["-e", script])
            .output()
            .map_err(|e| TerminalLaunchError::LaunchFailed(e.to_string()))?;

        if output.status.success() {
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let message = if stderr.is_empty() {
                "Unknown AppleScript execution error.".to_string()
            } else {
                stderr
            };
            Err(TerminalLaunchError::ExecutionFailed {
                message,
                error_number: output.status.code(),
            })
        }
    }
}
