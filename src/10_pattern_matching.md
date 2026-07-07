# 第 10 章 模式匹配

## 本章目标

- 深入掌握 `match` 表达式的各种**模式语法**
- 学会**解构** struct, enum, tuple, 数组
- 掌握**守卫 (guard)** 和**绑定 (@)**
- 学会 `if let` / `while let` / `let-else` 的高级用法

> **前置知识**: 已完成第 6 章控制流, 第 9 章结构体与枚举.

## 什么是模式

模式 (pattern) 是 Rust 中**匹配数据结构形状**的语法, 出现在很多地方:

- `match` 分支
- `if let`, `while let`
- `let` 绑定 (`let (x, y) = (1, 2);`)
- 函数参数 (`fn f((x, y): (i32, i32))`)
- `for` 循环 (`for (i, v) in arr.iter().enumerate()`)

## match 模式种类

### 1. 字面量模式

```rust
match x {
    1 => println!("一"),
    2 => println!("二"),
    _ => println!("其他"),
}
```

### 2. 范围模式

```rust
match n {
    0..=9 => println!("单位数"),
    10..=99 => println!("两位数"),
    _ => println!("更大"),
}
```

> **`..=` 包含端点**, `..` 不含. 范围模式只能用于**整数和字符**.

### 3. 多模式 `|`

```rust
match n {
    1 | 2 | 3 => println!("小"),
    4..=6 => println!("中"),
    _ => println!("大"),
}
```

### 4. 通配 `_`

匹配任何值, **不绑定**:

```rust
match opt {
    Some(v) => println!("有: {}", v),
    _ => {},   // 不绑定
}
```

> **下划线开头的变量** (`_unused`) 也不会产生未使用警告.

### 5. 变量绑定

```rust
match n {
    x => println!("绑定到 x = {}", x),   // x 绑定到 n
}
```

### 6. 守卫 (Guard) `if 条件`

```rust
match pair {
    (x, y) if x == y => println!("相等"),
    (x, y) if x + y == 0 => println!("和为 0"),
    (x, _) if x > 0 => println!("x > 0: x = {}", x),
    _ => println!("其他"),
}
```

> **守卫 vs 模式**: 守卫允许运行时条件, 模式只在结构上匹配.

### 7. 绑定 `@`

同时匹配和绑定:

```rust
match n {
    x @ 1..=9 => println!("单位数: {}", x),  // 匹配 1-9 同时绑定到 x
    x => println!("其他: {}", x),
}
```

**案例 (保存为 `examples/ch10/01_match_patterns.rs`):**

```rust
// examples/ch10/01_match_patterns.rs
// Rust 2024 edition

#[derive(Debug)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(String),
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("州: {}", state);
            25
        }
    }
}

fn main() {
    println!("c1 = {} 美分", value_in_cents(Coin::Penny));
    println!("c2 = {} 美分", value_in_cents(Coin::Quarter("Alaska".to_string())));

    let n = 3;
    match n {
        1 | 2 | 3 => println!("小 (1-3)"),
        4..=6 => println!("中 (4-6)"),
        _ => println!("其他"),
    }

    let pair = (2, -3);
    match pair {
        (x, y) if x == y => println!("相等: ({}, {})", x, y),
        (x, y) if x + y == 0 => println!("和为 0: ({}, {})", x, y),
        (x, _) if x > 0 => println!("x > 0: x={}", x),
        _ => println!("其他"),
    }

    let n: i32 = 5;
    match n {
        x @ 1..=9 => println!("单位数: {}", x),
        x => println!("其他: {}", x),
    }
}
```

## 解构 (Destructuring)

### 解构 struct

```rust
struct Point { x: i32, y: i32, z: i32 }
let p = Point { x: 1, y: 2, z: 3 };

let Point { x, y, z } = p;       // 解构
let Point { x: a, y: b, .. } = p;  // 重命名 + 忽略其余
```

### 解构 enum

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

match msg {
    Message::Quit => {},
    Message::Move { x, y } => {},
    Message::Write(s) => {},
    Message::ChangeColor(r, g, b) => {},
}
```

### 解构元组 / 数组

```rust
let tup = (1, 2, 3);
let (a, b, c) = tup;

