//! Read-only WebView resources from the stable toolchain's installed rust-docs.
use nsh_core::web_resource::{WebResource, WebResourceRequest};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{LazyLock, OnceLock, mpsc},
    thread,
};

pub const ORIGIN: &str = "rustdoc://local/";

// Rustdoc uses local scripts for search and inline code for fonts and redirects.
const POLICY: &str = r#"<meta http-equiv="Content-Security-Policy" content="default-src 'none'; base-uri 'none'; form-action rustdoc:; script-src rustdoc: 'unsafe-inline'; style-src rustdoc: 'unsafe-inline'; font-src rustdoc:; img-src rustdoc: data:; connect-src rustdoc:">"#;
const HTML: &str = "text/html; charset=utf-8";
const JS: &str = "text/javascript; charset=utf-8";
const INSTALL: &str =
    "未找到稳定版标准库文档，请运行 rustup component add rust-docs --toolchain stable。";

struct Manual {
    root: PathBuf,
    version: String,
}

fn parse_version(html: &str) -> Option<&str> {
    let version = html
        .split_once("data-rustdoc-version=\"")?
        .1
        .split_once('"')?
        .0
        .split_whitespace()
        .next()?;
    let mut parts = version.split('.');
    for _ in 0..3 {
        parts.next()?.parse::<u32>().ok()?;
    }
    parts.next().is_none().then_some(version)
}

fn manual() -> Result<&'static Manual, String> {
    static MANUAL: OnceLock<Manual> = OnceLock::new();
    if let Some(manual) = MANUAL.get() {
        return Ok(manual);
    }
    // Avoid pulling a toolchain or using a nightly override from the project.
    let output = Command::new("rustc")
        .args(["--print", "sysroot"])
        .env("RUSTUP_TOOLCHAIN", "stable")
        .env("RUSTUP_AUTO_INSTALL", "0")
        .output()
        .map_err(|e| format!("无法定位 Rust 稳定版工具链：{e}"))?;
    let sysroot = String::from_utf8(output.stdout).map_err(|_| INSTALL)?;
    if !output.status.success() || !Path::new(sysroot.trim()).is_absolute() {
        return Err(INSTALL.into());
    }
    let root = Path::new(sysroot.trim())
        .join("share/doc/rust/html")
        .canonicalize()
        .map_err(|_| INSTALL)?;
    let index = read(&root, "std/index.html").ok_or(INSTALL)?;
    let version = std::str::from_utf8(&index)
        .ok()
        .and_then(parse_version)
        .ok_or("无法识别本机标准库文档的稳定版本。")?
        .to_owned();
    Ok(MANUAL.get_or_init(|| Manual { root, version }))
}

pub fn version() -> Result<String, String> {
    Ok(manual()?.version.clone())
}

fn mime(path: &str) -> Option<&'static str> {
    // Reject encoded paths, parent traversal, drive prefixes and alternate separators.
    if path.split('/').any(|s| {
        matches!(s, "" | "." | "..")
            || !s
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-!".contains(&b))
    }) {
        return None;
    }
    let (dir, _) = path.split_once('/').unwrap_or(("", path));
    let file = path.rsplit('/').next()?;
    let extension = file.rsplit_once('.')?.1;
    match (dir, extension) {
        ("std" | "core" | "alloc" | "proc_macro" | "std_detect" | "test" | "src", "html") => {
            Some(HTML)
        }
        ("std" | "core" | "alloc" | "proc_macro" | "std_detect" | "test", "js")
            if file.starts_with("sidebar-items") =>
        {
            Some(JS)
        }
        ("search.index" | "trait.impl" | "type.impl" | "static.files", "js") => Some(JS),
        ("static.files", "css") => Some("text/css"),
        ("static.files", "woff2") => Some("font/woff2"),
        ("static.files", "svg") => Some("image/svg+xml"),
        ("static.files", "png") => Some("image/png"),
        ("", "js") if file.starts_with("crates") || file.starts_with("src-files") => Some(JS),
        ("", "html") if matches!(file, "settings.html" | "help.html") => Some(HTML),
        _ => None,
    }
}

pub fn page_path(url: &str) -> Option<&str> {
    let path = url.strip_prefix(ORIGIN)?;
    let file = path.split(['?', '#']).next()?;
    (mime(file) == Some(HTML)).then_some(path)
}

fn read(root: &Path, path: &str) -> Option<Vec<u8>> {
    let file = root.join(path);
    // Both root and requested path must name the real file, never a symlink
    // to another part of the toolchain or to a file outside it.
    if !file.starts_with(root) || file.canonicalize().ok()? != file {
        return None;
    }
    let metadata = file.metadata().ok()?;
    if !metadata.is_file() || metadata.len() > 16 * 1024 * 1024 {
        return None;
    }
    fs::read(file).ok()
}

