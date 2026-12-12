//! Local Rust jobs. Only sandboxed commands may receive editor contents.
#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
use macos as isolation;
#[cfg(not(target_os = "macos"))]
mod isolation {
    use super::*;
    use std::path::Path;
    const UNAVAILABLE: &str = "当前平台未提供只读沙箱，已禁用本地编译、运行与格式化。";
    pub fn tool(_: &Path, _: bool, _: Instant, _: &AtomicBool) -> Result<Command, String> {
        Err(UNAVAILABLE.into())
    }
    pub fn program(_: &Path) -> Result<Command, String> {
        Err(UNAVAILABLE.into())
    }
}

use std::{
    env, fs,
    io::{self, Read},
    process::{Child, Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, RecvTimeoutError, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};
use tempfile::TempDir;

const OUTPUT_LIMIT: usize = 64 * 1024;
const POLL: Duration = Duration::from_millis(15);
const STOPPED: &str = "已停止运行。";

#[derive(Debug)]
pub struct Output {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

// This is only for toolchain discovery, never compilation or user code.
fn metadata(
    tool: &str,
    args: &[&str],
    deadline: Instant,
    cancelled: &AtomicBool,
) -> Result<String, String> {
    let mut command = Command::new(tool);
    command
        .args(args)
        .env_clear()
        .env("RUSTUP_AUTO_INSTALL", "0");
    for key in [
        "PATH",
        "HOME",
        "RUSTUP_HOME",
        "CARGO_HOME",
        "RUSTUP_TOOLCHAIN",
        "DEVELOPER_DIR",
        "SYSTEMROOT",
        "USERPROFILE",
    ] {
        if let Some(value) = env::var_os(key) {
            command.env(key, value);
        }
    }
    let output = run(
        &mut command,
        deadline.min(Instant::now() + Duration::from_secs(5)),
        cancelled,
        OUTPUT_LIMIT,
    )?;
    if !output.success || output.stdout.trim().is_empty() {
        return Err(format!("无法读取 {tool} 工具链信息：{}", output.stderr));
    }
    Ok(output.stdout)
}

pub fn rust_version() -> Result<String, String> {
    metadata(
        "rustc",
        &["--version"],
        Instant::now() + Duration::from_secs(5),
        &AtomicBool::new(false),
    )?
    .split_whitespace()
    .nth(1)
    .map(str::to_owned)
    .ok_or_else(|| "无法读取 rustc 版本。".into())
}

fn source_dir(source: &str, edition: &str) -> Result<TempDir, String> {
    if source.len() > 256 * 1024 {
        return Err("单文件源码不能超过 256 KiB。".into());
    }
    if source.trim().is_empty() {
        return Err("请先输入 Rust 代码。".into());
    }
    if !matches!(edition, "2015" | "2018" | "2021" | "2024") {
        return Err("不支持此 Rust 版本。".into());
    }
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(fs::Permissions::from_mode(0o700));
    }
    let dir = builder
        .prefix("rust-lab-")
        .tempdir()
        .map_err(|e| format!("无法创建临时目录：{e}"))?;
    fs::write(dir.path().join("main.rs"), source).map_err(|e| format!("无法写入 main.rs：{e}"))?;
    Ok(dir)
}

pub fn format(source: &str, edition: &str) -> Result<String, String> {
    let dir = source_dir(source, edition)?;
    let deadline = Instant::now() + Duration::from_secs(10);
    let cancelled = AtomicBool::new(false);
    let work = dir.path().canonicalize().map_err(|e| e.to_string())?;
    // A fixed config prevents rustfmt from probing the user's home and parent directories.
    fs::write(work.join("rustfmt.toml"), "").map_err(|e| format!("无法设置格式化选项：{e}"))?;
    let mut formatter = isolation::tool(&work, false, deadline, &cancelled)?;
    // No in-place edits, even if a snippet references other source files.
    formatter.args([
        "--edition",
        edition,
        "--config-path",
        "rustfmt.toml",
        "--config",
        "skip_children=true",
        "--quiet",
        "--emit",
        "stdout",
        "main.rs",
    ]);
    let output = run(&mut formatter, deadline, &cancelled, 512 * 1024)?;
    if !output.success {
        return Err(output.stderr);
    }
    Ok(output.stdout)
}

pub fn execute(
    source: &str,
    edition: &str,
    release: bool,
    cancelled: &AtomicBool,
) -> Result<Output, String> {
    if cancelled.load(Ordering::Relaxed) {
        return Err(STOPPED.into());
    }
    let dir = source_dir(source, edition)?;
    let work = dir.path().canonicalize().map_err(|e| e.to_string())?;
    // Discovery, compilation and execution share one deadline.
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut compiler = isolation::tool(&work, true, deadline, cancelled)?;
    compiler.args([
        "--edition",
        edition,
        "--color",
        "never",
        "main.rs",
        "-o",
        "playground",
    ]);
    if release {
        compiler.arg("-O");
    }

    let mut output = run(&mut compiler, deadline, cancelled, OUTPUT_LIMIT)?;
    if output.success {
        let remaining = OUTPUT_LIMIT.saturating_sub(output.stdout.len() + output.stderr.len());
        let program = run(
            &mut isolation::program(&work)?,
            deadline,
            cancelled,
            remaining,
        )?;
        output.success = program.success;
        output.stdout.push_str(&program.stdout);
        output.stderr.push_str(&program.stderr);
    }
    Ok(output)
}

// Use two readers so a full stderr pipe cannot block a program writing to stdout.
type Chunk = (bool, io::Result<Vec<u8>>);

fn pipe(mut stream: impl Read + Send + 'static, stderr: bool, sender: SyncSender<Chunk>) {
    thread::spawn(move || {
        let mut buffer = [0u8; 8192];
        loop {
            let chunk = match stream.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => Ok(buffer[..n].to_vec()),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                Err(e) => Err(e),
            };
            let failed = chunk.is_err();
            if sender.send((stderr, chunk)).is_err() || failed {
                break;
            }
        }
    });
}

