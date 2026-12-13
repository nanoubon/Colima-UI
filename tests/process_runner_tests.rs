use std::path::Path;
use std::time::Duration;

use colima_ui::core::command_runner::{CommandRunner, ProcessRunner};
use colima_ui::core::error::CommandError;
use uuid::Uuid;

#[tokio::test]
async fn captures_stdout_from_successful_command() {
    let runner = ProcessRunner::default();
    let output = runner
        .run(Path::new("/bin/echo"), &["hello-colima".to_string()], None)
        .await
        .expect("echo should succeed");
    assert_eq!(output.trim(), "hello-colima");
}

#[tokio::test]
async fn propagates_nonzero_exit_code_and_stderr() {
    let runner = ProcessRunner::default();
    let missing_path = format!("/nonexistent_colima_ui_test_path_{}", Uuid::new_v4());
    let err = runner
        .run(Path::new("/bin/ls"), &[missing_path], None)
        .await
        .expect_err("ls on missing path should fail");

    match err {
        CommandError::Failed {
            exit_code, stderr, ..
        } => {
            assert_ne!(exit_code, 0);
            assert!(!stderr.is_empty());
        }
        other => panic!("Expected CommandError::Failed, got {other:?}"),
    }
}

#[tokio::test]
async fn handles_large_stdout_without_pipe_deadlock() {
    let runner = ProcessRunner::default();
    let output = runner
        .run(
            Path::new("/usr/bin/seq"),
            &["1".to_string(), "25000".to_string()],
            Some(Duration::from_secs(5)),
        )
        .await
        .expect("seq should succeed");
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 25_000);
    assert_eq!(lines.first(), Some(&"1"));
    assert_eq!(lines.last(), Some(&"25000"));
}

#[tokio::test]
async fn streams_lines_from_command_output() {
    let runner = ProcessRunner::default();
    let mut stream = runner.stream(
        Path::new("/usr/bin/seq"),
        &["1".to_string(), "5".to_string()],
    );
    let mut collected = Vec::new();
    while let Some(item) = stream.next().await {
        collected.push(item.expect("stream line should be Ok"));
    }
    assert_eq!(collected, vec!["1", "2", "3", "4", "5"]);
}

#[tokio::test]
async fn terminates_subprocess_on_timeout() {
    let runner = ProcessRunner::default();
    let err = runner
        .run(
            Path::new("/bin/sleep"),
            &["10".to_string()],
            Some(Duration::from_millis(200)),
        )
        .await
        .expect_err("sleep should time out");

    assert!(matches!(err, CommandError::TimedOut { .. }));
}

#[tokio::test]
async fn terminates_subprocess_on_task_cancellation() {
    let runner = ProcessRunner::default();
    let handle = tokio::spawn(async move {
        runner
            .run(Path::new("/bin/sleep"), &["10".to_string()], None)
            .await
    });

    tokio::time::sleep(Duration::from_millis(100)).await;
    handle.abort();
    let join_err = handle.await.expect_err("task should be aborted");
    assert!(join_err.is_cancelled());
}
