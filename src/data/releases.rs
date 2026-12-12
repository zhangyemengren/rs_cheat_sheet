#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub date: String,
    pub title: &'static str,
    pub items: Vec<String>,
}

impl Release {
    pub(crate) fn new(
        version: &str,
        date: &str,
        title: &'static str,
        items: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            version: version.into(),
            date: date.into(),
            title,
            items: items.into_iter().map(Into::into).collect(),
        }
    }

    pub fn url(&self) -> String {
        format!(
            "https://github.com/rust-lang/rust/releases/tag/{}",
            self.version
        )
    }

    pub fn matches(&self, term: &str) -> bool {
        term.is_empty()
            || format!("rust {}", self.version).contains(term)
            || self.date.contains(term)
            || self.title.to_lowercase().contains(term)
            || self
                .items
                .iter()
                .any(|item| item.to_lowercase().contains(term))
    }
}

// 发布日以 https://doc.rust-lang.org/stable/releases.html 为准，GitHub 发布可能滞后。
pub fn bundled() -> Vec<Release> {
    vec![
        Release::new(
            "1.100.1",
            "2026-11-27",
            "修复迭代器类型推断",
            [
                "修复了 1.100.0 中的回归。编译器曾将部分已实现 Iterator 的类型误判为不满足该约束。",
                "标准库回退了实验性 const Iterator 的一项改动，受影响的稳定版代码无需修改。",
            ],
        ),
        Release::new(
            "1.100.0",
            "2026-11-12",
            "Never 类型与自定义分配器",
            [
                "现在可以用 Result<T, !> 表示永不失败的操作。Infallible 也成为了 ! 的类型别名。",
                "Allocator 接口进入稳定版，Vec 和 Box 可以使用自定义内存分配器。",
                "新增 DropGuard，在变量离开作用域时执行指定的闭包，适合清理或回滚操作。",
                "Cargo 可以检查未使用的依赖，也支持设置依赖版本发布后至少要等多久才能采用。",
            ],
        ),
        Release::new(
            "1.99.1",
            "2026-10-15",
            "修复跨语言调用与链接错误",
            [
                "修复了 x86_64 平台上通过外部函数接口返回 bool 时可能生成错误代码的问题。",
                "修复了 macOS 上直接调用工具链时 rust-lld 可能找不到 libLLVM 的问题。",
                "为 UEFI 和部分嵌入式目标补上 wcslen，解决链接时找不到该符号的问题。",
            ],
        ),
        Release::new(
            "1.99.0",
            "2026-10-01",
            "C 可变参数函数与编译诊断",
            [
                "可在稳定版 Rust 中定义接受可变数量参数的 C 接口函数。",
                "调用 chunks 或 windows 时，如果编译器能确定窗口大小为零，就会提前报告必然发生的 panic。",
                "查找不到方法时，编译器会优先推荐文档别名与输入完全匹配的方法。",
                "优化了部分闭区间 a..=b 的迭代过程。",
            ],
        ),
        Release::new(
            "1.98.1",
            "2026-09-03",
            "修复 trait 对象虚表生成错误",
            [
                "修复了 1.98.0 中编译器偶尔将空指针写入虚表方法槽位的问题。",
                "受影响的程序在通过 trait 对象调用方法时可能出现未定义行为，升级后需重新编译程序。",
            ],
        ),
        Release::new(
            "1.98.0",
            "2026-08-20",
            "子串定位与默认值转换",
            [
                "str::substr_range 和切片的 subslice_range 可以获取子串或子切片在原数据中的范围。",
                "Option 和 Result 新增 map_or_default。没有值或出现错误时，直接返回目标类型的默认值。",
                "String 新增 from_utf16le 和 from_utf16be，可按指定字节序解码 UTF-16 数据。",
            ],
        ),
        Release::new(
            "1.97.1",
            "2026-07-16",
            "修复 LLVM 优化错误",
            [
                "合入 LLVM 的修复，避免优化器在特定条件下生成行为错误的机器码。",
                "同时回退了 1.97.0 中一项调整中间表示的改动，降低触发该问题的可能性。",
            ],
        ),
        Release::new(
            "1.97.0",
            "2026-07-09",
            "整数位操作与 Cargo 构建配置",
            [
                "整数类型新增 bit_width、highest_one 等方法，方便计算位宽和查找置位的位置。",
                "Cargo 支持用 build.warnings 统一处理本地包的警告，可在持续集成中将警告视为错误。",
                "通过 resolver.lockfile-path 可以指定锁文件的位置，适用于源码目录只读的场景。",
                "编译器默认使用 v0 符号编码，旧版调试器可能需要更新才能正确显示函数名。",
            ],
        ),
        Release::new(
            "1.96.1",
            "2026-06-30",
            "修复 Cargo 重试与编译优化问题",
            [
                "修正了 Cargo 在网络请求超时后的重试行为。",
                "Cargo 为内置的 libssh2 应用了三项安全补丁。",
                "修复了编译器在优化中层中间表示（MIR）时可能生成错误代码的问题。",
            ],
        ),
        Release::new(
            "1.96.0",
            "2026-05-28",
            "模式断言与范围迭代",
            [
                "新增 assert_matches! 和 debug_assert_matches!，可以直接断言一个值是否符合指定模式。",
                "现在可以遍历由 NonZero 整数构成的范围。",
                "Cargo 允许为同一依赖同时指定 Git 仓库和其他注册表，本地构建用 Git，发布后用注册表版本。",
                "rustdoc 在侧栏中分别列出方法和关联函数，方便定位 API。",
            ],
        ),
    ]
}
