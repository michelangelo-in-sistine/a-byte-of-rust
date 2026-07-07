# 第 03 章 第一步

## 本章目标

- 用 `cargo` 创建你的第一个正式项目
- 了解 Cargo 项目结构 (Cargo.toml, src/, target/)
- 掌握 `cargo build` / `run` / `check` 三大命令
- 玩转 `println!` 宏的格式化输出
- 学会 Rust 的三种注释
- 第一次使用 `rustfmt` 和 `clippy`

> **前置知识**: 已完成第 2 章, 终端中 `cargo --version` 有正确输出.

## 为什么用 cargo, 不直接 rustc

上一章我们用了 `rustc` 直接编译单个 `.rs` 文件, 简单但很快就不够用. 真实项目会:

- 有多个源文件
- 依赖第三方库 (类似 `pip install` / `npm install`)
- 需要区分 `dev` / `release` 构建
- 要运行测试
- 要生成文档

`cargo` 帮你做这一切. **99% 的 Rust 开发都用 cargo**, 直接调 `rustc` 只适合临时试一两行代码.

## 第一个 cargo 项目

打开终端, 选一个工作目录 (例如 `~/projects`), 运行:

```sh
cargo new hello_cargo
cd hello_cargo
```

`cargo new` 会创建如下结构:

```
hello_cargo/
├── Cargo.toml          # 项目清单, 类似 package.json / pyproject.toml
├── .gitignore          # 自动忽略 /target
└── src/
    └── main.rs         # 默认入口
```

**案例 (保存为 `examples/ch03/01_hello_cargo.rs`):**

```rust
// examples/ch03/01_hello_cargo.rs
// Rust 2024 edition
// 这是 `cargo new hello_cargo` 后 src/main.rs 的标准内容

fn main() {
    println!("Hello, world!");
}
```

### 运行

```sh
cargo run
```

**输出:**

```
   Compiling hello_cargo v0.1.0 (./hello_cargo)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.50s
     Running `target/debug/hello_cargo`
Hello, world!
```

**它是如何工作的**

- `cargo run` 默认走两步: 编译 + 运行. 第一次会编译所有依赖, 之后增量编译
- 编译产物在 `target/debug/hello_cargo` (Linux/macOS) 或 `target\debug\hello_cargo.exe` (Windows)
- `dev` profile 是开发模式, 编译快但运行慢. `cargo run --release` 是发布模式, 编译慢但运行快 10-100 倍

### 单独编译 / 检查

| 命令 | 作用 | 是否运行产物 |
|------|------|------|
| `cargo build` | 编译, 生成可执行文件 | ❌ 只编译 |
| `cargo run` | 编译 + 运行 | ✅ |
| `cargo check` | 类型检查, 不生成机器码 | ❌ 速度最快 |

> **提示**: 编辑代码时, IDE 内部一般用 `cargo check` (而不是 `build`), 这样能瞬间反馈类型错误, 不需要真的编译.

## Cargo.toml 详解

打开 `Cargo.toml`, 你会看到:

```toml
[package]
name = "hello_cargo"
version = "0.1.0"
edition = "2024"

# 详见 https://doc.rust-lang.org/cargo/

[dependencies]
# 这里列依赖, 例如:
# serde = "1.0"
# tokio = { version = "1", features = ["full"] }
```

- `[package]`: 项目元数据 (name / version / edition / authors / license)
- `[dependencies]`: 运行时依赖
- `[dev-dependencies]`: 仅测试 / 示例 / benchmark 用到的依赖
- `[profile.*]`: 构建配置 (dev / release / 自定义)

> **注意**: `edition` 一旦设定, 通常整个项目生命周期不再改变. 它代表你承诺使用的 Rust 语言版本. 不同 edition 之间基本向后兼容, 极少数情况有破坏性变更.

## println! 进阶

`println!` 是新手最常用的宏, 看似简单, 实际功能强大.

