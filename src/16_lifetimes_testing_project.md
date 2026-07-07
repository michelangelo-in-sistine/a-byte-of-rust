# 第 16 章 生命周期、测试与项目

## 本章目标

- 理解**借用检查器**背后的**生命周期**概念
- 掌握生命周期**注解** `'a` 语法
- 学会**单元测试**, **集成测试**, **文档测试**
- 用一个迷你 CLI 工具**汇总**前 15 章内容

> **前置知识**: 已完成第 1 - 15 章. 本章是主教程的收官.

> **难度**: ★★★. 生命周期是 Rust 最"玄"的概念, 需要时间消化.

## 为什么需要生命周期

第 8 章我们写过一个会编译失败的 `longest`:

```rust
fn longest(x: &str, y: &str) -> &str {   // 错误: missing lifetime specifier
    if x.len() > y.len() { x } else { y }
}
```

编译器不知道返回的引用指向 `x` 还是 `y`, 因此无法判断它的**有效范围** (生命周期). 生命周期注解告诉编译器: "返回的引用与输入中**活得更短**的那个同步".

## 生命周期注解 'a

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
```

> **`< 'a >`**: 声明一个生命周期参数 `'a`.
> **`&'a str`**: 引用, 生命周期为 `'a`.
> **含义**: 返回的引用与 `x` / `y` 中生命周期**较短**的那个一致.

```rust
let s1 = String::from("Rust");
let result;
{
    let s2 = String::from("C++");
    result = longest(&s1, &s2);  // 错误! s2 在内部作用域
}
println!("{}", result);   // s2 已 drop, result 悬垂
```

## 多个生命周期

```rust
fn first_word<'a>(s: &'a str) -> &'a str {
    let bytes = s.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b' ' { return &s[..i]; }
    }
    s
}
```

## 结构体中的生命周期

当结构体**持有引用**时, 必须标注生命周期:

```rust
#[derive(Debug)]
struct StrSplit<'a> {
    haystack: &'a str,
    delimiter: char,
}

impl<'a> StrSplit<'a> {
    fn new(haystack: &'a str, delimiter: char) -> Self {
        StrSplit { haystack, delimiter }
    }
}
```

> **含义**: `StrSplit` 不能比它持有的 `&str` 活得更久.

## 'static 生命周期

`'static` 是**最长的**生命周期, 等于程序整个运行期:

```rust
let s: &'static str = "我是字面量";   // 字面量存储在程序二进制中, 永远有效
```

> **常见用法**:
> - 字符串字面量: `"hello"` -> `&'static str`
> - 静态变量: `static X: i32 = 42;`
> - 线程间共享数据 (`thread::spawn` 要求的 `'static` 约束)

> **警告**: 不要**滥用** `'static`. 它本质上要求"整个程序都有效", 大多数情况用普通生命周期即可.

## 生命周期省略规则 (Elision)

很多情况, 编译器能**自动**推断生命周期, 你不用写 `'a`:

1. 每个引用参数**单独**获得一个生命周期
2. 如果只有**一个**输入生命周期, 它赋给**所有输出**引用
3. 如果有 `&self` / `&mut self`, 输出引用获得 `self` 的生命周期

```rust
fn len(s: &str) -> usize { s.len() }
// 等价于: fn len<'a>(s: &'a str) -> usize

fn first(s: &str) -> &str { &s[0] }
// 等价于: fn first<'a>(s: &'a str) -> &'a str
```

> **当规则不适用时**, 必须**显式**标注.

**案例 (保存为 `examples/ch16/01_lifetimes.rs`):**

```rust
// examples/ch16/01_lifetimes.rs
// Rust 2024 edition

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

#[derive(Debug)]
struct StrSplit<'a> {
    haystack: &'a str,
    delimiter: char,
}

impl<'a> StrSplit<'a> {
    fn new(haystack: &'a str, delimiter: char) -> Self {
        StrSplit { haystack, delimiter }
    }

    fn next_split(&mut self) -> Option<&'a str> {
        if let Some(pos) = self.haystack.find(self.delimiter) {
            let prefix = &self.haystack[..pos];
            self.haystack = &self.haystack[pos + self.delimiter.len_utf8()..];
            Some(prefix)
        } else if !self.haystack.is_empty() {
            let s = self.haystack;
            self.haystack = "";
            Some(s)
        } else {
            None
        }
    }
}

fn main() {
    let s1 = String::from("Rust 编程");
    let s2 = "Rust";
    let result = longest(&s1, s2);
    println!("longest = {}", result);

    let text = "a,b,c,d";
    let mut splitter = StrSplit::new(text, ',');
    while let Some(part) = splitter.next_split() {
        println!("part: {}", part);
    }
}
```

