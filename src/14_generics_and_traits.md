# 第 14 章 泛型与 Trait

## 本章目标

- 掌握**泛型**函数 / 结构体 / 枚举
- 掌握 **trait** 定义 / 实现 / 默认方法
- 学会 **trait bound** 约束
- 了解常用 trait: `Display`, `Debug`, `Clone`, `Copy`, `PartialEq`, `Default`, `From` / `Into`
- 了解**孤儿规则**

> **前置知识**: 已完成第 1 - 13 章.

## 泛型 (Generics): 类型参数

泛型让你写"适用于多种类型"的代码, **不损失类型安全**.

### 泛型函数

```rust
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

let nums = vec![34, 50, 25, 100, 65];
let max = largest(&nums);   // T = i32

let chars = vec!['y', 'm', 'a', 'q'];
let max_c = largest(&chars);   // T = char
```

> **`T: PartialOrd + Copy`**: trait bound, 表示 T 必须实现 PartialOrd (可比较) 和 Copy (栈复制).

### 泛型结构体

```rust
struct Point<T> {
    x: T,
    y: T,
}

let p_int = Point { x: 5, y: 10 };
let p_float = Point { x: 1.0, y: 4.0 };
```

### 多泛型参数

```rust
struct Pair<T, U> {
    first: T,
    second: U,
}
```

### impl 块的泛型

```rust
impl<T> Point<T> {
    fn new(x: T, y: T) -> Self { Point { x, y } }
}

// 仅为特定类型实现
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}
```

**案例 (保存为 `examples/ch14/01_generics.rs`):**

```rust
// examples/ch14/01_generics.rs
// Rust 2024 edition

fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list {
        if item > largest { largest = item; }
    }
    largest
}

#[derive(Debug)]
struct Point<T> { x: T, y: T }

fn main() {
    println!("最大 = {}", largest(&[34, 50, 25, 100, 65]));
    println!("最大 = {}", largest(&['y', 'm', 'a', 'q']));

    let p = Point { x: 1.0, y: 4.0 };
    println!("p = {:?}", p);
}
```

## Trait: 共享行为

**Trait** 是 Rust 的"接口", 定义类型**能做什么**.

### 定义 trait

```rust
trait Summary {
    fn summarize(&self) -> String;

    // 默认实现
    fn default_summary(&self) -> String {
        String::from("(更多...)")
    }
}
```

### 实现 trait

```rust
struct NewsArticle { /* ... */ }

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {}", self.headline, self.author)
    }
}
```

> **孤儿规则 (Orphan Rule)**: 只能为**本 crate 内的类型**实现**本 crate 内的 trait** (或反过来). 不能给 `i32` 实现 `std::fmt::Display`. 防止 crate 间冲突.

### trait 作为参数

```rust
// impl Trait 语法 (简洁)
fn notify(item: &impl Summary) {
    println!("通知: {}", item.summarize());
}

// 等价 trait bound
fn notify_v2<T: Summary>(item: &T) {
    println!("通知: {}", item.summarize());
}

// 多 bound
fn notify_v3<T: Summary + std::fmt::Debug>(item: &T) { }

// where 子句 (更清晰)
fn notify_v4<T>(item: &T)
where
    T: Summary + std::fmt::Debug,
{ }
```

### 返回实现 trait 的类型

```rust
fn make_tweet() -> impl Summary {
    Tweet { /* ... */ }
}
```

> **限制**: 所有返回路径必须返回**同一种类型**. 不支持"有时返回 Tweet, 有时返回 NewsArticle".

**案例 (保存为 `examples/ch14/02_traits.rs`):**

```rust
// examples/ch14/02_traits.rs
// Rust 2024 edition

trait Summary {
    fn summarize(&self) -> String;
    fn default_summary(&self) -> String {
        String::from("(更多...)")
    }
}

struct NewsArticle { headline: String, author: String, /* ... */ }
struct Tweet { username: String, content: String, /* ... */ }

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {}", self.headline, self.author)
    }
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}: {}", self.username, self.content)
    }
}

fn notify(item: &impl Summary) {
    println!("通知: {}", item.summarize());
}

fn main() {
    let a = NewsArticle { headline: "hi".into(), author: "me".into() };
    let t = Tweet { username: "rust".into(), content: "1.85".into() };
    notify(&a);
    notify(&t);
}
```

