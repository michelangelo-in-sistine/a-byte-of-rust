# 第 12 章 错误处理

## 本章目标

- 区分**不可恢复错误** (panic) 与**可恢复错误** (Result)
- 掌握 `Result<T, E>` 的 `match` / `if let` 处理
- 学会 `?` 运算符简化错误传播
- 学会 `unwrap` / `expect` 的使用场景
- 掌握**自定义错误**与 `From` trait

> **前置知识**: 已完成第 1 - 11 章.

## 错误的两大类

| | 不可恢复 | 可恢复 |
|---|---|---|
| 触发 | `panic!` | `Result<T, E>` |
| 含义 | 程序无法继续, 终止 | 可以处理, 继续运行 |
| 适用 | bug, 不可达状态 | 文件不存在, 网络超时, 解析失败 |
| 哲学 | "发生就是 bug" | "发生是预期内的" |

## panic!: 不可恢复错误

```rust
fn main() {
    let v = vec![1, 2, 3];
    v[99];   // thread 'main' panicked at 'index out of bounds'
}
```

> **`panic!` 的代价**: 展开栈 (unwind), 清理数据, 终止进程. 适合"程序逻辑不可能到这里, 到了就是 bug"的场景.

### 显式 panic

```rust
panic!("程序崩溃, 原因: {}", msg);
```

### 何时用 `panic!`

- 不可恢复的 bug: 例如 `unwrap()` 一个 `None`
- 原型 / 测试代码, 暂时不想处理错误
- 防御性编程: 标记"理论上不可能"

> **小贴士**: 库代码**不要 panic**, 应该返回 `Result`, 让调用者决定.

## Result<T, E>: 可恢复错误

```rust
enum Result<T, E> {
    Ok(T),    // 成功, 包含 T
    Err(E),   // 失败, 包含 E
}
```

例如 `fs::read_to_string`:

```rust
fn read_file(path: &str) -> Result<String, io::Error> {
    fs::read_to_string(path)
}
```

### 显式 match 处理

```rust
match read_file("foo.txt") {
    Ok(content) => println!("内容: {}", content),
    Err(e) => match e.kind() {
        io::ErrorKind::NotFound => println!("文件不存在"),
        io::ErrorKind::PermissionDenied => println!("无权限"),
        _ => println!("其他错误: {}", e),
    },
}
```

### if let 简化

```rust
if let Ok(content) = read_file("foo.txt") {
    println!("内容: {}", content);
}
```

### unwrap / expect

```rust
let s = fs::read_to_string("foo.txt").unwrap();           // Err 时 panic
let s = fs::read_to_string("foo.txt").expect("读取失败");   // 自定义 panic 信息
```

> **何时用 unwrap**:
> - 原型 / 示例代码
> - 单元测试 (失败就是测试失败)
> - **你确定**不会失败 (例如 `from_str` 解析 "42")
>
> **生产代码慎用**, 容易 panic 终止程序.

**案例 (保存为 `examples/ch12/01_result.rs`):**

```rust
// examples/ch12/01_result.rs
// Rust 2024 edition

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 { Err(String::from("除数不能为 0")) }
    else { Ok(a / b) }
}

fn main() {
    match divide(10.0, 0.0) {
        Ok(v) => println!("= {}", v),
        Err(e) => println!("错误: {}", e),
    }

    let v = divide(10.0, 2.0).unwrap();
    println!("unwrap: {}", v);
}
```

## ? 运算符: 错误传播

在返回 `Result` 的函数中, `?` 让错误**自动提前返回**:

```rust
fn read_and_parse(path: &str) -> Result<i32, std::io::Error> {
    let s = fs::read_to_string(path)?;   // 出错则直接返回 Err
    let n: i32 = s.trim().parse().map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::InvalidData, e)
    })?;
    Ok(n)
}
```

> **关键**: `?` 要求函数返回 `Result` (或 `Option`), 否则编译失败.

### `?` 与 `Option`

```rust
fn first_vowel(s: &str) -> Option<char> {
    for c in s.chars() {
        if "aeiouAEIOU".contains(c) {
            return Some(c);
        }
    }
    None
}

fn first_vowel_of_file(path: &str) -> Option<char> {
    let s = std::fs::read_to_string(path).ok()?;   // None 时提前返回 None
    first_vowel(&s)
}
```

## 组合 Result

