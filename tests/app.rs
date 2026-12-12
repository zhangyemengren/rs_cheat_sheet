//! Drive the real Rust window with an isolated store and no external network.

use nsh_app_rust_lab::App;
use nsh_core::{
    element::Root,
    platform::{ColorScheme, Idiom, Os},
    prelude::{Size, px},
};
use nsh_engine::EngineConfig;
use nsh_testing::{Headless, MemoryStorage, StubNetwork, StubResponse, WAIT};
use std::sync::Arc;

fn desktop(storage: Arc<MemoryStorage>, network: Arc<StubNetwork>) -> Headless {
    let manifest: serde_json::Value = serde_json::from_str(include_str!("../nsh.json")).unwrap();
    let theme = nsh_base::Theme::from_json(include_str!("../theme.json")).unwrap();
    let root = Root::of::<App>()
        .tokens(theme.into_tokens())
        .main_window_json(&manifest["window"].to_string())
        .capabilities_json(&manifest["capabilities"].to_string());
    let mut config = EngineConfig::new(root);
    config.viewport = Size::new(px(1160.), px(772.));
    config.environment.os = Os::MacOs;
    config.environment.idiom = Idiom::Desktop;
    config.storage = Some(storage);
    config.network = Some(network);
    let mut app = Headless::start(config).expect("start Rust Lab");
    app.wait_for("id:page-menu").expect("show main window");
    app
}

fn launch() -> Headless {
    desktop(MemoryStorage::new([]), Arc::default())
}

#[test]
fn opens_full_rustdoc_and_finds_std_apis() -> Result<(), String> {
    let mut app = launch();
    app.press("id:page-menu")?;
    app.press("标准库中文文档")?;
    app.wait_for("Rust 标准库")?;
    app.wait_for("id:std-rustdoc")?;
    app.press("API 速查")?;
    app.wait_for("text:std::vec::Vec::push")?;
    app.type_text("id:search", "Vec::from_fn")?;
    app.wait_for("text:std::vec::Vec::from_fn")?;
    app.press("查看中文 API 文档")?;
    app.wait_for("id:std-rustdoc")?;
    app.press("API 速查")?;
    assert_eq!(app.screen().input_text("id:search")?, Some("Vec::from_fn"));
    app.clear("id:search")?;
    app.type_text("id:search", "missing-api")?;
    app.wait_for("没有匹配的内容")?;
    app.press("在全部文档中搜索")?;
    app.wait_for("id:std-rustdoc")?;
    app.press("API 速查")?;
    app.press("清空搜索")?;
    app.press_key("escape")?;
    app.wait_for("Rust 标准库")
}

#[test]
fn release_filter_and_offline_sync_keep_bundled_entries() -> Result<(), String> {
    let mut app = launch();
    app.press("id:page-menu")?;
    app.press("更新日志")?;
    app.type_text("id:search", "1.99.1")?;
    assert!(app.shows("Rust 1.99.1"));
    assert!(!app.shows("Rust 1.100.1"));
    app.press("同步更新")?;
    app.wait_for("同步失败，仍可查看本地记录")?;
    app.clear("id:search")?;
    app.wait_for("修复迭代器类型推断")?;
    app.type_text("id:search", "1.99.1")?;
    app.press("id:page-menu")?;
    app.press("标准库中文文档")?;
    app.press("id:page-menu")?;
    app.press("更新日志")?;
    assert_eq!(app.screen().input_text("id:search")?, Some("1.99.1"));
    Ok(())
}

#[test]
fn release_sync_persists_and_restores_without_overwriting_chinese_summaries() -> Result<(), String>
{
    let mut response = StubResponse::default();
    response.status = 200;
    response.body = br#"[
        {"tag_name":"2.0.0","published_at":"2030-02-01T00:00:00Z","body":"- Sample change"},
        {"tag_name":"1.100.1","published_at":"2026-11-28T00:00:00Z","body":"- English title"}
    ]"#
    .to_vec();
    let network = Arc::new(StubNetwork::new([(
        "GET https://api.github.com/repos/rust-lang/rust/releases*".into(),
        response,
    )]));
    let storage = MemoryStorage::new([]);
    let mut app = desktop(storage.clone(), network.clone());
    app.press_key("mod+2")?;
    app.press("同步更新")?;
    app.wait_for("新增 1 个版本")?;
    assert!(app.shows("Rust 2.0.0"));
    assert!(app.shows("Sample change"));
    assert_eq!(network.requests().len(), 1);
    app.wait_until("save release cache", WAIT, |_| {
        storage.entries().contains_key("rust-releases")
    })?;
    drop(app);

    let offline = Arc::new(StubNetwork::default());
    let mut reopened = desktop(storage, offline.clone());
    reopened.press("id:page-menu")?;
    reopened.press("更新日志")?;
    reopened.wait_for("Sample change")?;
    assert!(reopened.shows("修复迭代器类型推断"));
    assert!(!reopened.shows("English title"));
    assert!(offline.requests().is_empty());
    Ok(())
}

