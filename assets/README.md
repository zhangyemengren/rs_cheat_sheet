# Rust 标准库中文译文

[`std-zh.tsv`](std-zh.tsv) 收录了基于 [Rust 1.100.1 官方标准库文档](https://doc.rust-lang.org/1.100.1/std/) 的 18,475 条中文译文。文档版权归 The Rust Project Contributors 所有，采用 [MIT 许可](RUST-LICENSE-MIT.txt)。原始内容来自本机 `rust-docs` 组件。

译文由本机离线翻译后整理，部分常用条目、术语和示例说明经过校订。机器翻译可能有误，尤其是涉及 unsafe、内存序和平台行为的描述，请核对相邻的英文原文。应用不包含翻译模型，也不调用翻译服务。

机器翻译使用 [Argos Translate 英中模型 1.9](https://argos-net.com/v1/translate-en_zh-1_9.argosmodel)。原始模型采用 [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)。模型作者为 Jörg Tiedemann 和 Santhosh Thottingal，相关论文为 *OPUS-MT — Building open translation services for the World*（EAMT 2020）。

## 匹配规则

每行包含 16 位十六进制键、制表符和中文纯文本。键是对 rustdoc 段落、列表项、表格单元格或条目说明的内部 HTML 原始 UTF-8 字节计算的 FNV-1a 64 位哈希。行内代码以 `⟦` 和 `⟧` 标注。[阅读器](../src/services/translation.rs) 对所有译文做 HTML 转义，保留原有链接、方法锚点与示例代码。

工具链更新后，只有内容仍匹配的片段会附加中文。校订时可直接修改该行的译文，保留键和代码标记。使用 `cargo test --lib translation` 检查格式和匹配行为。