fn stop(child: &mut Child) {
    // This process has its own group, so stopping it also stops its linker or subprocesses.
    #[cfg(target_os = "macos")]
    {
        // SAFETY: the unreaped child is the process group leader (process_group(0)).
        unsafe { libc::killpg(child.id() as libc::pid_t, libc::SIGKILL) };
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = Command::new("/bin/kill")
        .args(["-KILL", &format!("-{}", child.id())])
        .stderr(Stdio::null())
        .status();
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("taskkill")
            .creation_flags(0x08000000)
            .args(["/F", "/T", "/PID", &child.id().to_string()])
            .output();
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn run(
    command: &mut Command,
    deadline: Instant,
    cancelled: &AtomicBool,
    limit: usize,
) -> Result<Output, String> {
    if cancelled.load(Ordering::Relaxed) {
        return Err(STOPPED.into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    }
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            format!(
                "无法启动 {}，请检查 Rust 工具链和 PATH：{e}",
                command.get_program().to_string_lossy()
            )
        })?;
    let (tx, rx) = mpsc::sync_channel(4);
    pipe(child.stdout.take().unwrap(), false, tx.clone());
    pipe(child.stderr.take().unwrap(), true, tx);
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let success = loop {
        #[cfg(target_os = "macos")]
        if macos::over_budget(child.id()) {
            stop(&mut child);
            stderr.extend_from_slice("\n内存或线程数超限，已停止。".as_bytes());
            break false;
        }
        if cancelled.load(Ordering::Relaxed) {
            stop(&mut child);
            return Err(STOPPED.into());
        }
        if Instant::now() >= deadline {
            stop(&mut child);
            stderr.extend_from_slice("\n执行超时，已停止。".as_bytes());
            break false;
        }
        match rx.recv_timeout(POLL) {
            Ok((is_err, Ok(bytes))) => {
                let room = limit - stdout.len() - stderr.len();
                let stream = if is_err { &mut stderr } else { &mut stdout };
                stream.extend_from_slice(&bytes[..bytes.len().min(room)]);
                if bytes.len() > room {
                    stop(&mut child);
                    stderr.extend_from_slice("\n输出过长，已截断并停止运行。".as_bytes());
                    break false;
                }
            }
            Err(RecvTimeoutError::Timeout) => continue,
            Err(RecvTimeoutError::Disconnected) => match child.try_wait() {
                Ok(Some(status)) => {
                    if !status.success() && stderr.is_empty() {
                        stderr.extend_from_slice(format!("进程异常退出（{status}）。").as_bytes());
                    }
                    break status.success();
                }
                Ok(None) => thread::sleep(POLL),
                Err(e) => {
                    stop(&mut child);
                    return Err(format!("无法获取运行状态：{e}"));
                }
            },
            Ok((_, Err(e))) => {
                stop(&mut child);
                return Err(format!("读取输出失败：{e}"));
            }
        }
    };
    if !success && stderr.starts_with(b"sandbox-exec:") {
        return Err(format!(
            "无法启用只读沙箱，已拒绝执行。\n{}",
            String::from_utf8_lossy(&stderr)
        ));
    }
    Ok(Output {
        success,
        stdout: String::from_utf8_lossy(&stdout).into_owned(),
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    static ACTIVE: AtomicBool = AtomicBool::new(false);

    #[test]
    fn validates_before_starting_the_toolchain() {
        assert!(format(" \n", "2024").unwrap_err().contains("输入"));
        assert!(
            execute("fn main() {}", "2099", false, &ACTIVE)
                .unwrap_err()
                .contains("版本")
        );
        assert_eq!(
            execute("", "2024", false, &AtomicBool::new(true)).unwrap_err(),
            STOPPED
        );
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn unsupported_platforms_never_run_unconfined() {
        let code = "fn main() {}";
        assert!(
            execute(code, "2024", false, &ACTIVE)
                .unwrap_err()
                .contains("只读沙箱")
        );
        assert!(format(code, "2024").unwrap_err().contains("只读沙箱"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn reads_version_and_formats_only_main() {
        assert!(rust_version().unwrap().starts_with("1."));
        let src = r#"#[path = "not-in-this-project.rs"] mod other;fn main(){println!("hi");}"#;
        let formatted = format(src, "2024").unwrap();
        assert!(formatted.contains("    println!(\"hi\");"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn runs_both_profiles_and_separates_the_streams() {
        for release in [false, true] {
            let output = execute(
                r#"fn main() { print!("{}", cfg!(debug_assertions)); eprint!("提示"); }"#,
                "2021",
                release,
                &ACTIVE,
            )
            .unwrap();
            assert!(output.success, "{}", output.stderr);
            assert_eq!(output.stdout, (!release).to_string());
            assert_eq!(output.stderr, "提示");
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn reports_compile_and_runtime_errors() {
        let compile = execute("fn main() { unknown(); }", "2024", false, &ACTIVE).unwrap();
        assert!(!compile.success && compile.stderr.contains("main.rs"));
        let runtime = execute(
            "fn main() { std::process::exit(9); }",
            "2024",
            false,
            &ACTIVE,
        )
        .unwrap();
        assert!(!runtime.success && runtime.stderr.contains('9'));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn bounds_combined_output() {
        let output = execute(
            r#"fn main() { eprint!("{}", "x".repeat(40_000)); print!("{}", "y".repeat(40_000)); }"#,
            "2024",
            false,
            &ACTIVE,
        )
        .unwrap();
        assert!(!output.success && output.stderr.contains("截断"));
        assert_eq!(
            output.stdout.len() + output.stderr.split('\n').next().unwrap().len(),
            OUTPUT_LIMIT
        );
    }

    #[cfg(unix)]
    #[test]
    fn stops_silent_processes_on_timeout_and_cancellation() {
        let deadline = Instant::now() + Duration::from_millis(50);
        let output = run(
            Command::new("/bin/sleep").arg("5"),
            deadline,
            &ACTIVE,
            OUTPUT_LIMIT,
        )
        .unwrap();
        assert!(!output.success && output.stderr.contains("超时"));
        let cancelled = AtomicBool::new(false);
        thread::scope(|scope| {
            scope.spawn(|| {
                thread::sleep(Duration::from_millis(50));
                cancelled.store(true, Ordering::Relaxed);
            });
            let deadline = Instant::now() + Duration::from_secs(2);
            assert_eq!(
                run(
                    Command::new("/bin/sleep").arg("5"),
                    deadline,
                    &cancelled,
                    OUTPUT_LIMIT
                )
                .unwrap_err(),
                STOPPED
            );
        });
    }
}
