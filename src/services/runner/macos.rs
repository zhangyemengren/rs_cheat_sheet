//! Seatbelt profiles for the three processes that receive user input.
//! Each starts from deny-default. Pass paths as data, never as profile syntax.
use super::metadata;
use std::{
    ffi::OsString,
    io,
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::AtomicBool,
    time::Instant,
};

const SANDBOX: &str = "/usr/bin/sandbox-exec";

// dyld needs the root vnode at launch. No home directory, host environment,
// arbitrary libraries, network, process-fork or writes are granted to snippets.
const RUN: &str = r#"
(version 1)
(deny default)
(allow process-exec file-map-executable (literal (param "EXE")))
(allow file-read-data (literal "/"))
(allow file-read* (literal (param "WORK")) (literal (param "SOURCE")) (literal (param "EXE")))
(allow sysctl-read (sysctl-name "hw.pagesize") (sysctl-name "hw.pagesize_compat")
    (sysctl-name "hw.ncpu") (sysctl-name "hw.activecpu"))
"#;

// include! and #[path] run in the compiler, before the program is launched.
// Only rustc needs scratch space and permission to start the system linker.
// Invoke ld directly, without running a shell, xcrun or clang on user input.
const TOOL: &str = r#"
(version 1)
(deny default)
(allow sysctl-read)
(allow file-read-data (literal "/"))
(allow process-exec (literal (param "EXE")))
(allow file-read* file-map-executable
    (literal (param "EXE")) (subpath (param "RUSTLIB"))
    (subpath (param "WORK")) (subpath "/usr/lib")
    (literal "/dev/null"))
"#;

const LINK: &str = r#"
(allow process-fork)
(allow process-exec (literal (param "LD")))
(allow file-read* file-map-executable
    (literal (param "LD")) (subpath (param "LDLIB")) (subpath (param "SDK")))
(allow file-write* (subpath (param "WORK")))
"#;

fn parameter(command: &mut Command, name: &str, path: &Path) {
    let mut arg = OsString::from(name);
    arg.push("=");
    arg.push(path);
    command.arg("-D").arg(arg);
}

fn sandbox(work: &Path, executable: &Path, compiling: bool) -> Result<Command, String> {
    if !Path::new(SANDBOX).is_file() {
        return Err("未找到 macOS 沙箱，已拒绝执行。".into());
    }
    let mut command = Command::new(SANDBOX);
    command.env_clear().current_dir(work);
    parameter(&mut command, "WORK", work);
    parameter(&mut command, "EXE", executable);
    apply_limits(&mut command, compiling)?;
    Ok(command)
}

pub fn program(work: &Path) -> Result<Command, String> {
    let exe = work.join("playground");
    let mut command = sandbox(work, &exe, false)?;
    parameter(&mut command, "SOURCE", &work.join("main.rs"));
    command.arg("-p").arg(RUN).arg(exe);
    Ok(command)
}

fn resolve(path: &Path) -> Result<PathBuf, String> {
    path.canonicalize()
        .map_err(|e| format!("无法定位工具链 {}：{e}", path.display()))
}

pub fn tool(
    work: &Path,
    compile: bool,
    deadline: Instant,
    cancelled: &AtomicBool,
) -> Result<Command, String> {
    // Ask trusted tools for their installation paths without passing them
    // source, paths from snippets or project-controlled flags.
    let root = metadata("rustc", &["--print", "sysroot"], deadline, cancelled)?;
    let root = resolve(Path::new(root.trim()))?;
    let exe = resolve(&root.join(if compile { "bin/rustc" } else { "bin/rustfmt" }))?;
    let mut command = sandbox(work, &exe, compile)?;
    parameter(&mut command, "RUSTLIB", &root.join("lib"));
    if compile {
        let xcrun = |args: &[&str]| {
            let path = metadata("/usr/bin/xcrun", args, deadline, cancelled)?;
            resolve(Path::new(path.trim()))
        };
        let ld = xcrun(&["--sdk", "macosx", "--find", "ld"])?;
        let sdk = xcrun(&["--sdk", "macosx", "--show-sdk-path"])?;
        let usr = ld
            .parent()
            .and_then(Path::parent)
            .ok_or("无法定位链接器目录")?;
        parameter(&mut command, "LD", &ld);
        parameter(&mut command, "LDLIB", &usr.join("lib"));
        parameter(&mut command, "SDK", &sdk);
        let mut linker = OsString::from("linker=");
        linker.push(ld);
        command
            .env("SDKROOT", sdk)
            .env("TMPDIR", work)
            .arg("-p")
            .arg(format!("{TOOL}{LINK}"))
            .arg(exe)
            .args(["-C", "linker-flavor=ld", "-C"])
            .arg(linker)
            .args(["-C", "codegen-units=1"]);
    } else {
        command.arg("-p").arg(TOOL).arg(exe);
    }
    Ok(command)
}

