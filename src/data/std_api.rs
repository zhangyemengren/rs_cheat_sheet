//! Offline API notes and runnable examples checked against Rust 1.100.1.
//! Links are relative to the std rustdoc root.

#[derive(Clone, Copy, Debug)]
pub struct Api {
    pub group: &'static str,
    pub path: &'static str,
    pub signature: &'static str,
    pub summary: &'static str,
    pub keywords: &'static str,
    pub code: &'static str,
    pub href: &'static str,
}

pub const APIS: &[Api] = &[
    Api {
        group: "动态数组",
        path: "std::vec::Vec::push",
        signature: "pub fn push(&mut self, value: T)",
        summary: "把一个元素放到向量末尾，长度增加 1。如果容量已满，向量会先扩容，原有元素可能移到新的内存位置。",
        keywords: "追加 添加 入栈 扩容 数组 向量 vector append",
        code: r#"fn main() {
    let mut scores = vec![80, 90];
    scores.push(95);
    println!("{scores:?}");
}"#,
        href: "vec/struct.Vec.html#method.push",
    },
    Api {
        group: "动态数组",
        path: "std::vec::Vec::pop",
        signature: "pub fn pop(&mut self) -> Option<T>",
        summary: "取出并移除最后一个元素，返回 Some 包裹的值。空向量返回 None，可以用 while let 逐个弹出元素。",
        keywords: "删除 弹出 出栈 末尾 取出 向量",
        code: r#"fn main() {
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("{top}");
    }
}"#,
        href: "vec/struct.Vec.html#method.pop",
    },
    Api {
        group: "动态数组",
        path: "std::vec::Vec::with_capacity",
        signature: "pub fn with_capacity(capacity: usize) -> Vec<T>",
        summary: "创建空向量，预留至少能容纳指定数量元素的空间。容量按元素个数计算。初始长度为 0，直接读取下标 0 会触发 panic。",
        keywords: "容量 预分配 初始化 空向量 长度 reserve len",
        code: r#"fn main() {
    let mut ids = Vec::with_capacity(8);
    ids.extend([10, 20]);
    println!("长度 {}，容量 {}", ids.len(), ids.capacity());
}"#,
        href: "vec/struct.Vec.html#method.with_capacity",
    },
    Api {
        group: "动态数组",
        path: "std::vec::Vec::retain",
        signature: "pub fn retain<F>(&mut self, f: F) where F: FnMut(&T) -> bool",
        summary: "按原顺序检查每个元素，在原向量中只保留闭包返回 true 的项。保留下来的元素相对顺序不变。",
        keywords: "原地过滤 删除 筛选 保留 向量 filter",
        code: r#"fn main() {
    let mut values = vec![5, 2, 4, 7, 8];
    values.retain(|n| n % 2 == 0);
    println!("{values:?}");
}"#,
        href: "vec/struct.Vec.html#method.retain",
    },
    Api {
        group: "动态数组",
        path: "std::vec::Vec::from_fn",
        signature: "pub fn from_fn<F>(length: usize, f: F) -> Vec<T> where F: FnMut(usize) -> T",
        summary: "按索引从小到大调用闭包，把每次得到的值放进新向量。索引从 0 开始。指定长度为 0 时不会调用闭包。此方法从 Rust 1.100 起可用。",
        keywords: "新建 生成 初始化 下标 数组 索引 闭包 1.100.0",
        code: r#"fn main() {
    let squares = Vec::from_fn(5, |i| i * i);
    println!("{squares:?}");
}"#,
        href: "vec/struct.Vec.html#method.from_fn",
    },
    Api {
        group: "集合",
        path: "std::collections::HashMap::entry",
        signature: "pub fn entry(&mut self, key: K) -> Entry<'_, K, V, A>",
        summary: "取得某个键对应的占用或空缺条目。配合 or_insert 可以在键缺失时插入初始值，并取得值的可变引用，适合累加计数。",
        keywords: "哈希表 字典 映射 键值 词频 统计 计数 or_insert and_modify",
        code: r#"use std::collections::HashMap;

fn main() {
    let mut counts = HashMap::new();
    for word in ["rust", "std", "rust"] {
        *counts.entry(word).or_insert(0) += 1;
    }
    println!("rust 出现了 {} 次", counts["rust"]);
}"#,
        href: "collections/struct.HashMap.html#method.entry",
    },
    Api {
        group: "集合",
        path: "std::collections::HashMap::get",
        signature: "pub fn get<Q: ?Sized>(&self, k: &Q) -> Option<&V> where K: Borrow<Q>, Q: Hash + Eq",
        summary: "按键借用表中的值，键缺失时返回 None。键的类型为 String 时也可以用 &str 查询，无需临时创建 String。",
        keywords: "哈希表 字典 键值 查询 查找 借用 索引",
        code: r#"use std::collections::HashMap;

fn main() {
    let prices = HashMap::from([(String::from("茶"), 12)]);
    println!("{:?}", prices.get("茶"));
    println!("{:?}", prices.get("咖啡"));
}"#,
        href: "collections/struct.HashMap.html#method.get",
    },
    Api {
        group: "集合",
        path: "std::collections::HashMap::insert",
        signature: "pub fn insert(&mut self, k: K, v: V) -> Option<V>",
        summary: "插入键值对。新键返回 None。若已有相等的键，原来的键保持不变，值被替换，旧值以 Some 返回。",
        keywords: "哈希表 字典 更新 插入 覆盖 替换 旧值",
        code: r#"use std::collections::HashMap;

fn main() {
    let mut ports = HashMap::new();
    ports.insert("http", 80);
    let old = ports.insert("http", 8080);
    println!("原端口 {old:?}，现端口 {}", ports["http"]);
}"#,
        href: "collections/struct.HashMap.html#method.insert",
    },
    Api {
        group: "集合",
        path: "std::collections::HashSet::insert",
        signature: "pub fn insert(&mut self, value: T) -> bool",
        summary: "向集合添加值。首次插入返回 true，已有相等的值时返回 false 并保留原值。可据此在遍历时跳过重复项。",
        keywords: "哈希集合 去重 唯一 插入 重复",
        code: r#"use std::collections::HashSet;

fn main() {
    let mut seen = HashSet::new();
    for id in [7, 9, 7] {
        if seen.insert(id) {
            println!("{id}");
        }
    }
}"#,
        href: "collections/struct.HashSet.html#method.insert",
    },
    Api {
        group: "集合",
        path: "std::collections::VecDeque::pop_front",
        signature: "pub fn pop_front(&mut self) -> Option<T>",
        summary: "取出并移除双端队列的首元素，空队列返回 None。配合 push_back 从尾部加入元素，就能按先进先出的顺序处理任务。",
        keywords: "队列 双端 先进先出 队首 FIFO push_back",
        code: r#"use std::collections::VecDeque;

fn main() {
    let mut tasks = VecDeque::from(["下载", "校验"]);
    tasks.push_back("解压");
    println!("{:?}", tasks.pop_front());
    println!("等待中 {tasks:?}");
}"#,
        href: "collections/struct.VecDeque.html#method.pop_front",
    },
    Api {
        group: "字符串",
        path: "std::string::String::push_str",
        signature: "pub fn push_str(&mut self, string: &str)",
        summary: "把字符串切片的内容追加到当前 String，调用结束后仍可使用原切片。如果只追加一个 char，可使用 push。",
        keywords: "追加 拼接 文本 字符串切片 append concat",
        code: r#"fn main() {
    let mut greeting = String::from("你好，");
    let name = "Rust";
    greeting.push_str(name);
    println!("{greeting}！");
}"#,
        href: "string/struct.String.html#method.push_str",
    },
    Api {
        group: "字符串",
        path: "std::string::String::from_utf8",
        signature: "pub fn from_utf8(vec: Vec<u8>) -> Result<String, FromUtf8Error>",
        summary: "检查字节向量的 UTF-8 编码，成功时将原缓冲区用作 String。编码无效时可以通过错误对象的 into_bytes 取回输入。",
        keywords: "字节向量 解码 编码 UTF-8 转换 文本",
        code: r#"fn main() {
    let bytes = vec![0xE4, 0xBD, 0xA0, 0xE5, 0xA5, 0xBD];
    println!("{:?}", String::from_utf8(bytes));
}"#,
        href: "string/struct.String.html#method.from_utf8",
    },
    Api {
        group: "字符串",
        path: "std::primitive::str::trim",
        signature: "pub fn trim(&self) -> &str",
        summary: "返回去掉首尾 Unicode 空白后的切片，中间的空格会保留。如果输入全是空白，结果为空字符串。",
        keywords: "空格 空白字符 换行 去除 清理 两端 字符串切片",
        code: r#"fn main() {
    let label = "  Rust Lab\n";
    println!("[{}]", label.trim());
}"#,
        href: "primitive.str.html#method.trim",
    },
    Api {
        group: "字符串",
        path: "std::primitive::str::split_once",
        signature: "pub fn split_once<P: Pattern>(&self, delimiter: P) -> Option<(&str, &str)>",
        summary: "在第一次匹配分隔符的位置将字符串分成两个切片，分隔符本身会被移除。未匹配时返回 None，右侧其余分隔符会保留。",
        keywords: "拆分 分割 分隔符 字符串切片 键值对",
        code: r#"fn main() {
    if let Some((key, value)) = "mode=a=b".split_once('=') {
        println!("{key} → {value}");
    }
}"#,
        href: "primitive.str.html#method.split_once",
    },
    Api {
        group: "字符串",
        path: "std::primitive::str::parse",
        signature: "pub fn parse<F: FromStr>(&self) -> Result<F, F::Err>",
        summary: "调用目标类型的 FromStr 实现来解析字符串。可用类型标注或 ::<T> 指定目标类型。解析整数前需自行去掉首尾空白。",
        keywords: "解析 字符串转数字 整数 类型转换 FromStr",
        code: r#"fn main() {
    let port = " 8080 ".trim().parse::<u16>();
    println!("{port:?}");
}"#,
        href: "primitive.str.html#method.parse",
    },
    Api {
        group: "字符串",
        path: "std::primitive::str::chars",
        signature: "pub fn chars(&self) -> Chars<'_>",
        summary: "按 Unicode 标量值逐个遍历字符。一个 char 在 UTF-8 中可能占多个字节，一个可见字符也可能由多个标量值组成。",
        keywords: "字符遍历 切片 长度 Unicode 字节 中文 count",
        code: r#"fn main() {
    let text = "A中";
    println!("字符数 {}", text.chars().count());
    println!("字节数 {}", text.len());
}"#,
        href: "primitive.str.html#method.chars",
    },
    Api {
        group: "字符串",
        path: "std::primitive::str::split_at_checked",
        signature: "pub const fn split_at_checked(&self, mid: usize) -> Option<(&str, &str)>",
        summary: "按字节下标把字符串切成两段。下标超过长度或落在 UTF-8 字符内部时返回 None。示例中的“中”占 3 个字节，因此下标 1 无法切分。",
        keywords: "安全分割 切片 字符边界 中文 字节下标 UTF-8",
        code: r#"fn main() {
    let text = "中A";
    println!("{:?}", text.split_at_checked(1));
    println!("{:?}", text.split_at_checked(3));
}"#,
        href: "primitive.str.html#method.split_at_checked",
    },
    Api {
        group: "字符串",
        path: "std::primitive::str::trim_prefix",
        signature: "pub fn trim_prefix<P: Pattern>(&self, prefix: P) -> &str",
        summary: "若字符串开头匹配给定前缀，就移除一次并返回剩余切片。未匹配时返回原切片，可直接串联下一次调用。此方法从 Rust 1.100 起可用。",
        keywords: "去掉前缀 去除 开头 strip_prefix 字符串切片 1.100.0",
        code: r#"fn main() {
    for tag in ["v1.100.1", "1.100.1", "vv1"] {
        println!("{}", tag.trim_prefix('v'));
    }
}"#,
        href: "primitive.str.html#method.trim_prefix",
    },
    Api {
        group: "可选值与错误",
        path: "std::option::Option::map",
        signature: "pub fn map<U, F>(self, f: F) -> Option<U> where F: FnOnce(T) -> U",
        summary: "有值时取出 Some 中的值并调用闭包，将结果重新包进 Some。遇到 None 会直接返回 None，闭包不会执行。",
        keywords: "可选值 映射 变换 空值 Some None",
        code: r#"fn main() {
    let name = Some(" rust ");
    let clean = name.map(str::trim);
    println!("{clean:?}");
}"#,
        href: "option/enum.Option.html#method.map",
    },
    Api {
        group: "可选值与错误",
        path: "std::option::Option::map_or_default",
        signature: "pub fn map_or_default<U, F>(self, f: F) -> U where U: Default, F: FnOnce(T) -> U",
        summary: "有值时返回闭包的转换结果。遇到 None 时使用输出类型的默认值。例如，闭包返回 usize 时默认值为 0。此方法从 Rust 1.98 起可用。",
        keywords: "默认值 空值 映射 Default 1.98.0",
        code: r#"fn main() {
    for name in [Some("Rust"), None] {
        println!("{}", name.map_or_default(str::len));
    }
}"#,
        href: "option/enum.Option.html#method.map_or_default",
    },
    Api {
        group: "可选值与错误",
        path: "std::option::Option::and_then",
        signature: "pub fn and_then<U, F>(self, f: F) -> Option<U> where F: FnOnce(T) -> Option<U>",
        summary: "把已有的值交给一个返回 Option 的闭包，直接采用闭包的结果，避免嵌套成 Option<Option<U>>。链中任何一步返回 None，后续转换就会跳过。",
        keywords: "可选值 链式调用 展平 flat_map Some None",
        code: r#"fn main() {
    let raw = Some("42");
    let number = raw.and_then(|s| s.parse::<u32>().ok());
    println!("{number:?}");
}"#,
        href: "option/enum.Option.html#method.and_then",
    },
    Api {
        group: "可选值与错误",
        path: "std::option::Option::unwrap_or_else",
        signature: "pub fn unwrap_or_else<F>(self, f: F) -> T where F: FnOnce() -> T",
        summary: "有值时直接返回其中的值，只有在 None 时才调用闭包生成默认值。默认值构造成本较高时，可以用它推迟计算。",
        keywords: "默认值 兜底 解包 惰性 延迟计算 空值",
        code: r#"fn main() {
    let nickname: Option<String> = None;
    let label = nickname.unwrap_or_else(|| "访客".to_owned());
    println!("{label}");
}"#,
        href: "option/enum.Option.html#method.unwrap_or_else",
    },
    Api {
        group: "可选值与错误",
        path: "std::result::Result::map_err",
        signature: "pub fn map_err<F, O>(self, op: O) -> Result<T, F> where O: FnOnce(E) -> F",
        summary: "仅在失败时调用闭包转换 Err 中的错误，成功时保留 Ok 中的值。常用于给错误补充上下文，或者统一不同操作的错误类型。",
        keywords: "错误处理 失败 转换 异常 Ok Err",
        code: r#"fn main() {
    let age = "abc".parse::<u8>()
        .map_err(|_| "年龄需要填写整数");
    println!("{age:?}");
}"#,
        href: "result/enum.Result.html#method.map_err",
    },
    Api {
        group: "可选值与错误",
        path: "std::result::Result::ok",
        signature: "pub fn ok(self) -> Option<T>",
        summary: "把 Ok 转为 Some，把 Err 转为 None。转换后无法再取得错误信息，适合只关心成功结果的场景。",
        keywords: "错误处理 忽略错误 可选值 转换 Option",
        code: r#"fn main() {
    for raw in ["42", "abc"] {
        println!("{:?}", raw.parse::<i32>().ok());
    }
}"#,
        href: "result/enum.Result.html#method.ok",
    },
    Api {
        group: "迭代器",
        path: "std::iter::Iterator::collect",
        signature: "fn collect<B>(self) -> B where B: FromIterator<Self::Item>, Self: Sized",
        summary: "消费迭代器并按目标类型的 FromIterator 实现收集元素。当上下文无法推断目标类型时，可以用 collect::<Vec<_>>() 指定收集到向量。",
        keywords: "收集 转换 数组 集合 向量 FromIterator",
        code: r#"fn main() {
    let squares = (1..=4).map(|x| x * x).collect::<Vec<_>>();
    println!("{squares:?}");
}"#,
        href: "iter/trait.Iterator.html#method.collect",
    },
    Api {
        group: "迭代器",
        path: "std::iter::Iterator::filter_map",
        signature: "fn filter_map<B, F>(self, f: F) -> FilterMap<Self, F> where Self: Sized, F: FnMut(Self::Item) -> Option<B>",
        summary: "用闭包同时完成转换和筛选。闭包返回 Some 时产出其中的值，返回 None 时跳过该项。只有消费迭代器时才会执行这些操作。",
        keywords: "过滤 映射 解析 筛选 惰性 Option",
        code: r#"fn main() {
    let values = ["3", "x", "5"].into_iter()
        .filter_map(|s| s.parse::<i32>().ok());
    println!("{:?}", values.collect::<Vec<_>>());
}"#,
        href: "iter/trait.Iterator.html#method.filter_map",
    },
    Api {
        group: "迭代器",
        path: "std::iter::Iterator::fold",
        signature: "fn fold<B, F>(self, init: B, f: F) -> B where Self: Sized, F: FnMut(B, Self::Item) -> B",
        summary: "从初始值开始，依次把累计结果和下一个元素传给闭包。迭代结束后返回最终结果。空迭代器直接返回初始值。",
        keywords: "累加 累积 归约 折叠 reduce 求和",
        code: r#"fn main() {
    let value = [4, 2, 1].into_iter()
        .fold(0, |acc, digit| acc * 10 + digit);
    println!("{value}");
}"#,
        href: "iter/trait.Iterator.html#method.fold",
    },
    Api {
        group: "迭代器",
        path: "std::iter::Iterator::enumerate",
        signature: "fn enumerate(self) -> Enumerate<Self> where Self: Sized",
        summary: "给每一项附加一个从 0 开始的 usize 序号。先筛选再编号时，序号对应筛选后的顺序。若想保留原位置，可以先编号再筛选。",
        keywords: "索引 遍历 序号 下标 编号 循环",
        code: r#"fn main() {
    for (i, name) in ["甲", "乙"].iter().enumerate() {
        println!("第 {} 名是 {name}", i + 1);
    }
}"#,
        href: "iter/trait.Iterator.html#method.enumerate",
    },
    Api {
        group: "文件与路径",
        path: "std::fs::read_to_string",
        signature: "pub fn read_to_string<P: AsRef<Path>>(path: P) -> io::Result<String>",
        summary: "打开文件并将全部内容读入一个新的 String。文件不存在、权限不足或内容不是有效的 UTF-8 时会返回错误。在 Playground 中可用 main.rs 读取当前示例。",
        keywords: "读取文件 文本 文件系统 UTF-8 IO 只读",
        code: r#"fn main() -> std::io::Result<()> {
    let source = std::fs::read_to_string("main.rs")?;
    println!("示例共 {} 行", source.lines().count());
    Ok(())
}"#,
        href: "fs/fn.read_to_string.html",
    },
    Api {
        group: "文件与路径",
        path: "std::io::Read::read_to_string",
        signature: "fn read_to_string(&mut self, buf: &mut String) -> io::Result<usize>",
        summary: "从当前读入位置一直读到结尾，把 UTF-8 文本追加到现有字符串，返回新增的字节数。若输入流一直没有结束，调用可能持续等待。",
        keywords: "输入输出 读取 数据流 字节 缓冲区 UTF-8",
        code: r#"use std::io::Read;

fn main() -> std::io::Result<()> {
    let mut source = "Rust".as_bytes();
    let mut text = String::from("你好，");
    let n = source.read_to_string(&mut text)?;
    println!("{text}，读入 {n} 字节");
    Ok(())
}"#,
        href: "io/trait.Read.html#method.read_to_string",
    },
    Api {
        group: "文件与路径",
        path: "std::path::Path::file_name",
        signature: "pub fn file_name(&self) -> Option<&OsStr>",
        summary: "取得路径末尾的普通文件名或目录名，无需访问文件系统。根路径或以父目录组件 .. 结尾的路径返回 None。",
        keywords: "文件名 目录名 路径解析 basename OsStr",
        code: r#"use std::path::Path;

fn main() {
    let path = Path::new("src/main.rs");
    println!("{:?}", path.file_name());
}"#,
        href: "path/struct.Path.html#method.file_name",
    },
    Api {
        group: "文件与路径",
        path: "std::path::Path::extension",
        signature: "pub fn extension(&self) -> Option<&OsStr>",
        summary: "提取文件名最后一个点之后的部分。archive.tar.gz 返回 gz，仅有一个前导点的 .gitignore 没有扩展名，返回 None。",
        keywords: "文件后缀 扩展名 路径解析 后缀名 OsStr",
        code: r#"use std::path::Path;

fn main() {
    for file in ["archive.tar.gz", ".gitignore"] {
        println!("{:?}", Path::new(file).extension());
    }
}"#,
        href: "path/struct.Path.html#method.extension",
    },
    Api {
        group: "线程与同步",
        path: "std::thread::spawn",
        signature: "pub fn spawn<F, T>(f: F) -> JoinHandle<T> where F: FnOnce() -> T + Send + 'static, T: Send + 'static",
        summary: "在新线程中执行闭包，立即返回线程句柄。调用 join 等待线程结束并取得结果。丢弃句柄会让线程分离，此后就不能再用它等待结果。",
        keywords: "并发 多线程 新建线程 等待 join move",
        code: r#"use std::thread;

fn main() {
    let values = vec![1, 2, 3];
    let task = thread::spawn(move || values.iter().sum::<i32>());
    println!("合计 {}", task.join().unwrap());
}"#,
        href: "thread/fn.spawn.html",
    },
    Api {
        group: "线程与同步",
        path: "std::sync::Arc::new",
        signature: "pub fn new(data: T) -> Arc<T>",
        summary: "把值放入堆上的原子引用计数指针。Arc::clone 共享同一个值并增加强引用计数。需要跨线程修改内容时，可在 Arc 中放入 Mutex 等同步类型。",
        keywords: "共享所有权 智能指针 引用计数 多线程 clone",
        code: r#"use std::sync::Arc;

fn main() {
    let owner = Arc::new(String::from("共享数据"));
    let reader = Arc::clone(&owner);
    println!("{reader}，持有者 {}", Arc::strong_count(&owner));
}"#,
        href: "sync/struct.Arc.html#method.new",
    },
    Api {
        group: "线程与同步",
        path: "std::sync::Mutex::lock",
        signature: "pub fn lock(&self) -> LockResult<MutexGuard<'_, T>>",
        summary: "等待获得互斥锁，并返回访问内部值的守卫。守卫离开作用域时解锁。若之前的持有线程在加锁期间发生 panic，可能返回中毒错误。",
        keywords: "互斥锁 加锁 解锁 并发 守卫 同步 死锁",
        code: r#"use std::sync::Mutex;

fn main() {
    let count = Mutex::new(0);
    {
        let mut guard = count.lock().unwrap();
        *guard += 1;
    }
    println!("{}", *count.lock().unwrap());
}"#,
        href: "sync/struct.Mutex.html#method.lock",
    },
    Api {
        group: "时间",
        path: "std::time::Duration::from_millis",
        signature: "pub const fn from_millis(millis: u64) -> Duration",
        summary: "用整数毫秒数构造一段非负时长。as_secs 只返回整秒部分，使用 subsec_millis 可以取得剩余的毫秒数。",
        keywords: "时间间隔 时长 秒 毫秒 单位换算",
        code: r#"use std::time::Duration;

fn main() {
    let delay = Duration::from_millis(1250);
    println!("{} 秒 {} 毫秒", delay.as_secs(), delay.subsec_millis());
}"#,
        href: "time/struct.Duration.html#method.from_millis",
    },
    Api {
        group: "时间",
        path: "std::time::Duration::checked_add",
        signature: "pub const fn checked_add(self, rhs: Duration) -> Option<Duration>",
        summary: "将两段时长相加。如果结果超出 Duration 的可表示范围，返回 None。调用方可以显式选择溢出时的处理方式。",
        keywords: "时间间隔 加法 溢出检查 时长",
        code: r#"use std::time::Duration;

fn main() {
    let second = Duration::from_secs(1);
    println!("{:?}", second.checked_add(second));
    println!("{:?}", Duration::MAX.checked_add(second));
}"#,
        href: "time/struct.Duration.html#method.checked_add",
    },
    Api {
        group: "整数",
        path: "std::primitive::usize::is_multiple_of",
        signature: "pub const fn is_multiple_of(self, rhs: usize) -> bool",
        summary: "判断当前数是否为 rhs 的整数倍。即使 rhs 为 0 也能安全调用，此时只有当前数同样为 0 才返回 true。",
        keywords: "整除 倍数 余数 除数为零 判断",
        code: r#"fn main() {
    println!("{}", 12_usize.is_multiple_of(4));
    println!("{}", 12_usize.is_multiple_of(0));
    println!("{}", 0_usize.is_multiple_of(0));
}"#,
        href: "primitive.usize.html#method.is_multiple_of",
    },
    Api {
        group: "整数",
        path: "std::primitive::usize::bit_width",
        signature: "pub const fn bit_width(self) -> u32",
        summary: "计算表示当前无符号整数需要的最少二进制位数。前导零不计入宽度，输入 0 返回 0。此方法从 Rust 1.97 起可用。",
        keywords: "位运算 字长 比特 二进制 位宽 1.97.0",
        code: r#"fn main() {
    for n in [0_usize, 7, 8] {
        println!("{n:b} 需要 {} 位", n.bit_width());
    }
}"#,
        href: "primitive.usize.html#method.bit_width",
    },
    Api {
        group: "整数",
        path: "std::primitive::usize::checked_next_multiple_of",
        signature: "pub const fn checked_next_multiple_of(self, rhs: usize) -> Option<usize>",
        summary: "向上取整到不小于当前数的最小 rhs 倍数。当前数恰好是倍数时保持不变。若 rhs 是 0 或结果溢出则返回 None。",
        keywords: "整除 倍数 对齐 向上取整 溢出",
        code: r#"fn main() {
    for size in [13_usize, 16, usize::MAX] {
        println!("{:?}", size.checked_next_multiple_of(8));
    }
}"#,
        href: "primitive.usize.html#method.checked_next_multiple_of",
    },
];