#[test]
fn std_examples_keep_separate_drafts_and_the_search_query() -> Result<(), String> {
    let mut app = launch();
    app.press_key("mod+3")?;
    app.press("API 速查")?;
    app.type_text("id:search", "Vec::push")?;
    app.press("在 Playground 中打开")?;
    app.wait_for("控制台")?;
    assert!(app.shows("    scores.push(95);") || app.shows("scores.push(95);"));
    app.press("id:page-menu")?;
    app.press("标准库中文文档")?;
    assert_eq!(app.screen().input_text("id:search")?, Some("Vec::push"));
    app.clear("id:search")?;
    app.type_text("id:search", "HashMap::entry")?;
    app.press("在 Playground 中打开")?;
    app.wait_for("控制台")?;
    app.press("Hello, Rust!")?;
    app.press("text:std::collections::HashMap::entry")?;
    app.press("label:复制代码")?;
    assert!(
        app.screen()
            .clipboard()
            .is_some_and(|code| code.contains("counts.entry"))
    );
    Ok(())
}

#[test]
fn drafts_and_undo_are_scoped_to_the_selected_example() -> Result<(), String> {
    let draft = r#"fn main() { println!("独立草稿"); }"#;
    let storage = MemoryStorage::new([("draft:Hello, Rust!".into(), draft.into())]);
    let mut app = desktop(storage.clone(), Arc::default());
    app.wait_for(draft)?;
    app.press("变量与可变性")?;
    app.type_text("id:editor", "")?;
    app.press_key("mod+z")?;
    assert!(app.shows("let mut count = 2;"));
    app.clear("id:editor")?;
    app.wait_until("save empty draft", WAIT, |_| {
        storage
            .entries()
            .get("draft:变量与可变性")
            .is_some_and(String::is_empty)
    })?;
    app.press("Hello, Rust!")?;
    app.wait_for(draft)?;
    app.press("label:恢复初始代码")?;
    app.wait_for("fn greet(name: &str) -> String {")?;
    app.wait_until("reset greeting only", WAIT, |_| {
        !storage.entries().contains_key("draft:Hello, Rust!")
    })?;
    assert_eq!(storage.entries()["draft:变量与可变性"], "");
    Ok(())
}

#[test]
fn formatting_an_empty_draft_in_focus_mode_shows_the_error() -> Result<(), String> {
    let storage = MemoryStorage::new([("draft:Hello, Rust!".into(), String::new())]);
    let mut app = desktop(storage, Arc::default());
    app.press("label:专注模式")?;
    assert!(!app.shows("控制台"));
    app.press("格式化")?;
    app.wait_for("请先输入 Rust 代码。")?;
    assert!(app.shows("控制台"));
    app.press("label:恢复初始代码")?;
    app.wait_for("fn greet(name: &str) -> String {")
}