**案例 (保存为 `examples/ch03/02_println_demo.rs`):**

```rust
// examples/ch03/02_println_demo.rs
// Rust 2024 edition

fn main() {
    // 基本打印
    println!("Hello, world!");

    // 多参数 (按顺序填入 {})
    println!("{} + {} = {}", 1, 2, 3);

    // 位置参数: {1} {0} 表示用第二个/第一个参数
    println!("{1} 在 {0} 之前", "前", "后");

    // 命名参数
    println!("{name} 今年 {age} 岁", name = "小明", age = 18);

    // Debug 输出 {:?} (需要类型实现 Debug)
    let arr = [1, 2, 3];
    println!("arr = {:?}", arr);

    // 十六进制 / 二进制 / 八进制 / 指针
    println!("十六进制: {:x}", 255);    // ff
    println!("二进制:   {:b}", 10);     // 1010
    println!("八进制:   {:o}", 8);       // 10

    // 宽度对齐 (左对齐 <, 右对齐 >, 居中 ^)
    println!("[{:<10}]", "左");   // [左        ]
    println!("[{:>10}]", "右");   // [        右]
    println!("[{:^10}]", "中");   // [    中    ]
    println!("[{:*^10}]", "中");  // [****中****]

    // 精度 (浮点数)
    println!("圆周率: {:.3}", 3.14159265);   // 3.142

    // 输出到 stderr
    eprintln!("[错误] 这条输出到 stderr");
}
```

**它是如何工作的**

| 占位符 | 作用 | 备注 |
|--------|------|------|
| `{}` | 调用 `Display` trait, 给人看 | 默认 |
| `{:?}` | 调用 `Debug` trait, 给程序员看 | 调试用 |
| `{:#?}` | Debug 但带换行缩进 | 适合结构体 |
| `{:p}` | 指针地址 | 调试用 |
| `{:x}` / `{:X}` | 十六进制, 小写 / 大写 | |
| `{:b}` / `{:o}` | 二进制 / 八进制 | |
| `{:<10}` | 左对齐, 宽度 10 | `<` / `>` / `^` |
| `{:.3}` | 浮点保留 3 位小数 | |
| `{1} {0}` | 位置参数, 跳过前 0 个 | 适合重复 |
| `{name}` | 命名参数 | 自解释 |

> **提示**: `eprintln!` 把内容输出到 **stderr** (标准错误), 而不是 stdout. 调试日志、错误信息应该用 `eprintln!` / `eprint!`, 这样在 `cargo run > out.txt` 时不会和正常输出混在一起.

> **警告**: `println!("{x}")` 这种"捕获同名变量"的语法 (Rust 1.58+) 只能捕获**当前作用域**里同名的局部变量. 不可以写成 `println!("{arr.len()}")` 这种带表达式的形式 —— 这种"表达式捕获"在 Rust 2024 edition 中已经稳定, 但请注意它仍然是宏展开, 不是字面插值.

## 注释

Rust 支持三种注释:

| 类型 | 语法 | 用途 | 提取工具 |
|------|------|------|---------|
| 单行 | `// ...` | 解释下面一行 | 无 |
| 多行 | `/* ... */` | 注释大段 / 临时屏蔽 | 无 |
| 文档 | `/// ...` 或 `//! ...` | API 文档 | `cargo doc` |

**案例 (保存为 `examples/ch03/03_comments.rs`):**

```rust
// examples/ch03/03_comments.rs
// Rust 2024 edition

//! 这是一个 crate 级的文档注释 (内层 //!).
//! 通常放在 lib.rs 或 main.rs 的最顶部.
//! `cargo doc` 会把它显示在 crate 文档的首页.

/// 计算两个数的和 (文档注释, 三个斜杠)
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    // 单行注释
    let x = 5; // 行尾注释

    /*
     * 多行注释
     */
    let y = 10;

    let z = x + y;
    println!("{} + {} = {}", x, y, z);
}
```

