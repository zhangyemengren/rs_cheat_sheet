//! Match installed rustdoc fragments by content. A changed paragraph always
//! falls back to the upstream text instead of a translation of a different API.
use regex::{Captures, Regex};
use std::{collections::HashMap, sync::LazyLock};

const CATALOG: &str = include_str!("../../assets/std-zh.tsv");
static TRANSLATIONS: LazyLock<HashMap<u64, &'static str>> = LazyLock::new(|| {
    CATALOG
        .lines()
        .map(|line| {
            let (key, value) = line.split_once('\t').expect("invalid std translation");
            (
                u64::from_str_radix(key, 16).expect("invalid std fragment key"),
                value,
            )
        })
        .collect()
});

const STYLE: &str = r#"<style>
.std-zh { display: block; font: 1rem/1.76 -apple-system, "PingFang SC", "Microsoft YaHei", sans-serif; overflow-wrap: anywhere; }
.std-zh code { font-size: .92em; }
.std-original { display: block; font-size: .91em; line-height: 1.52; margin-top: .3em; opacity: .78; }
.std-original:hover, .std-original:focus-within { opacity: 1; }
dd:has(.std-zh) { padding-bottom: .65em; }
</style>"#;

// FNV-1a over the exact inner HTML, including code and link targets.
fn key(fragment: &str) -> u64 {
    fragment.bytes().fold(0xcbf29ce484222325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    })
}