#[test]
fn change_appearance_and_toggle_panels() -> Result<(), String> {
    let mut app = launch();
    app.press("id:theme-menu")?;
    app.press("深色模式")?;
    app.wait_for("id:theme-menu")?;
    app.press("label:收起示例栏")?;
    assert!(!app.shows("Hello, Rust!"));
    app.press("label:收起控制台")?;
    assert!(!app.shows("运行代码后，结果会显示在这里。"));
    app.press("label:展开示例栏")?;
    app.press("label:展开控制台")?;
    assert!(app.shows("Hello, Rust!"));
    assert!(app.shows("运行代码后，结果会显示在这里。"));
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn compile_and_run_with_the_selected_options() -> Result<(), String> {
    let mut app = launch();
    app.press("Rust 2024")?;
    app.press("Rust 2021")?;
    app.press("Debug")?;
    app.press("Release")?;
    assert!(app.shows("Rust 2021"));
    assert!(app.shows("Release"));
    app.press_key("mod+enter")?;
    app.wait_for_within("运行成功", std::time::Duration::from_secs(32))?;
    assert!(app.shows("Hello, Rust!\nHello, Ferris!\nHello, 世界!"));
    app.press("label:清空控制台")?;
    app.wait_for("运行代码后，结果会显示在这里。")
}

#[cfg(target_os = "macos")]
#[test]
fn running_a_snippet_survives_page_navigation() -> Result<(), String> {
    let source = r#"fn main() { println!("跨页运行"); }"#;
    let storage = MemoryStorage::new([("draft:Hello, Rust!".into(), source.into())]);
    let mut app = desktop(storage, Arc::default());
    app.press("运行")?;
    app.press("id:page-menu")?;
    app.press("更新日志")?;
    app.wait_for("同步更新")?;
    app.press("id:page-menu")?;
    app.press("Playground")?;
    app.wait_for_within("运行成功", std::time::Duration::from_secs(32))?;
    app.press("label:复制输出")?;
    assert_eq!(app.screen().clipboard().map(str::trim), Some("跨页运行"));
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn stopping_a_job_leaves_the_editor_ready_for_the_next_example() -> Result<(), String> {
    let source = "fn main() { std::thread::sleep(std::time::Duration::from_secs(5)); }";
    let storage = MemoryStorage::new([("draft:Hello, Rust!".into(), source.into())]);
    let mut app = desktop(storage, Arc::default());
    app.press("运行")?;
    app.press("停止")?;
    app.wait_for("已停止运行。")?;
    app.press("变量与可变性")?;
    app.press("运行")?;
    app.wait_for_within("运行成功", std::time::Duration::from_secs(32))
}

#[test]
fn menus_collapse_and_system_theme_can_be_restored() -> Result<(), String> {
    let storage = MemoryStorage::new([]);
    let mut app = desktop(storage.clone(), Arc::default());
    assert!(!app.shows("更新日志") && !app.shows("标准库中文文档"));
    app.press("id:page-menu")?;
    app.wait_for("Playground")?;
    app.press_key("escape")?;
    assert!(!app.shows("更新日志"));
    app.press("id:theme-menu")?;
    assert_eq!(
        app.screen()
            .accessibility_state("role:menuitemradio[跟随系统]")?
            .checked,
        Some(nsh_core::Checked::True)
    );
    app.press("深色模式")?;
    app.wait_until("save choice", WAIT, |_| {
        storage
            .entries()
            .get("appearance")
            .is_some_and(|v| v == "dark")
    })?;
    drop(app);
    let mut app = desktop(storage.clone(), Arc::default());
    app.press("id:theme-menu")?;
    assert_eq!(
        app.screen()
            .accessibility_state("role:menuitemradio[深色模式]")?
            .checked,
        Some(nsh_core::Checked::True)
    );
    app.press("浅色模式")?;
    app.wait_until("change choice", WAIT, |_| {
        storage
            .entries()
            .get("appearance")
            .is_some_and(|v| v == "light")
    })?;
    app.press("id:theme-menu")?;
    app.press("跟随系统")?;
    app.wait_until("forget override", WAIT, |_| {
        !storage.entries().contains_key("appearance")
    })
}

#[test]
fn default_theme_tracks_live_system_changes_until_overridden() -> Result<(), String> {
    let mut app = launch();
    let background = |app: &Headless| {
        app.screen()
            .view_style("id:app-surface")
            .unwrap()
            .unwrap()
            .background_color
    };
    let light = background(&app);
    app.set_environment("dark system", |env| env.color_scheme = ColorScheme::Dark)?;
    assert_ne!(background(&app), light);
    app.press("id:theme-menu")?;
    app.press("浅色模式")?;
    assert_eq!(background(&app), light);
    app.press("id:theme-menu")?;
    app.press("跟随系统")?;
    assert_ne!(background(&app), light);
    app.set_environment("light system", |env| env.color_scheme = ColorScheme::Light)?;
    assert_eq!(background(&app), light);
    Ok(())
}
