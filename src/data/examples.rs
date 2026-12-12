//! Built-in Playground snippets. Their titles are also persistent draft identifiers.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Example {
    pub title: &'static str,
    pub code: &'static str,
}

pub const HELLO: Example = Example {
    title: "Hello, Rust!",
    code: r#"fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

fn main() {
    let names = ["Rust", "Ferris", "世界"];

    for name in names {
        println!("{}", greet(name));
    }
}"#,
};

pub const SCRATCH: Example = Example {
    title: "自由练习",
    code: "fn main() {\n    \n}",
};

const FEATURED: &[Example] = &[
    Example {
        title: "变量与可变性",
        code: r#"fn main() {
    let mut count = 2;
    count += 1;
    let count = format!("{count} 条消息");
    println!("{count}");
}"#,
    },
    Example {
        title: "所有权与移动",
        code: r#"fn main() {
    let original = String::from("草稿");
    let saved = original.clone();
    let mut draft = original;
    draft.push_str("第二版");
    println!("{saved} → {draft}");
}"#,
    },
    Example {
        title: "引用与借用",
        code: r#"fn finish(text: &mut String) {
    text.push('。');
}

fn main() {
    let mut text = String::from("已保存");
    finish(&mut text);
    println!("{text}");
}"#,
    },
    Example {
        title: "结构体与方法",
        code: r#"struct Timer {
    minutes: u32,
    remaining: u32,
}

impl Timer {
    fn seconds(&self) -> u32 {
        self.minutes * 60 + self.remaining
    }
}

fn main() {
    let timer = Timer { minutes: 2, remaining: 5 };
    println!("{} 秒", timer.seconds());
}"#,
    },
    Example {
        title: "枚举与模式匹配",
        code: r#"fn greet(names: &[&str]) {
    match names.first() {
        Some(name) => println!("你好，{name}！"),
        None => println!("还没有访客"),
    }
}

fn main() {
    greet(&["小满", "小雨"]);
    greet(&[]);
}"#,
    },
    Example {
        title: "Result 与错误处理",
        code: r#"use std::num::ParseIntError;

fn minutes(input: &str) -> Result<u32, ParseIntError> {
    let hours = input.parse::<u16>()?;
    Ok(u32::from(hours) * 60)
}

fn main() {
    for input in ["2", "半"] {
        match minutes(input) {
            Ok(n) => println!("{n} 分钟"),
            Err(e) => println!("请输入整数（{e}）"),
        }
    }
}"#,
    },
    Example {
        title: "迭代器与集合转换",
        code: r#"fn main() {
    let squares: Vec<_> = [1, 2, 3, 4, 5]
        .into_iter()
        .filter(|n| n % 2 == 0)
        .map(|n| n * n)
        .collect();
    println!("{squares:?}");
}"#,
    },
    Example {
        title: "线程与任务结果",
        code: r#"use std::thread;

fn main() {
    let data = vec![10, 20, 30];
    let task = thread::spawn(move || {
        data.into_iter().sum::<i32>()
    });
    match task.join() {
        Ok(total) => println!("总和为 {total}"),
        Err(_) => println!("计算线程异常退出"),
    }
}"#,
    },
];

pub fn examples() -> impl Iterator<Item = Example> {
    std::iter::once(HELLO).chain(FEATURED.iter().copied())
}
