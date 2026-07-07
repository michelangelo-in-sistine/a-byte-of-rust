# 第 11 章 模块与 Crate

## 本章目标

- 理解 **crate** (二进制 / 库) 和 **package** (Cargo 项目) 的关系
- 掌握 `mod` 声明模块
- 掌握 `use` 引入路径
- 掌握 `pub` 控制可见性
- 理解绝对路径 vs 相对路径
- 学会在 `Cargo.toml` 中添加依赖

> **前置知识**: 已完成第 1 - 10 章.

## Crate 与 Package

| 概念 | 含义 |
|------|------|
| **Crate** | Rust 的编译单元, 一个 `.rs` 文件或一组 `.rs` 文件, 输出 binary 或 library |
| **Binary crate** | 可执行程序, 必有 `fn main()` |
| **Library crate** | 库, 暴露 API 给其他 crate 用 |
| **Package** | 一个或多个 crate 的集合, 由 `Cargo.toml` 描述 |

```text
package: a-byte-of-rust-examples
├── src/lib.rs       (library crate root)
└── examples/*.rs    (多个 binary crate)
```

> **Crate root**: 编译器入口, 默认 `src/lib.rs` (lib) 或 `src/main.rs` (bin). 模块系统从这里开始.

## 模块 (mod): 组织代码

```rust
mod front_of_house {
    mod hosting {
        fn add_to_waitlist() { }
    }
}
```

> **`mod` 不是"导入"**: 它是**声明一个模块**, 内容就在花括号里. 也可以用 `mod xxx;` 声明**外部文件模块** (`xxx.rs` 或 `xxx/mod.rs`).

## 路径 (Path)

访问模块中的项, 有两种路径:

- **绝对路径**: 从 crate 根开始, 以 `crate::` 开头
- **相对路径**: 从当前模块开始, 用 `self::` / `super::` 或直接 `xxx::`

```rust
mod a {
    pub mod b {
        pub fn f() { }
    }
}

fn main() {
    // 绝对
    crate::a::b::f();

    // 相对 (在 main 所在的 crate 根)
    a::b::f();
}
```

## pub: 控制可见性

**默认所有项都是私有的** (只对当前模块可见). 用 `pub` 暴露:

```rust
mod front_of_house {
    pub mod hosting {           // pub 模块: 父模块可见
        pub fn add_to_waitlist() {  // pub 函数: 父模块可见
            println!("加入等待列表");
        }
        fn seat_at_table() { }      // 私有: 只在 hosting 模块内可见
    }
}
```

### 可见性规则速记

- 父模块**看不到**子模块私有项
- 子模块**看得到**父模块私有项 (受 NLL 限制)
- 兄弟模块**看不到**对方私有项
- `pub` 让项对父模块 (以及父的父...) 可见
- `pub(crate)`: 整个 crate 内可见
- `pub(super)`: 父模块可见
- `pub(self)` = 不加 pub (私有)

## use: 引入路径

`use` 把路径引入当前作用域, 之后可以直接用短名:

```rust
use std::collections::HashMap;
use std::io::{self, Write};   // io 和 Write
use std::fs::File;

let mut map = HashMap::new();
let f = File::open("foo.txt");
```

### 引入 vs 公有

- `use` 只影响**当前文件的作用域**, 不影响外部
- `pub use` 重新导出, 让外部也能用短名

```rust
pub use std::collections::HashMap;  // 重导出
```

### 常用模式

```rust
// 1. 引入模块本身 (推荐用于函数调用)
use std::collections;
let _m = collections::HashMap::new();

// 2. 引入具体项 (推荐用于 struct/enum)
use std::collections::HashMap;
let _m = HashMap::new();

// 3. 引入并重命名
use std::fmt::Result as FmtResult;
use std::io::Result as IoResult;

// 4. 通配 (谨慎)
use std::collections::*;   // 引入所有公开项
```

**案例 (保存为 `examples/ch11/01_modules.rs`):**

```rust
// examples/ch11/01_modules.rs
// Rust 2024 edition

mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() { println!("加入等待列表"); }
    }
    pub mod serving {
        pub fn serve_order() { println!("上菜"); }
    }
}

mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }
    pub fn sub(a: i32, b: i32) -> i32 { a - b }
}

use front_of_house::hosting;
use math::{add, sub as subtract};

fn main() {
    // 绝对路径
    crate::front_of_house::hosting::add_to_waitlist();

    // 相对路径 (use 后)
    hosting::add_to_waitlist();

    println!("3 + 5 = {}", add(3, 5));
    println!("10 - 4 = {}", subtract(10, 4));
}
```