| 方法 | 作用 |
|------|------|
| `map(f)` | 成功值变换: `T -> U` |
| `map_err(f)` | 错误值变换: `E1 -> E2` |
| `and_then(f)` | 链式: `T -> Result<U, E>` |
| `or_else(f)` | 错误恢复: `E -> Result<T, E>` |
| `unwrap_or(default)` | 出错用默认值 |
| `unwrap_or_else(f)` | 出错用 f(E) 的值 |

```rust
let r: Result<i32, &str> = Ok(5);
let r2 = r.map(|x| x * 2);   // Ok(10)
```

## 自定义错误

实际项目通常定义自己的错误类型, 用 `enum` 表达不同情况:

**案例 (保存为 `examples/ch12/02_custom_error.rs`):**

```rust
// examples/ch12/02_custom_error.rs
// Rust 2024 edition

use std::fmt;

#[derive(Debug)]
pub enum AppError {
    Io(std::io::Error),
    Parse(String),
    OutOfRange { value: i32, min: i32, max: i32 },
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "IO 错误: {}", e),
            AppError::Parse(s) => write!(f, "解析错误: {}", s),
            AppError::OutOfRange { value, min, max } => {
                write!(f, "值 {} 超出范围 [{}, {}]", value, min, max)
            }
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AppError::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self { AppError::Io(e) }
}

fn parse_score(s: &str) -> Result<i32, AppError> {
    let n: i32 = s.parse().map_err(|_| AppError::Parse(s.to_string()))?;
    if !(0..=100).contains(&n) {
        return Err(AppError::OutOfRange { value: n, min: 0, max: 100 });
    }
    Ok(n)
}

fn main() {
    println!("parse_score(85) = {:?}", parse_score("85"));
    println!("parse_score(abc) = {:?}", parse_score("abc"));
    println!("parse_score(150) = {:?}", parse_score("150"));
}
```

### `From` trait: 让 `?` 自动转换

```rust
impl From<io::Error> for AppError {
    fn from(e: io::Error) -> Self { AppError::Io(e) }
}
```

有了 `From`, 任意 `?` 表达式中, 如果错误是 `io::Error`, 会**自动**转为 `AppError::Io`, 不需要 `map_err`.

### `Box<dyn Error>` 简化多错误类型

```rust
fn read_file_boxed(path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let s = std::fs::read_to_string(path)?;   // io::Error -> Box<dyn Error>
    let n: i32 = s.trim().parse()?;            // ParseIntError -> Box<dyn Error>
    Ok(format!("read {} chars, parsed {}", s.len(), n))
}
```

> **`Box<dyn Error>`**: 适合"错误类型不重要"的小工具. 库代码尽量用具体 enum.

## 错误处理最佳实践

1. **库代码用 `Result`**, 不 panic
2. **`?` 优于 `match` / `unwrap`**
3. **不要 `unwrap` 用户输入**: 返回 `Result` 给调用者
4. **自定义错误** 提供良好错误信息 (用 `Display`)
5. **`From` 实现**让 `?` 自动转换
6. **库 + 业务用具体 enum**, **main / 脚本可用 `Box<dyn Error>`**

## panic 还是 Result 决策树

```text
发生的情况?
├─ 程序 bug (理论上不可能) ────> panic!
└─ 预期可能 (IO, 解析, 范围) ──┬─ 库 ──> Result
                                └─ main ──> Result 或 Box<dyn Error>
```

## 小结

本章我们:

- 区分了**不可恢复** (`panic!`) 和**可恢复** (`Result`) 错误
- 学会了 `Result` 的 `match` / `if let` / `?` / `unwrap` 等处理方式
- 掌握了 `?` 运算符的**自动错误传播**
- 学会**自定义错误类型** (用 `enum` + `Display` + `Error` + `From`)
- 了解了 `Box<dyn Error>` 用于"任意错误"场景
- 知道何时 panic, 何时 Result 的**决策依据**

下一章**集合**会深入 `Vec` / `String` / `HashMap` 等常用容器, 它们是日常编程的基石.

## 动手试一试

1. **除法函数**: 实现 `safe_div(a: i32, b: i32) -> Result<i32, String>`, b=0 时返回错误
2. **文件读取**: 用 `?` 运算符实现一个读取文件第一行并 parse 为 i32 的函数
3. **unwrap 改写**: 把一个用 `match` 实现的 Result 处理改写成 `?` 链
4. **自定义错误**: 定义一个 `MathError` enum (至少 3 个变体), 实现 `Display` + `Error` + `From`
5. **(挑战)** 用 `Box<dyn Error>` 实现一个能处理**多种**错误 (io + parse + 自定义) 的函数 `multi_step(s: &str) -> Result<i32, Box<dyn Error>>`