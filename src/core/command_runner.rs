use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use async_trait::async_trait;
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::sync::mpsc;
use tokio::task::AbortHandle;

use crate::core::error::CommandError;

/// Stream of output lines from a running subprocess.
/// Dropping this handle aborts the reader task and terminates the subprocess.
pub struct CommandStream {
    rx: mpsc::Receiver<Result<String, CommandError>>,
    abort_handle: Option<AbortHandle>,
}

impl CommandStream {
    pub fn from_parts(
        rx: mpsc::Receiver<Result<String, CommandError>>,
        abort_handle: Option<AbortHandle>,
    ) -> Self {
        Self { rx, abort_handle }
    }

    pub fn from_results(results: Vec<Result<String, CommandError>>) -> Self {
        let (tx, rx) = mpsc::channel(results.len().max(1));
        for item in results {
            let _ = tx.try_send(item);
        }
        Self {
            rx,
            abort_handle: None,
        }
    }

    pub async fn next(&mut self) -> Option<Result<String, CommandError>> {
        self.rx.recv().await
    }
}

impl Drop for CommandStream {
    fn drop(&mut self) {
        if let Some(handle) = self.abort_handle.take() {
            handle.abort();
        }
    }
}

/// Abstraction over external process execution so services can be tested with `MockRunner`.
#[async_trait]
pub trait CommandRunner: Send + Sync {
    async fn run(
        &self,
        executable: &Path,
        arguments: &[String],
        timeout: Option<Duration>,
    ) -> Result<String, CommandError>;

    fn stream(&self, executable: &Path, arguments: &[String]) -> CommandStream;
}

/// Runs subprocesses using `tokio::process::Command` without blocking the UI thread.
#[derive(Debug, Clone)]
pub struct ProcessRunner {
    environment: HashMap<String, String>,
}

impl ProcessRunner {
    const MAX_STDERR_BYTES: usize = 64 * 1024;

    pub fn new(environment: HashMap<String, String>) -> Self {
        Self { environment }
    }

    pub fn default_environment() -> HashMap<String, String> {
        let mut env = HashMap::new();
        env.insert(
            "PATH".to_string(),
            "/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin".to_string(),
        );
        if let Some(home) = dirs::home_dir() {
            env.insert("HOME".to_string(), home.to_string_lossy().into_owned());
        }
        let lang = std::env::var("LANG").unwrap_or_else(|_| "en_US.UTF-8".to_string());
        env.insert("LANG".to_string(), lang);
        if let Ok(user) = std::env::var("USER") {
            env.insert("USER".to_string(), user);
        }
        if let Ok(tmpdir) = std::env::var("TMPDIR") {
            env.insert("TMPDIR".to_string(), tmpdir);
        }
        env
    }

    fn format_command(executable: &Path, arguments: &[String]) -> String {
        let exe_name = executable
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_else(|| executable.to_str().unwrap_or("unknown"));
        let mut parts = Vec::with_capacity(arguments.len() + 1);
        parts.push(exe_name.to_string());
        parts.extend(arguments.iter().cloned());
        parts.join(" ")
    }

    fn extract_lines(buffer: &mut Vec<u8>) -> Vec<String> {
        let mut lines = Vec::new();
        let mut line_start = 0;

        for (index, &byte) in buffer.iter().enumerate() {
            if byte == b'\n' || byte == b'\r' {
                if index > line_start {
                    let line = String::from_utf8_lossy(&buffer[line_start..index]).into_owned();
                    if !line.is_empty() {
                        lines.push(line);
                    }
                }
                line_start = index + 1;
            }
        }

        if line_start > 0 {
            buffer.drain(0..line_start);
        }
        lines
    }

    fn append_capped_stderr(all: &mut Vec<u8>, chunk: &[u8]) {
        all.extend_from_slice(chunk);
        if all.len() > Self::MAX_STDERR_BYTES {
            let excess = all.len() - Self::MAX_STDERR_BYTES;
            all.drain(0..excess);
        }
    }
}

impl Default for ProcessRunner {
    fn default() -> Self {
        Self::new(Self::default_environment())
    }
}