## 单元测试

Rust 内置测试支持, 用 `#[test]` 标注:

```rust
fn add(a: i32, b: i32) -> i32 { a + b }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    #[should_panic]
    fn test_panic() {
        let _ = vec![1, 2, 3][99];
    }
}
```

### 常用宏

| 宏 | 作用 |
|---|---|
| `assert!(cond)` | 条件为真 |
| `assert_eq!(a, b)` | 相等 |
| `assert_ne!(a, b)` | 不等 |
| 自定义消息 | `assert!(x, "x = {}", x)` |

### 运行

```sh
cargo test                  # 全部
cargo test test_add         # 匹配 test_add
cargo test --release        # release 模式
cargo test -- --nocapture   # 显示 println 输出
```

> **`#[should_panic]`**: 测试应 panic, 否则失败.

**案例 (保存为 `examples/ch16/02_tests.rs`):**

```rust
// examples/ch16/02_tests.rs
// Rust 2024 edition

fn add(a: i32, b: i32) -> i32 { a + b }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() { assert_eq!(add(2, 3), 5); }

    #[test]
    #[should_panic]
    fn test_panic() { let _ = vec![1, 2, 3][99]; }
}
```

## 集成测试

放在 `tests/` 目录, 每个 `.rs` 文件是一个独立 crate:

```text
my_crate/
├── src/lib.rs
└── tests/
    ├── test_a.rs       # 独立集成测试
    └── test_b.rs
```

```rust
// tests/test_a.rs
use my_crate;   // 像外部用户一样用

#[test]
fn integration_test() {
    assert_eq!(my_crate::add(2, 3), 5);
}
```

## 文档测试

文档注释 `///` 里的代码块会被 `cargo test` 实际运行:

```rust
/// 将两个数相加
///
/// # 示例
///
/// ```
/// use my_crate::add;
/// assert_eq!(add(1, 2), 3);
/// ```
pub fn add(a: i32, b: i32) -> i32 { a + b }
```

> **好处**: 文档示例永远不过时, 因为每次 `cargo test` 都会跑.

## 迷你项目: CLI 工具

**案例 (保存为 `examples/ch16/03_cli_tool.rs`):**

```rust
// examples/ch16/03_cli_tool.rs
// Rust 2024 edition
// 迷你 CLI 工具: 统计文件 / stdin 的行数 / 单词数 / 字符数

use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::process;

#[derive(Debug)]
struct Config {
    files: Vec<String>,
    lines: bool, words: bool, chars: bool,
}

impl Config {
    fn from_args() -> Self { /* 解析 env::args() */ }
}

fn count<R: BufRead>(reader: R) -> io::Result<Counts> { /* ... */ }

fn main() {
    let cfg = Config::from_args();
    for file in &cfg.files { /* 打开 / 读 stdin / 统计 / 输出 */ }
}
```

> **真实项目**推荐用 `clap` crate 解析参数. 这里用 `env::args()` 简化教学.

## 小结

本章我们:

- 理解了**借用检查器**背后的**生命周期**概念
- 学会了**生命周期注解** `'a` 语法, 显式标注函数 / 结构体
- 了解了 `'static` 和**省略规则**
- 学会了**单元测试** `#[test]` + `assert!` / `assert_eq!` / `should_panic`
- 了解了**集成测试** (`tests/` 目录) 与**文档测试** (doc comment)
- 完成了一个迷你 **CLI 工具**, 串起前 15 章内容

至此, 主教程 16 章**全部完成**! 你已经掌握了 Rust 几乎所有核心概念. 附录 A1 - A3 会进阶到智能指针, 并发异步, unsafe / FFI, 第 17 章给出学习路径.

## 动手试一试

1. **生命周期函数**: 实现 `longest_with_announcement<'a>(x: &'a str, y: &'a str, ann: &str) -> &'a str`, 内部先打印公告再比较
2. **单元测试**: 给第 9 章的 `Rectangle` struct 写至少 3 个单元测试 (`area`, `can_hold`, 边界情况)
3. **文档测试**: 给一个工具函数写 `///` 文档, 含 `# 示例` 代码块, 让 `cargo test` 通过
4. **集成测试**: 在 `examples/` 项目里, 给 `count_words` (第 11 章) 写一个集成测试
5. **(挑战)** 扩展 CLI 工具, 添加 `-q` (quiet) 选项, 只输出数字不输出文件名