fn apply_limits(command: &mut Command, compiling: bool) -> Result<(), String> {
    // Mark inherited descriptors close-on-exec. A pre-opened file or socket
    // must not give the snippet capabilities outside its filesystem policy.
    // SAFETY: sysconf has no pointer parameters and runs before fork.
    let max_fd = unsafe { libc::sysconf(libc::_SC_OPEN_MAX) };
    if max_fd < 3 || max_fd > i32::MAX as _ {
        return Err("无法确定文件描述符范围，已拒绝执行。".into());
    }
    let limits = [
        (libc::RLIMIT_CORE, 0),
        (libc::RLIMIT_CPU, 30),
        (
            libc::RLIMIT_FSIZE,
            if compiling { 32 * 1024 * 1024 } else { 0 },
        ),
    ];
    // SAFETY: between fork and exec use only async-signal-safe syscalls and
    // stack values. The standard streams are already pipes or /dev/null.
    unsafe {
        command.pre_exec(move || {
            for fd in 3..max_fd as i32 {
                if libc::fcntl(fd, libc::F_SETFD, libc::FD_CLOEXEC) < 0 {
                    let err = io::Error::last_os_error();
                    if err.raw_os_error() != Some(libc::EBADF) {
                        return Err(err);
                    }
                }
            }
            for (kind, bytes) in limits {
                let limit = libc::rlimit {
                    rlim_cur: bytes,
                    rlim_max: bytes,
                };
                if libc::setrlimit(kind, &limit) != 0 {
                    return Err(io::Error::last_os_error());
                }
            }
            Ok(())
        });
    }
    Ok(())
}

/// macOS does not enforce a portable hard address-space limit. Check resident
/// memory and thread count on each poll in addition to CPU and wall time.
pub fn over_budget(pid: u32) -> bool {
    let mut info = std::mem::MaybeUninit::<libc::proc_taskinfo>::uninit();
    let size = std::mem::size_of::<libc::proc_taskinfo>() as i32;
    // SAFETY: the buffer matches PROC_PIDTASKINFO and is read only when full.
    unsafe {
        let read = libc::proc_pidinfo(
            pid as i32,
            libc::PROC_PIDTASKINFO,
            0,
            info.as_mut_ptr().cast(),
            size,
        );
        if read != size {
            return false;
        }
        let info = info.assume_init();
        info.pti_resident_size > 512 * 1024 * 1024 || info.pti_threadnum > 128
    }
}

#[cfg(test)]
mod tests {
    use super::super::{execute, format};
    use std::{fs, sync::atomic::AtomicBool};

    static ACTIVE: AtomicBool = AtomicBool::new(false);

    #[test]
    fn snippets_can_read_their_source_but_cannot_change_files_or_open_other_resources() {
        let outside = tempfile::tempdir().unwrap();
        let file = outside.path().join("fixture");
        fs::write(&file, "original").unwrap();
        let local = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let source = r#"
use std::{fs, net::{TcpListener, TcpStream, UdpSocket}, process::Command};
fn main() {
    if std::env::args().len() > 1 { return; }
    let file = FIXTURE;
    let main = fs::read_to_string("main.rs").unwrap();
    assert!(main.contains("original"));
    assert!(fs::read_to_string(file).is_err());
    assert!(fs::write(file, "changed").is_err());
    assert!(fs::write("main.rs", "changed").is_err());
    assert!(fs::write("created", "").is_err());
    assert!(fs::create_dir("new").is_err());
    assert!(fs::rename("main.rs", "new.rs").is_err());
    assert!(fs::remove_file("main.rs").is_err());
    assert!(std::os::unix::fs::symlink(file, "link").is_err());
    assert_eq!(fs::read_to_string("main.rs").unwrap(), main);
    assert!(Command::new("/usr/bin/true").status().is_err());
    assert!(Command::new("./playground").arg("child").status().is_err());
    assert!(TcpStream::connect(LOOPBACK).is_err());
    assert!(TcpListener::bind("127.0.0.1:0").is_err());
    assert!(UdpSocket::bind("127.0.0.1:0").is_err());
    assert!(std::env::var_os("HOME").is_none());
    assert!(std::env::var_os("PATH").is_none());
    assert!(option_env!("HOME").is_none());
    assert!(option_env!("PATH").is_none());
    assert_eq!(std::thread::spawn(|| 6 * 7).join().unwrap(), 42);
    println!("original");
}"#
        .replace("FIXTURE", &format!("{file:?}"))
        .replace("LOOPBACK", &format!("\"{}\"", local.local_addr().unwrap()));
        let output = execute(&source, "2024", false, &ACTIVE).unwrap();
        assert_eq!(fs::read_to_string(file).unwrap(), "original");
        assert!(output.success, "{}", output.stderr);
        assert_eq!(output.stdout, "original\n");
    }

    #[test]
    fn compiler_and_formatter_cannot_access_an_external_module() {
        let outside = tempfile::tempdir().unwrap();
        let file = outside.path().join("external.rs");
        let original = "pub fn value()->usize { 1234 }";
        fs::write(&file, original).unwrap();
        let source = format!(
            r#"#[path = {file:?}] mod external;
fn main() {{ println!("{{}}", external::value()); }}"#
        );
        let formatted = format(&source, "2024").unwrap();
        assert!(formatted.contains("mod external;"));
        assert_eq!(fs::read_to_string(&file).unwrap(), original);
        for src in [
            source,
            format!(r#"fn main() {{ print!("{{}}", include_str!({file:?})); }}"#),
        ] {
            let output = execute(&src, "2024", false, &ACTIVE).unwrap();
            assert!(!output.success, "{output:?}");
            assert!(output.stderr.contains("external.rs"), "{output:?}");
            assert!(!output.stderr.contains(original));
        }
    }
}
