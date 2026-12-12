//! Runs the Rust application directly on the machine's native backend.

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn main() -> impl std::process::Termination {
    env_logger::init();
    // `cargo run` bypasses the NSH launcher. Load the same theme and window settings.
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../nsh.json")).expect("invalid nsh.json");
    let app_id = config["id"].as_str().expect("missing application ID");
    let theme = nsh_base::Theme::from_json(include_str!("../theme.json")).expect("invalid theme");
    let root = platform::Root::of::<nsh_app_rust_lab::App>()
        .tokens(theme.into_tokens())
        .app_id(app_id)
        .appearance(nsh_core::element::Appearance::System)
        .main_window_json(&config["window"].to_string())
        .capabilities_json(&config["capabilities"].to_string());
    platform::run_app(
        platform::AppSource::Rust(root),
        platform::AppOptions {
            title: config["name"].as_str().expect("missing name").to_owned(),
            app_id: app_id.to_owned(),
            ..Default::default()
        },
    )
}

#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
compile_error!("Run this binary on macOS, Windows or Linux.");