fn resource(root: &Path, url: &str) -> Option<WebResource> {
    let relative = url.strip_prefix(ORIGIN)?.split(['?', '#']).next()?;
    let mut path = relative.to_owned();
    if path.ends_with('/') {
        path.push_str("index.html");
    }
    let kind = mime(&path)?;
    let mut bytes = read(root, &path)?;
    if kind == HTML {
        let mut html = String::from_utf8(bytes).ok()?;
        if path.starts_with("std/") {
            html = super::translation::localize(&html);
        }
        let head = html.find("<head>")? + "<head>".len();
        html.insert_str(head, POLICY);
        bytes = html.into_bytes();
    } else if kind == JS
        && [
            "static.files/storage-",
            "static.files/main-",
            "static.files/search-",
        ]
        .iter()
        .any(|prefix| path.starts_with(prefix))
    {
        bytes = super::translation::controls(String::from_utf8(bytes).ok()?).into_bytes();
    }
    Some(WebResource::new(kind, bytes))
}

/// NSH calls this on the UI thread. Bound the queue and the number of workers.
/// NSH fails dropped requests automatically, including when the queue is full.
pub fn serve(request: WebResourceRequest) {
    static QUEUE: LazyLock<mpsc::SyncSender<WebResourceRequest>> = LazyLock::new(|| {
        let (sender, receiver) = mpsc::sync_channel::<WebResourceRequest>(128);
        let _ = thread::Builder::new()
            .name("rustdoc".into())
            .spawn(move || {
                for request in receiver {
                    if request.is_cancelled() {
                        continue;
                    }
                    match manual()
                        .ok()
                        .and_then(|docs| resource(&docs.root, request.url()))
                    {
                        Some(response) => request.respond(response),
                        None => request.fail(),
                    }
                }
            });
        sender
    });
    if request.method() != "GET" || !request.url().starts_with(ORIGIN) {
        return request.fail();
    }
    let _ = QUEUE.try_send(request);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_comes_from_the_installed_documentation() {
        assert_eq!(
            parse_version(r#"<meta data-rustdoc-version="1.100.1 (abcdef 2026-11-25)">"#),
            Some("1.100.1")
        );
        assert_eq!(
            parse_version(r#"<meta data-rustdoc-version="1.101.0-nightly">"#),
            None
        );
        assert_eq!(parse_version("<title>std</title>"), None);
    }

    #[test]
    fn quick_reference_links_resolve_in_the_target_rustdoc() {
        let Ok(docs) = manual() else { return };
        if docs.version != "1.100.1" {
            return;
        }
        for item in crate::data::std_api::APIS {
            let (path, anchor) = item.href.split_once('#').unwrap_or((item.href, ""));
            let file = format!("std/{path}");
            assert_eq!(mime(&file), Some(HTML));
            let html = String::from_utf8(read(&docs.root, &file).unwrap()).unwrap();
            if !anchor.is_empty() {
                assert!(html.contains(&format!(r#"id="{anchor}""#)), "{}", item.path);
            }
        }
        let page = resource(&docs.root, &format!("{ORIGIN}std/vec/struct.Vec.html")).unwrap();
        let html = std::str::from_utf8(&page.bytes).unwrap();
        assert!(html.contains("按索引从小到大的顺序依次调用"));
        assert!(html.contains(r#"id="method.from_fn""#));
    }

    #[test]
    fn permits_rustdoc_resources_only() {
        for path in [
            "std/macro.vec!.html",
            "std/vec/struct.Vec.html",
            "src/alloc/vec/mod.rs.html",
            "static.files/rustdoc-abc.css",
            "search.index/name/a.js",
            "trait.impl/core/trait.Clone.js",
            "crates1.100.1.js",
            "src-files1.100.1.js",
            "std/vec/sidebar-items1.100.1.js",
        ] {
            assert!(mime(path).is_some(), "{path}");
        }
        for path in [
            "/std/index.html",
            "std/../secret.html",
            "std/%2e%2e/index.html",
            "std//index.html",
            "std/..\\secret.html",
            "book/index.html",
            "std/code.js",
            "static.files/key.txt",
        ] {
            assert!(mime(path).is_none(), "{path}");
        }
    }

    #[test]
    fn rejects_requests_that_are_not_read_only() {
        let (request, _cancel) =
            WebResourceRequest::new("rustdoc://local/std/index.html", "POST", |result| {
                assert!(result.is_none())
            });
        serve(request);
    }

    #[test]
    fn links_and_search_preserve_the_resource_scope() {
        assert_eq!(
            page_path("rustdoc://local/src/core/lib.rs.html#10"),
            Some("src/core/lib.rs.html#10")
        );
        assert_eq!(page_path("rustdoc://local/static.files/search.js"), None);
        assert_eq!(page_path("rustdoc://local/std/../private.html"), None);
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        fs::create_dir(root.join("core")).unwrap();
        fs::write(
            root.join("core/index.html"),
            "<html><head></head><body>core</body></html>",
        )
        .unwrap();
        let doc = resource(&root, "rustdoc://local/core/?search=Vec#method.push").unwrap();
        assert!(std::str::from_utf8(&doc.bytes).unwrap().contains(POLICY));
        assert!(resource(&root, "https://local/core/").is_none());
        assert!(resource(&root, "rustdoc://other/core/").is_none());
        #[cfg(unix)]
        {
            let outside = tempfile::tempdir().unwrap();
            let secret = outside.path().join("secret.html");
            fs::write(&secret, "<html><head></head><body>private</body></html>").unwrap();
            std::os::unix::fs::symlink(secret, root.join("core/link.html")).unwrap();
            assert!(resource(&root, "rustdoc://local/core/link.html").is_none());
        }
    }
}
