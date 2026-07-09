use std::path::Path;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, Command};
use tokio::sync::oneshot;

const DEFAULT_TIMEOUT_SECS: u64 = 300;

pub struct ProcessGuard {
    cancel: Option<oneshot::Sender<()>>,
}

impl ProcessGuard {
    pub fn cancel(&mut self) {
        if let Some(tx) = self.cancel.take() {
            let _ = tx.send(());
        }
    }
}

fn cmd(program: &str) -> Command {
    let mut c = Command::new(program);
    c.stdout(Stdio::piped());
    c.stderr(Stdio::piped());
    c
}

async fn collect_output(child: &mut Child) -> Result<std::process::Output, String> {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    if let Some(mut out) = child.stdout.take() {
        let _ = out.read_to_end(&mut stdout).await;
    }
    if let Some(mut err) = child.stderr.take() {
        let _ = err.read_to_end(&mut stderr).await;
    }

    let status = child.wait().await.map_err(|e| format!("Process wait error: {e}"))?;

    Ok(std::process::Output {
        status,
        stdout,
        stderr,
    })
}

pub async fn run(
    program: &str,
    args: &[&str],
) -> Result<std::process::Output, String> {
    run_with_timeout(program, args, Duration::from_secs(DEFAULT_TIMEOUT_SECS)).await
}

pub async fn run_with_timeout(
    program: &str,
    args: &[&str],
    timeout: Duration,
) -> Result<std::process::Output, String> {
    let mut child = cmd(program)
        .args(args)
        .spawn()
        .map_err(|e| format!("Failed to spawn {program}: {e}"))?;

    let result = tokio::time::timeout(timeout, collect_output(&mut child)).await;

    match result {
        Ok(Ok(output)) => Ok(output),
        Ok(Err(e)) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            Err(format!("{program} I/O error: {e}"))
        }
        Err(_elapsed) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            Err(format!("{program} timed out after {}s", timeout.as_secs()))
        }
    }
}

pub async fn run_with_timeout_in(
    program: &str,
    args: &[&str],
    timeout: Duration,
    current_dir: &Path,
) -> Result<std::process::Output, String> {
    let mut child = cmd(program)
        .args(args)
        .current_dir(current_dir)
        .spawn()
        .map_err(|e| format!("Failed to spawn {program}: {e}"))?;

    let result = tokio::time::timeout(timeout, collect_output(&mut child)).await;

    match result {
        Ok(Ok(output)) => Ok(output),
        Ok(Err(e)) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            Err(format!("{program} I/O error: {e}"))
        }
        Err(_elapsed) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            Err(format!("{program} timed out after {}s", timeout.as_secs()))
        }
    }
}

pub fn spawn(program: &str, args: &[&str]) -> Result<ProcessGuard, String> {
    let mut child = cmd(program)
        .args(args)
        .spawn()
        .map_err(|e| format!("Failed to spawn {program}: {e}"))?;

    let (tx, mut rx) = oneshot::channel::<()>();

    tauri::async_runtime::spawn(async move {
        tokio::select! {
            _ = &mut rx => {
                let _ = child.kill().await;
                let _ = child.wait().await;
            }
            _ = child.wait() => {}
        }
    });

    Ok(ProcessGuard { cancel: Some(tx) })
}

pub async fn run_with_stdin(
    program: &str,
    args: &[&str],
    stdin: &str,
    timeout: Duration,
) -> Result<std::process::Output, String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to spawn {program}: {e}"))?;

    if let Some(mut child_stdin) = child.stdin.take() {
        use tokio::io::AsyncWriteExt;
        let _ = child_stdin.write_all(stdin.as_bytes()).await;
        drop(child_stdin);
    }

    let result = tokio::time::timeout(timeout, collect_output(&mut child)).await;

    match result {
        Ok(Ok(output)) => Ok(output),
        Ok(Err(e)) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            Err(format!("{program} I/O error: {e}"))
        }
        Err(_elapsed) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            Err(format!("{program} timed out after {}s", timeout.as_secs()))
        }
    }
}
