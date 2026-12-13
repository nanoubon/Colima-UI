use thiserror::Error;

/// Errors emitted when locating or executing external CLI binaries.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CommandError {
    #[error("Could not find '{name}' executable. Searched: {}", searched_paths.join(", "))]
    BinaryNotFound {
        name: String,
        searched_paths: Vec<String>,
    },

    #[error("{}", format_failed(command, *exit_code, stderr))]
    Failed {
        command: String,
        exit_code: i32,
        stderr: String,
    },

    #[error("Command '{command}' timed out after {seconds}s.")]
    TimedOut { command: String, seconds: u64 },

    #[error("Command '{command}' was cancelled.")]
    Cancelled { command: String },

    #[error("Failed to launch '{command}': {underlying}")]
    LaunchFailed {
        command: String,
        underlying: String,
    },

    #[error("Invalid command output: {detail}")]
    InvalidOutput { detail: String },
}

fn format_failed(command: &str, exit_code: i32, stderr: &str) -> String {
    let trimmed = stderr.trim();
    if trimmed.is_empty() {
        format!("Command '{command}' failed with exit code {exit_code}.")
    } else {
        format!("Command '{command}' failed (exit {exit_code}): {trimmed}")
    }
}
