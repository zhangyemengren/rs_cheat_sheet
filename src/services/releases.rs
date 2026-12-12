//! Rust 稳定版发布记录。内置摘要和日期优先于 GitHub 发布数据。

pub use crate::data::releases::{Release, bundled};
use chrono::DateTime;
use nsh_core::prelude::{HttpRequest, fetch, timer};
use regex::Regex;
use serde_json::Value;
use std::{
    future::{Future, poll_fn},
    pin::pin,
    sync::LazyLock,
    task::Poll,
    time::Duration,
};

const API: &str = "https://api.github.com/repos/rust-lang/rust/releases?per_page=10";
const MAX_CACHE_BYTES: usize = 1024 * 1024;

// GitHub 正文的一级列表包含变更标题，缩进的子列表通常是补充说明。
fn highlights(body: &str) -> Vec<String> {
    static LINK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\[(.*?)\]\(https?://[^)]+\)").unwrap());
    let mut items: Vec<_> = body
        .lines()
        .filter_map(|line| line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")))
        .map(|line| {
            LINK.replace_all(line.trim(), "$1")
                .replace('`', "")
                .replace("\\_", "_")
        })
        .filter(|line| !line.is_empty())
        .take(4)
        .collect();
    if items.is_empty() {
        items.push("请查看官方发布说明，了解此版本的完整变更。".into());
    }
    items
}

fn stable_release(entry: &Value) -> Option<(&str, &str)> {
    static VERSION: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"^[0-9]+\.[0-9]+\.[0-9]+$").unwrap());
    if entry["draft"] == true || entry["prerelease"] == true {
        return None;
    }
    let version = entry["tag_name"].as_str()?;
    let timestamp = entry["published_at"].as_str()?;
    DateTime::parse_from_rfc3339(timestamp).ok()?;
    VERSION
        .is_match(version)
        .then_some((version, timestamp.get(..10)?))
}

/// 同步和恢复缓存使用同一解析入口。空数据或格式错误不覆盖现有记录。
pub fn merge(raw: &str) -> Option<Vec<Release>> {
    // Drafts and release data share the app's local storage quota.
    if raw.len() > MAX_CACHE_BYTES {
        return None;
    }
    let entries: Vec<Value> = serde_json::from_str(raw).ok()?;
    if entries.len() > 10 {
        return None;
    }
    let mut merged = bundled();
    let mut valid = false;
    for entry in entries {
        let Some((version, date)) = stable_release(&entry) else {
            continue;
        };
        valid = true;
        if merged.iter().any(|release| release.version == version) {
            continue;
        }
        let items = highlights(entry["body"].as_str().unwrap_or_default());
        merged.push(Release::new(version, date, "官方发布说明摘录", items));
    }
    merged.sort_by(|a, b| b.date.cmp(&a.date));
    valid.then_some(merged)
}

/// 保留原始响应供下一次启动时与新版内置翻译合并。
pub async fn download() -> Option<(Vec<Release>, String)> {
    let mut request = HttpRequest::get(API)
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", "rs-cheat-sheet");
    request.follow_redirects = false;
    let mut response = pin!(fetch(request));
    let mut timeout = pin!(timer(Duration::from_secs(12)));
    let response = poll_fn(|cx| {
        if timeout.as_mut().poll(cx).is_ready() {
            return Poll::Ready(None);
        }
        response.as_mut().poll(cx).map(Result::ok)
    })
    .await
    .filter(|r| r.ok())?;
    let raw = String::from_utf8(response.body).ok()?;
    Some((merge(&raw)?, raw))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn rejects_oversized_release_feeds() {
        let release = json!({"tag_name":"2.0.0", "published_at":"2030-01-06T10:00:00Z"});
        let valid = json!([release]).to_string();
        assert!(merge(&valid).is_some());
        assert!(merge(&(valid + &" ".repeat(MAX_CACHE_BYTES))).is_none());
        assert!(merge(&serde_json::to_string(&vec![release; 11]).unwrap()).is_none());
    }

    #[test]
    fn preserves_translations_and_dates() {
        let data = json!([{
            "tag_name": "1.99.1",
            "published_at": "2026-10-16T04:47:44Z",
            "body": "- English"
        }]);
        assert_eq!(merge(&data.to_string()).unwrap(), bundled());
    }

    #[test]
    fn merges_only_stable_releases_and_extracts_top_level_changes() {
        let date = "2030-01-06T10:00:00Z";
        let update = json!({
            "tag_name": "2.0.0",
            "published_at": date,
            "body": "## Library\n- [Test `API`](https://example.org)\n  - More detail\n- Next item"
        });
        let data = json!([
            {"tag_name": "2.0.1", "published_at": date, "draft": true},
            {"tag_name": "2.0.2", "published_at": date, "prerelease": true},
            {"tag_name": "nightly", "published_at": date},
            {"tag_name": "2.1.0", "published_at": "invalid"},
            update, update
        ]);
        let result = merge(&data.to_string()).unwrap();
        assert_eq!(result.len(), bundled().len() + 1);
        assert_eq!(result[0].version, "2.0.0");
        assert_eq!(result[0].date, "2030-01-06");
        assert_eq!(result[0].items, ["Test API", "Next item"]);
        assert_eq!(
            result[0].url(),
            "https://github.com/rust-lang/rust/releases/tag/2.0.0"
        );
    }

    #[test]
    fn rejects_empty_or_invalid_feeds() {
        for raw in ["[]", "[{}]", "{\"message\":\"error\"}", "not json"] {
            assert!(merge(raw).is_none());
        }
    }

    #[test]
    fn searches_versions_dates_titles_and_changes() {
        let releases = bundled();
        let latest = &releases[0];
        for term in ["", "rust 1.100.1", "2026-11", "推断", "iterator"] {
            assert!(latest.matches(term));
        }
        assert!(!latest.matches("1.99.1"));
    }
}