let arr = [10, 20, 30];
let [x, y, z] = arr;
```

### 嵌套解构

```rust
let ((a, b), Point { x, y }) = ((1, 2), Point { x: 3, y: 4 });
```

**案例 (保存为 `examples/ch10/02_destructuring.rs`):**

```rust
// examples/ch10/02_destructuring.rs
// Rust 2024 edition

struct Point { x: i32, y: i32, z: i32 }

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn main() {
    let p = Point { x: 1, y: 2, z: 3 };
    let Point { x, y, z } = p;
    println!("p = ({}, {}, {})", x, y, z);

    let msgs = [
        Message::Quit,
        Message::Move { x: 1, y: 2 },
        Message::Write("hi".to_string()),
        Message::ChangeColor(255, 0, 0),
    ];
    for m in &msgs {
        match m {
            Message::Quit => println!("退出"),
            Message::Move { x, y } => println!("移动到 ({}, {})", x, y),
            Message::Write(s) => println!("写: {}", s),
            Message::ChangeColor(r, g, b) => println!("颜色 ({}, {}, {})", r, g, b),
        }
    }

    let tup = (1, 2, 3);
    let (a, b, c) = tup;
    println!("a={}, b={}, c={}", a, b, c);

    let arr = [10, 20, 30];
    let [x, y, z] = arr;
    println!("x={}, y={}, z={}", x, y, z);

    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("弹出: {}", top);
    }
}
```

## if let / while let / let-else

### if let: 单分支 match 的简写

```rust
let some = Some(5);

// 啰嗦
match some {
    Some(v) => println!("{}", v),
    _ => {},
}

// 简洁
if let Some(v) = some {
    println!("{}", v);
}
```

### while let: 循环直到不匹配

```rust
let mut stack = vec![1, 2, 3];
while let Some(top) = stack.pop() {
    println!("弹出: {}", top);
}
```

### let-else: 不匹配就早退 (Rust 1.65+)

```rust
// 不匹配时必须 panic / return / break / continue
let n: i32 = s.parse().map_err(|e| e.to_string())?;
let n = n > 0 else { return Err("需要正数".to_string()); };
```

> **let-else 必须用发散值** (never type `!`): `return` / `break` / `continue` / `panic!`.

## 模式语法速查

| 模式 | 含义 |
|------|------|
| 字面量 | `1`, `"hi"`, `true` |
| 范围 | `1..=9` |
| 多模式 | `1 \| 2 \| 3` |
| 通配 | `_` |
| 变量 | `x` (绑定) |
| 引用 | `&v` |
| 解构 struct | `Point { x, y }` |
| 解构 tuple | `(a, b)` |
| 解构 enum | `Some(v)`, `Move { x, y }` |
| 守卫 | `x if x > 0` |
| 绑定 | `x @ 1..=9` |
| 剩余 | `..` (在 struct / tuple 中) |

## 小结

本章我们:

- 掌握了**模式**这一 Rust 核心概念, 出现在多处
- 学会了 **7 种模式**: 字面量, 范围, 多模式, 通配, 变量, 守卫, 绑定
- 掌握了**解构**语法: struct, enum, tuple, 数组, 嵌套
- 学会了 `if let` / `while let` / `let-else` 三大简写
- 了解了**穷尽性检查**是 Rust 安全性的重要保证

下一章**模块与 Crate** 介绍 Rust 的代码组织方式: 怎么把一个文件拆成多个, 怎么用 `mod` / `use` / `pub`, 怎么引入第三方 crate.

## 动手试一试

1. **季节分类**: 给定月份 (1-12), 用 `match` + 范围模式输出季节
2. **结构体解构**: 写一个 `Point { x, y, z }`, 解构出 `x`, `y`, 并用 `..` 忽略 `z`
3. **if let 链**: 给定 `Option<Vec<i32>>`, 用 `if let` + `match` 嵌套, 打印"非空且首元素 > 0"
4. **let-else 改写**: 把之前手写的 `if n > 0 { ... } else { return Err(...) }` 改写成 `let-else`
5. **(挑战)** 实现一个函数 `describe_number(n: i32) -> &'static str`, 综合运用字面量, 范围, 守卫, 绑定 (例如: `0..=9` 单位数, `10..=99` 两位数, `n @ 100..=999` 三位数带值)