**它是如何工作的**

- `//` 普通注释, 不进文档
- `/* */` 多行注释, 不进文档
- `///` 文档注释, 给"下一个 item"写文档
- `//!` 文档注释, 给"当前 item (crate / 模块)"写文档

> **提示**: `///` + Markdown 是 Rust 文档的标准. 文档代码块 (```` ``` ````) 还会被 `cargo test` 实际运行 (文档测试), 是非常实用的功能, 第 16 章会详细讲.

## rustfmt: 终结缩进争论

```sh
cargo fmt
```

一键格式化整个项目, 缩进 / 空行 / 命名全部按 [Rust 官方风格](https://doc.rust-lang.org/style-guide/) 来. 类似 `gofmt` / `prettier --write`, **没有配置项值得争论**.

> **提示**: 建议在保存时自动运行 `cargo fmt`. VS Code 装 `rust-analyzer` 后默认会提示安装 `rust-analyzer` 扩展用于格式化; 或者设置 `editor.formatOnSave: true` + 让 rust-analyzer 接管 Rust 文件.

## clippy: 你的第一位代码审查员

```sh
cargo clippy
```

clippy 包含上百条 lint 规则, 会指出:

- 不规范的命名
- 没用上的变量
- 可以更地道的写法
- 可能的 bug 模式 (例如 `unwrap()` 在生产代码中)

> **示例 clippy 输出**:
>
> ```text
> warning: this `if let` may be rewritten with a `let..else`
>   --> src/main.rs:5:5
>   |
> 5 |     if let Some(x) = opt {
>   |     ^^^^^^^^^^^^^^^^^^ help: try: `let Some(x) = opt else { return; };`
>   |
>   = help: for further information visit ...
>   = note: `#[warn(clippy::if_let_else)]` enabled
> ```

养成习惯: **写完一段代码, 先 `cargo fmt`, 再 `cargo clippy`, 修复所有警告, 再 `cargo test`**. 这是 Rust 社区的默认工作流.

## 完整工作流示例

```sh
cargo new my_app
cd my_app

# 1. 编辑 src/main.rs

cargo check                 # 快速类型检查
cargo run                   # 跑一遍看输出
cargo fmt                   # 格式化
cargo clippy                # 检查警告
cargo test                  # 跑测试
cargo build --release       # 出发布版
```

> **提示**: 这六条命令是 Rust 日常开发的核心, 形成肌肉记忆后会极大提升效率.

## 小结

本章我们:

- 用 `cargo new` 创建第一个正式项目, 了解了 `Cargo.toml` 的基本结构
- 掌握了 `cargo build` / `run` / `check` 三大命令
- 深入 `println!`, 学会了格式化占位符 (`{}`, `{:?}`, 宽度, 精度, 命名参数)
- 区分了三种注释 (`//` / `/* */` / `///`)
- 第一次使用 `cargo fmt` 和 `cargo clippy`

下一章我们将进入**基础语法**: 变量, 类型, 函数, 字符串, 为后续学习所有权打下基础.

## 动手试一试

1. **Hello Yourself**: 用 `cargo new greetings` 创建一个项目, 修改 `main.rs` 让它输出 `Hello, <你的名字>!`, 用 `cargo run` 运行
2. **格式化练习**: 故意把 `main.rs` 写得很乱 (随意缩进, 多余空行, 不规范命名), 然后运行 `cargo fmt`, 看格式化前后的差异
3. **clippy 入门**: 在 `main.rs` 里写一段 `let x = 5;` (后续未使用), 运行 `cargo clippy`, 看 clippy 怎么提示
4. **debug 输出**: 用 `{:?}` 打印一个 `[i32; 3]` 数组, 改用 `{:#?}` 看差异
5. **(挑战)** 写一个程序打印当前路径 (`std::env::current_dir()`), 输出形如 `当前目录: /home/.../my_app`