#[async_trait]
impl CommandRunner for ProcessRunner {
    async fn run(
        &self,
        executable: &Path,
        arguments: &[String],
        timeout: Option<Duration>,
    ) -> Result<String, CommandError> {
        let command_description = Self::format_command(executable, arguments);
        let mut cmd = Command::new(executable);
        cmd.args(arguments)
            .env_clear()
            .envs(&self.environment)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        let mut child = cmd.spawn().map_err(|err| CommandError::LaunchFailed {
            command: command_description.clone(),
            underlying: err.to_string(),
        })?;

        let mut stdout = child.stdout.take();
        let mut stderr = child.stderr.take();

        let run_future = async {
            let stdout_fut = async {
                let mut buf = Vec::new();
                if let Some(ref mut out) = stdout {
                    let _ = out.read_to_end(&mut buf).await;
                }
                buf
            };
            let stderr_fut = async {
                let mut buf = Vec::new();
                if let Some(ref mut err) = stderr {
                    let _ = err.read_to_end(&mut buf).await;
                }
                buf
            };

            let (out_bytes, err_bytes, status_res) =
                tokio::join!(stdout_fut, stderr_fut, child.wait());
            (out_bytes, err_bytes, status_res)
        };

        let (out_bytes, err_bytes, status_res) = match timeout {
            Some(dur) if !dur.is_zero() => match tokio::time::timeout(dur, run_future).await {
                Ok(res) => res,
                Err(_) => {
                    tracing::warn!("Timing out command: {command_description}");
                    let _ = child.kill().await;
                    return Err(CommandError::TimedOut {
                        command: command_description,
                        seconds: dur.as_secs().max(1),
                    });
                }
            },
            _ => run_future.await,
        };

        let status = status_res.map_err(|err| CommandError::LaunchFailed {
            command: command_description.clone(),
            underlying: err.to_string(),
        })?;

        if status.success() {
            Ok(String::from_utf8_lossy(&out_bytes).into_owned())
        } else {
            Err(CommandError::Failed {
                command: command_description,
                exit_code: status.code().unwrap_or(-1),
                stderr: String::from_utf8_lossy(&err_bytes).into_owned(),
            })
        }
    }

    fn stream(&self, executable: &Path, arguments: &[String]) -> CommandStream {
        let command_description = Self::format_command(executable, arguments);
        let executable = executable.to_path_buf();
        let arguments = arguments.to_vec();
        let environment = self.environment.clone();

        let (tx, rx) = mpsc::channel(256);

        let handle = tokio::spawn(async move {
            let mut cmd = Command::new(&executable);
            cmd.args(&arguments)
                .env_clear()
                .envs(&environment)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .kill_on_drop(true);

            let mut child = match cmd.spawn() {
                Ok(child) => child,
                Err(err) => {
                    let _ = tx
                        .send(Err(CommandError::LaunchFailed {
                            command: command_description,
                            underlying: err.to_string(),
                        }))
                        .await;
                    return;
                }
            };

            let mut stdout = child.stdout.take();
            let mut stderr = child.stderr.take();

            let (chunk_tx, mut chunk_rx) = mpsc::channel::<(bool, Vec<u8>)>(128);

            let out_tx = chunk_tx.clone();
            let out_task = tokio::spawn(async move {
                if let Some(ref mut pipe) = stdout {
                    let mut buf = [0u8; 4096];
                    loop {
                        match pipe.read(&mut buf).await {
                            Ok(0) | Err(_) => break,
                            Ok(n) => {
                                if out_tx.send((true, buf[..n].to_vec())).await.is_err() {
                                    break;
                                }
                            }
                        }
                    }
                }
            });

            let err_tx = chunk_tx;
            let err_task = tokio::spawn(async move {
                if let Some(ref mut pipe) = stderr {
                    let mut buf = [0u8; 4096];
                    loop {
                        match pipe.read(&mut buf).await {
                            Ok(0) | Err(_) => break,
                            Ok(n) => {
                                if err_tx.send((false, buf[..n].to_vec())).await.is_err() {
                                    break;
                                }
                            }
                        }
                    }
                }
            });

            let mut stdout_buf = Vec::new();
            let mut stderr_buf = Vec::new();
            let mut stderr_all = Vec::new();

            while let Some((is_stdout, chunk)) = chunk_rx.recv().await {
                let lines = if is_stdout {
                    stdout_buf.extend_from_slice(&chunk);
                    Self::extract_lines(&mut stdout_buf)
                } else {
                    Self::append_capped_stderr(&mut stderr_all, &chunk);
                    stderr_buf.extend_from_slice(&chunk);
                    Self::extract_lines(&mut stderr_buf)
                };

                for line in lines {
                    if tx.send(Ok(line)).await.is_err() {
                        let _ = child.kill().await;
                        out_task.abort();
                        err_task.abort();
                        return;
                    }
                }
            }

            let _ = out_task.await;
            let _ = err_task.await;

            for tail_buf in [&mut stdout_buf, &mut stderr_buf] {
                if !tail_buf.is_empty() {
                    let tail = String::from_utf8_lossy(tail_buf)
                        .trim_matches(['\r', '\n'])
                        .to_string();
                    if !tail.is_empty() && tx.send(Ok(tail)).await.is_err() {
                        let _ = child.kill().await;
                        return;
                    }
                    tail_buf.clear();
                }
            }

            match child.wait().await {
                Ok(status) if status.success() => {}
                Ok(status) => {
                    let stderr_text = String::from_utf8_lossy(&stderr_all).into_owned();
                    let _ = tx
                        .send(Err(CommandError::Failed {
                            command: command_description,
                            exit_code: status.code().unwrap_or(-1),
                            stderr: stderr_text,
                        }))
                        .await;
                }
                Err(err) => {
                    let _ = tx
                        .send(Err(CommandError::LaunchFailed {
                            command: command_description,
                            underlying: err.to_string(),
                        }))
                        .await;
                }
            }
        });

        CommandStream::from_parts(rx, Some(handle.abort_handle()))
    }
}
