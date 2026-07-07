# 第 09 章 结构体与枚举

## 本章目标

- 掌握 `struct` 的三种形式: 命名结构体, 元组结构体, 单元结构体
- 学会 `impl` 块与方法 (`&self`, `&mut self`, 关联函数)
- 理解 `enum` 与**带数据的枚举**
- 掌握标准库最常用的 `Option<T>`

> **前置知识**: 已完成第 1 - 8 章. 本章开始 Rust 真正的"建模"。

## 命名结构体 (Named Struct)

```rust
struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}
```

> **字段定义**: 字段名 + `:` + 类型. 整个 struct 默认不可变, 用 `let mut` 让绑定可变.

### 创建实例

```rust
let user1 = User {
    username: String::from("alice"),
    email: String::from("alice@example.com"),
    sign_in_count: 1,
    active: true,
};
```

### 字段初始化简写

当变量名与字段名相同时, 可以省略字段名:

```rust
fn build_user(email: String, username: String) -> User {
    User {
        username,     // 等同于 username: username
        email,        // 等同于 email: email
        sign_in_count: 1,
        active: true,
    }
}
```

### 更新语法 (struct update)

从一个实例创建另一个, 只改部分字段:

```rust
let user2 = User {
    email: String::from("bob@example.com"),
    ..user1   // 其它字段从 user1 拿 (注意: 被借用的字段会 move)
};
```

> **注意**: `..user1` 会**移动** `user1` 的字段, 之后 `user1.username` / `user1.email` 不可用. 但 `user1.sign_in_count` / `user1.active` (Copy) 仍可用.

## 元组结构体 (Tuple Struct)

没有字段名, 整体是一个类型. **适合做"轻量类型"**:

```rust
struct Color(i32, i32, i32);
struct Point(f64, f64, f64);

let red = Color(255, 0, 0);
let origin = Point(0.0, 0.0, 0.0);
let Color(r, g, b) = red;   // 解构
```

> **新类型模式 (newtype)**: `struct Meters(f64);` 包装基本类型, 防止误用 (Meters 与 Seconds 不会混).

## 单元结构体 (Unit Struct)

没有任何字段, **用于标记**:

```rust
struct AlwaysEqual;
let _ = AlwaysEqual;
```

常见用法: 给类型实现 trait, 但不存数据.

## 方法与关联函数

```rust
impl User {
    // 关联函数 (无 self) - 类似静态方法, 通常用作构造函数
    fn new(username: &str, email: &str) -> Self {
        Self { /* ... */ }
    }

    // &self 方法 - 不可变借用, 只读
    fn info(&self) -> String { /* ... */ }

    // &mut self 方法 - 可变借用, 可修改
    fn deactivate(&mut self) { /* ... */ }

    // self 方法 - 消费自身
    fn consume(self) { /* ... */ }
}
```

### 关键区别

- `&self`: 只读, 不夺取所有权
- `&mut self`: 可写, 不夺取所有权
- `self`: 消费, 调用后原变量失效

### 调用

```rust
let u = User::new("alice", "a@b.com");   // 关联函数用 ::
let info = u.info();                     // 方法用 .
u.deactivate();
```

### 多个 impl 块

一个类型可以有多个 `impl` 块, 适合**按 trait 或主题分组**:

```rust
impl User {
    fn new(...) -> Self { /* ... */ }
}

impl User {
    fn info(&self) -> String { /* ... */ }
}
```

**案例 (保存为 `examples/ch09/01_struct.rs`):**

```rust
// examples/ch09/01_struct.rs
// Rust 2024 edition

#[derive(Debug)]
struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

#[derive(Debug)]
struct Color(i32, i32, i32);

#[derive(Debug)]
struct AlwaysEqual;

impl User {
    fn new(username: &str, email: &str) -> Self {
        Self {
            username: username.to_string(),
            email: email.to_string(),
            sign_in_count: 1,
            active: true,
        }
    }

    fn info(&self) -> String {
        format!("{} ({})", self.username, self.email)
    }

    fn deactivate(&mut self) { self.active = false; }
}

fn main() {
    let u = User::new("bob", "bob@example.com");
    println!("u = {:?}", u);
    println!("info: {}", u.info());

    let mut u2 = User::new("c", "c@d.com");
    u2.deactivate();
    println!("active = {}", u2.active);

    let red = Color(255, 0, 0);
    println!("red = {:?}", red);

    let _ae = AlwaysEqual;
}
```

## 枚举 (Enum): 类型与值同集

Rust 的枚举比 C / Java 强大得多, **每个变体可以携带不同数据**:

```rust
enum Shape {
    Circle(f64),                       // 半径
    Rectangle(f64, f64),               // 宽, 高
    Triangle { base: f64, height: f64 },  // 命名字段
    None,
}
```

### 用 `match` 处理枚举

枚举的每个变体**必须**被 match 覆盖 (穷尽性):

```rust
match shape {
    Shape::Circle(r) => std::f64::consts::PI * r * r,
    Shape::Rectangle(w, h) => w * h,
    Shape::Triangle { base, height } => 0.5 * base * height,
    Shape::None => 0.0,
}
```

**案例 (保存为 `examples/ch09/02_enum.rs`):**

```rust
// examples/ch09/02_enum.rs
// Rust 2024 edition

#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle { base: f64, height: f64 },
    None,
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rectangle(w, h) => w * h,
            Shape::Triangle { base, height } => 0.5 * base * height,
            Shape::None => 0.0,
        }
    }
}

fn find(haystack: &str, needle: char) -> Option<usize> {
    for (i, c) in haystack.chars().enumerate() {
        if c == needle { return Some(i); }
    }
    None
}

fn main() {
    let shapes = vec![
        Shape::Circle(2.0),
        Shape::Rectangle(3.0, 4.0),
        Shape::Triangle { base: 3.0, height: 4.0 },
    ];
    for s in &shapes {
        println!("{:?} 面积 = {:.2}", s, s.area());
    }

    let s = "hello";
    if let Some(i) = find(s, 'l') {
        println!("'l' 首次出现: {}", i);
    }
}
```

## Option<T>: 替代 null

Rust **没有 null**. 用 `Option<T>` 表示"有值或无值":

```rust
enum Option<T> {
    Some(T),   // 有值, 类型 T
    None,      // 无值
}
```

> **为什么不用 null**: Tony Hoare (null 的发明者) 自己称之为"十亿美元错误". null 让所有类型都"可能是空的", 类型系统无法检测. Rust 的 `Option<T>` 强制你**在类型层面**处理"可能没有"的情况, 编译器保证不会忘记.

### Option 的常用方法

```rust
let x: Option<i32> = Some(5);

x.is_some();           // true
x.is_none();           // false
x.unwrap();            // 5 (None 时 panic)
x.unwrap_or(0);        // 5, None 时返回 0
x.map(|v| v * 2);      // Some(10)
x.and_then(|v| Some(v + 1));  // Some(6)
```

> **`unwrap` / `expect`**: 强制取出值, 失败时 panic. 适合原型, 生产代码用 `?` 或 `match` / `if let`.

## derive 宏: 自动实现常用 trait

```rust
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
struct Point { x: i32, y: i32 }
```

常用 derive:

- `Debug`: `{:?}` 格式化输出
- `Clone`: `.clone()` 深拷贝
- `Copy`: 隐式复制
- `PartialEq` / `Eq`: `==` / `!=` 比较
- `Hash`: 可哈希 (用于 `HashMap`)
- `Default`: `Default::default()` 默认值
- 第 14 章会讲的 `Display`, 第 12 章会讲的 `Error`

## 小结

本章我们:

- 掌握了**三种 struct**: 命名字段 / 元组 / 单元
- 学会了 **`impl` 块**: 关联函数 (无 self) + 方法 (`&self` / `&mut self` / `self`)
- 看到了 **struct update 语法** `..base`
- 掌握了**带数据的 enum**, 用 `match` 穷尽处理
- 学会了**最常用枚举** `Option<T>`, 替代 null
- 了解了 **`#[derive(...)]`** 自动派生常用 trait

下一章**模式匹配**会深入 `match`, 包括解构, 守卫, 多种模式语法 —— 这是 Rust 表达力最强的特性之一.

## 动手试一试

1. **Rectangle**: 定义 `struct Rectangle { width: f64, height: f64 }`, 给它实现 `area() -> f64` 和 `can_hold(&self, other: &Rectangle) -> bool`
2. **Color 元组**: 用元组结构体 `Color(u8, u8, u8)` (RGB), 实现 `new(r, g, b)` 和 `luminance() -> f64` (亮度公式: 0.299*r + 0.587*g + 0.114*b)
3. **Option 链**: 写一个函数 `parse_then_double(s: &str) -> Option<i32>`, 内部用 `s.parse().ok().map(|n| n * 2)`
4. **enum 建模**: 用 enum 建模一个简单的 HTTP 请求方法: `GET`, `POST { body: String }`, `PUT { id: u32, body: String }`, 给一个 `describe(&self) -> String` 方法
5. **(挑战)** 实现一个 `Stack<T>` struct (基于 `Vec<T>`), 支持 `push`, `pop -> Option<T>`, `peek -> Option<&T>`, `len`