## 常用 Trait 速查

| Trait | 作用 | 方法 |
|-------|------|------|
| `Display` | 给人看的 `{}` | `fmt()` |
| `Debug` | 给程序员看的 `{:?}` | `fmt()` |
| `Clone` | 显式深拷贝 | `clone()` |
| `Copy` | 隐式复制 (标记) | - |
| `PartialEq` | `==` / `!=` | `eq()` |
| `Eq` | 完全等价 (标记) | - |
| `PartialOrd` | `<` / `>` | `partial_cmp()` |
| `Ord` | 完全序 (标记) | `cmp()` |
| `Hash` | 可哈希 | `hash()` |
| `Default` | 默认值 | `default()` |
| `Iterator` | 迭代器 | `next()` |
| `From<T>` | 转换 | `from()` |
| `Into<T>` | 转换 (反) | `into()` |
| `Drop` | 析构 | `drop()` |
| `Send` | 跨线程安全 (标记) | - |
| `Sync` | 多线程共享 (标记) | - |

> **`#[derive(...)]`**: 自动实现 `Clone` / `Copy` / `Debug` / `PartialEq` / `Eq` / `Hash` / `Default`.

## From 与 Into

```rust
struct Wrapper(String);

impl From<String> for Wrapper {
    fn from(s: String) -> Self { Wrapper(s) }
}

let w: Wrapper = "hello".to_string().into();
let w = Wrapper::from("hello".to_string());
```

> **From 自动实现 Into**: 实现 `From<T> for U` 之后, `T -> U` 的 `Into` 自动可用.
> 推荐实现 `From` 而不是 `Into`, 因为 `From` 更灵活.

## 泛型 vs Trait 对象

| | 泛型 (静态分派) | Trait 对象 (动态分派) |
|---|---|---|
| 语法 | `T: Summary` | `Box<dyn Summary>` / `&dyn Summary` |
| 性能 | 内联, 零开销 | vtable 查表, 略慢 |
| 大小 | 编译期已知 | 运行时动态 |
| 同质性 | 只能存一种 T | 可存多种 T |

```rust
// 静态 (Vec 只能存一种类型)
let v: Vec<NewsArticle> = vec![a, a, a];

// 动态 (Vec 可存不同 Summary 实现)
let v: Vec<Box<dyn Summary>> = vec![Box::new(a), Box::new(t)];
```

## 小结

本章我们:

- 掌握了**泛型**函数 / 结构体 / 枚举 / impl
- 学会了 **trait** 定义 / 实现 / 默认方法
- 掌握了 **trait bound** 语法: `T: Trait`, `impl Trait`, `where` 子句
- 学会了 **impl Trait** 作为参数和返回值
- 了解了**常用 trait** 和 `#[derive]`
- 知道了**孤儿规则**
- 区分了**泛型 (静态分派)** vs **Trait 对象 (动态分派)**

下一章**闭包与迭代器**会把 trait 实战化, 学会用闭包 + 迭代器写出地道的 Rust 代码.

## 动手试一试

1. **泛型 largest**: 把第 4 章的 `largest` 函数改写成支持 `&[T]`, 加 `PartialOrd + Copy` 约束
2. **Point 实现 Display**: 给 `Point<T: Display>` 实现 `Display` trait, 让 `println!("{}", p)` 输出 `(x, y)`
3. **自定义 trait**: 定义一个 `Drawable` trait (方法 `draw(&self) -> String`), 给 `Circle` 和 `Rectangle` 实现
4. **From 转换**: 为 `Vec<i32>` 实现 `From<&[i32]>` (或者反过来), 用 `from` 转换
5. **(挑战)** 实现一个 trait `Comparable` (方法 `cmp(&self, other: &Self) -> Ordering`), 给多个类型实现, 然后写一个泛型 `max<T: Comparable>(a: T, b: T) -> T`