fn translated(text: &str, out: &mut String) {
    // The catalog is plain text. Only marked code spans become HTML.
    for c in text.chars() {
        match c {
            '⟦' => out.push_str("<code>"),
            '⟧' => out.push_str("</code>"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '&' => out.push_str("&amp;"),
            _ => out.push(c),
        }
    }
}

fn paragraphs(html: &str) -> String {
    // Only leaf blocks containing documentation prose are in the catalog.
    // Preserve upstream HTML verbatim, including its intra-doc links.
    static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"</?(?:p|dd|li|th|td)>").unwrap());
    let mut result = String::with_capacity(html.len());
    let mut pos = 0;
    let mut opening = None;
    for found in TAG.find_iter(html) {
        if !found.as_str().starts_with("</") {
            opening = Some(found.end());
            continue;
        }
        let Some(start) = opening.take() else {
            continue;
        };
        let end = found.start();
        let fragment = &html[start..end];
        if let Some(value) = TRANSLATIONS.get(&key(fragment)) {
            result.push_str(&html[pos..start]);
            result.push_str(r#"<span class="std-zh" lang="zh-CN">"#);
            translated(value, &mut result);
            result.push_str(r#"</span><span class="std-original" lang="en">"#);
            result.push_str(fragment);
            result.push_str("</span>");
            pos = end;
        }
    }
    result.push_str(&html[pos..]);
    result
}

fn label(name: &str) -> &str {
    match name {
        "Crate std" => "标准库 std",
        "The Rust Standard Library" => "Rust 标准库",
        "How to read this documentation" => "如何阅读本文档",
        "What is in the standard library documentation?" => "标准库文档包含什么？",
        "Contributing changes to the documentation" => "参与文档修订",
        "A Tour of The Rust Standard Library" => "标准库导览",
        "Containers and collections" => "容器与集合",
        "Platform abstractions and I/O" => "平台抽象与 I/O",
        "All Items" => "全部条目",
        "List of all items" => "全部条目",
        "Sections" => "本页目录",
        "Crate Items" => "库条目",
        "Module Items" => "模块条目",
        "Primitive Types" => "基本类型",
        "Primitive types" => "基本类型",
        "Standard macros" => "标准宏",
        "Modules" => "模块",
        "Macros" => "宏",
        "Keywords" => "关键字",
        "Attributes" => "属性",
        "Attribute Macros" => "属性宏",
        "Derive Macros" => "派生宏",
        "Re-exports" => "重导出",
        "Structs" => "结构体",
        "Enums" => "枚举",
        "Unions" => "联合体",
        "Variants" => "枚举变体",
        "Fields" => "字段",
        "Constants" => "常量",
        "Statics" => "静态项",
        "Functions" => "函数",
        "Type Aliases" => "类型别名",
        "Associated Functions" => "关联函数",
        "Associated Constants" => "关联常量",
        "Associated Types" => "关联类型",
        "Required Associated Types" => "必需的关联类型",
        "Methods" => "方法",
        "Required Methods" => "必需的方法",
        "Provided Methods" => "提供的方法",
        "Traits" => "Trait",
        "Implementors" => "实现者",
        "Implementations" => "实现",
        "Trait Implementations" => "Trait 实现",
        "Auto Trait Implementations" => "自动 Trait 实现",
        "Blanket Implementations" => "覆盖实现",
        "Dyn Compatibility" => "dyn 兼容性",
        "Examples" => "示例",
        "Example" => "示例",
        "Safety" => "安全要求",
        "Panics" => "触发 panic 的条件",
        "Errors" => "错误",
        "Time complexity" => "时间复杂度",
        "Performance" => "性能",
        "Indexing" => "索引",
        "Slicing" => "切片",
        "Capacity and reallocation" => "容量与重新分配",
        "Guarantees" => "保证",
        "Source" => "源码",
        "Read more" => "展开阅读",
        "See also" => "另见",
        "Examples of use" => "使用示例",
        "Platform-specific behavior" => "平台差异",
        "Layout" => "内存布局",
        "Examples of panicking" => "触发 panic 的示例",
        "The Rust Prelude" => "Rust 预导入模块",
        _ => name,
    }
}

/// Rustdoc creates its toolbar and search tabs dynamically. Match complete
/// display strings only, leaving identifiers and filter values unchanged.
pub fn controls(script: String) -> String {
    script
        .replace(">Search</span>", ">搜索</span>")
        .replace(">Settings</span>", ">设置</span>")
        .replace(">Help</span>", ">帮助</span>")
        .replace(">Summary</span>", ">摘要</span>")
        .replace(
            r#"btnLabel.innerHTML="Search""#,
            r#"btnLabel.innerHTML="搜索""#,
        )
        .replace(
            r#"btnLabel.innerHTML="Exit""#,
            r#"btnLabel.innerHTML="退出""#,
        )
        .replace(r#".innerText="Summary""#, r#".innerText="摘要""#)
        .replace(r#".innerText="Show all""#, r#".innerText="展开全部""#)
        .replace(
            "Type ‘S’ or ‘/’ to search, ‘?’ for more options…",
            "按 S 或 / 搜索，按 ? 查看更多选项…",
        )
        .replace("Search results${crates}", "搜索结果${crates}")
        .replace(
            "&nbsp;in&nbsp;<div id=\\\"crate-search-div",
            "&nbsp;<div id=\\\"crate-search-div",
        )
        .replace(">all crates</option>", ">所有 crate</option>")
        .replace("\"In Names\"", "\"名称\"")
        .replace("\"In Parameters\"", "\"参数类型\"")
        .replace("\"In Return Types\"", "\"返回类型\"")
        .replace("No results :(<br/>", "未找到匹配项<br/>")
}

pub fn localize(html: &str) -> String {
    static LABEL: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"([^<>\n]+)(</(?:a|h[1-6])>)").unwrap());
    let html = paragraphs(html);
    let mut out = LABEL
        .replace_all(&html, |c: &Captures<'_>| {
            format!("{}{}", label(&c[1]), &c[2])
        })
        .replace(
            "Use before and after <code>main()</code>",
            "<code>main()</code> 前后的行为",
        )
        .replace("<code>std::*</code> modules", "<code>std::*</code> 模块")
        .replace("<span>Expand description</span>", "<span>展开说明</span>");
    if let Some((before, title)) = out.split_once("<h1>")
        && let Some((kind, _)) = title.split_once(" <span")
    {
        let name = match kind {
            "Crate" => "标准库",
            "Module" => "模块",
            "Struct" => "结构体",
            "Enum" => "枚举",
            "Function" => "函数",
            "Primitive Type" => "基本类型",
            "Macro" => "宏",
            "Keyword" => "关键字",
            "Constant" => "常量",
            "Type Alias" => "类型别名",
            _ => "",
        };
        let start = before.len() + "<h1>".len();
        if !name.is_empty() {
            out.replace_range(start..start + kind.len(), name);
        }
    }
    if let Some(i) = out.find("</head>") {
        out.insert_str(i, STYLE);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_labels_keep_search_values_intact() {
        let input = r#"<option value=\"all crates\">all crates</option>"#;
        assert_eq!(
            controls(input.into()),
            r#"<option value=\"all crates\">所有 crate</option>"#
        );
    }

    #[test]
    fn bilingual_prose_preserves_upstream_code_and_skips_unknown_text() {
        let prose = "Appends an element to the back of a collection.";
        let code = "<pre><code>fn main() { println!(\"Examples\"); }</code></pre>";
        let out = localize(&format!(
            "<h2>Examples</h2><p>{prose}</p>{code}<p>New API</p>"
        ));
        assert!(out.contains("将一个元素追加到集合末尾。"));
        assert!(out.contains(prose));
        assert!(out.contains("<h2>示例</h2>"));
        assert!(out.contains(code));
        assert!(out.contains("<p>New API</p>"));
    }

    #[test]
    fn translations_are_text_not_active_html() {
        let mut value = String::new();
        translated("⟦Vec<T>⟧ & <script>", &mut value);
        assert_eq!(value, "<code>Vec&lt;T&gt;</code> &amp; &lt;script&gt;");
        assert_eq!(TRANSLATIONS.len(), CATALOG.lines().count());
        for text in TRANSLATIONS.values() {
            assert_eq!(text.matches('⟦').count(), text.matches('⟧').count());
        }
    }
}