## 多文件模块

当项目变大, 把模块拆到独立文件:

```text
src/
├── lib.rs           // crate 根
├── front_of_house.rs  // 文件模块
└── front_of_house/
    ├── hosting.rs
    └── serving.rs
```

`lib.rs`:

```rust
mod front_of_house;   // 告诉编译器: 在 front_of_house.rs 找

pub use crate::front_of_house::hosting;
```

`front_of_house.rs`:

```rust
pub mod hosting;
pub mod serving;
```

> **`mod xxx;` vs `mod xxx {}`**: 前者从 `xxx.rs` 加载, 后者内联定义.

## Cargo.toml 依赖

在 `Cargo.toml` 添加第三方 crate:

```toml
[dependencies]
serde = "1.0"                                # 最新 1.x
serde = { version = "1.0", features = ["derive"] }   # 带 feature
tokio = { version = "1", features = ["full"] }

[dev-dependencies]
criterion = "0.5"     # 仅测试用
```

```sh
cargo add serde       # 自动添加
cargo update          # 更新
cargo tree            # 依赖树
```

> **版本号**遵循 semver: `"1.2.3"` 相当于 `"^1.2.3"`, 允许 `>=1.2.3, <2.0.0`.

**案例 (保存为 `examples/ch11/02_crate_deps.rs`):**

```rust
// examples/ch11/02_crate_deps.rs
// Rust 2024 edition

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

pub use std::error::Error as StdError;

pub fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

pub fn write_greeting<W: Write>(mut w: W, name: &str) -> io::Result<()> {
    writeln!(w, "你好, {}!", name)
}

fn main() {
    let text = "hello world hello rust hello world";
    let counts = count_words(text);
    println!("单词计数: {:?}", counts);

    let mut buf = Vec::new();
    write_greeting(&mut buf, "Rust").unwrap();
    print!("写入缓冲区: {}", String::from_utf8(buf).unwrap());

    let p = Path::new(".");
    println!("当前路径存在: {}", p.exists());

    match fs::read_to_string("examples/Cargo.toml") {
        Ok(content) => println!("Cargo.toml 长度: {} 字节", content.len()),
        Err(e) => println!("读取失败: {}", e),
    }
}
```

## 标准库 Prelude

每个 Rust 文件**自动**引入 `std::prelude::*`, 包括:

- `Vec`, `String`, `Option`, `Result`
- `Box`, `Rc`, `Arc`
- `Clone`, `Copy`, `Debug`, `Default`, `Eq`, `Hash`, `Ord`, `PartialEq`, `PartialOrd`
- `Iterator`, `IntoIterator`
- 以及一些宏: `println!`, `format!`, `vec!`, `panic!`, `assert!` 等

> **不需要** `use std::vec::Vec;` 就能用 `Vec`.

## 模块设计原则

1. **高内聚, 低耦合**: 一个模块做一件事
2. **公开必要 API**: 默认私有, 需要才 `pub`
3. **对外稳定, 对内灵活**: `pub use` 调整导出而不破坏内部
4. **合理命名**: 模块名用 snake_case, 类型用 PascalCase

## 小结

本章我们:

- 理解了 **crate** 与 **package** 的关系
- 掌握了 **`mod` 声明模块**, 单文件内联 vs 多文件分离
- 掌握了 **`use` 引入路径**, 包括重命名和通配
- 学会了 **`pub` 控制可见性**, 包括 `pub(crate)` / `pub(super)`
- 了解了**绝对路径** vs **相对路径**的区别
- 学会了在 **`Cargo.toml` 添加依赖**, 用 `cargo add`
- 知道了 **Prelude** 自动引入了哪些常用项

下一章**错误处理**会深入 `panic!` / `Result` / `?` 运算符, 这是 Rust 程序健壮性的关键.

## 动手试一试

1. **模块嵌套**: 写一个 `mod restaurant { mod front_of_house { mod hosting { pub fn f() {} } } }`, 从 `main` 用绝对 / 相对两种方式调用 `f`
2. **pub(crate)**: 写一个 `pub(crate) fn internal_helper()`, 验证它在整个 crate 内可用
3. **use 重命名**: 用 `use std::io::Result as IoResult;` 后, 写一个返回 `IoResult<()>` 的函数
4. **多文件模块**: 实际拆分 `mod` 到独立文件, 在 `lib.rs` 用 `mod xxx;` 加载
5. **(挑战)** 实现一个 `pub mod utils { pub mod math { pub fn gcd(a: u32, b: u32) -> u32 {...} } }`, 然后在 main 中通过 `use crate::utils::math::gcd;` 调用