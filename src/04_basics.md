# 第 04 章 基础

## 本章目标

- 掌握变量声明 (`let`, `let mut`, `const`, shadowing)
- 熟悉标量类型 (整型, 浮点, 布尔, 字符)
- 熟悉复合类型 (元组, 数组)
- 会写函数 (参数, 返回值, 表达式)
- 理解 `String` 与 `&str` 的区别

> **前置知识**: 已完成第 1 - 3 章.

## 变量与可变性

### 不可变变量 (默认)

在 Rust 中, 用 `let` 声明的变量**默认不可变**. 这与其他主流语言相反, 是 Rust 强调安全的设计:

```rust
let x = 5;
x = 10;   // 编译错误! cannot assign twice to immutable variable
```

> **为什么默认不可变**: 不可变数据更容易推理, 更容易并发, 编译器也能更激进优化. 想可变, 显式加 `mut`.

### 可变变量

```rust
let mut y = 10;
y = 20;   // OK
```

### 常量 `const`

`const` 声明的是**编译期常量**, 永远不可变, 类型必须显式标注, 名称必须大写蛇形:

```rust
const MAX_POINTS: u32 = 100_000;
```

> **与 `let` 的区别**:
> - `let` 绑定到值; `const` 是符号替换
> - `const` 可以在任何作用域声明, 包括全局; `let` 通常在函数内
> - `const` 只能用编译期常量赋值; `let` 可以用任何表达式

### shadowing (变量遮蔽)

`let` 可以重复声明同名变量, **后声明的会"遮蔽"前一个**, 并且**可以改变类型**:

```rust
let z = 5;
let z = z + 1;   // 6
let z = z * 2;   // 12
println!("z = {}", z);

// 类型也能变
let s = "123";
let s = s.len();  // 之前 &str, 现在 usize
```

**案例 (保存为 `examples/ch04/01_variables.rs`):**

```rust
// examples/ch04/01_variables.rs
// Rust 2024 edition

fn main() {
    // 1. 不可变变量 (默认)
    let x = 5;
    println!("x = {}", x);

    // 2. 报错! 默认不可重新赋值
    // x = 10;  // error[E0384]: cannot assign twice to immutable variable

    // 3. 用 mut 声明可变变量
    let mut y = 10;
    println!("y = {}", y);
    y = 20;
    println!("y 修改后 = {}", y);

    // 4. 常量
    const MAX_POINTS: u32 = 100_000;
    println!("MAX_POINTS = {}", MAX_POINTS);

    // 5. shadowing
    let z = 5;
    let z = z + 1;
    let z = z * 2;
    println!("z = {}", z);

    // shadowing 改变类型
    let s = "123";
    let s = s.len();
    println!("s 的长度 = {}", s);

    // 6. 类型标注
    let a: i32 = 42;
    let b: f64 = 3.14;
    let c: bool = true;
    let d: char = '中';
    println!("a={}, b={}, c={}, d={}", a, b, c, d);
}
```

**它是如何工作的**

- `let x = 5;` 默认不可变, 试图赋值编译失败
- `let mut y = 10;` 显式声明可变
- `const MAX_POINTS: u32 = ...` 编译期常量, 标注类型 `u32`
- `let z = 5; let z = z + 1;` shadowing, 同一作用域内可重复绑定, **不报错**, 每次 `z` 都是新值
- `let s = "123"; let s = s.len();` shadowing 改变类型, 这是 `mut` 做不到的

> **什么时候用 shadowing 而不是 `mut`**: 当你确实想要"换一个新值, 而且类型可能要变"时, shadowing 更优雅. 当你需要**原地修改** (例如 `vec.push(x)`) 时, 必须用 `mut`.

## 标量类型

Rust 有 4 类标量 (scalar) 类型:

### 整型

| 长度 | 有符号 | 无符号 |
|------|--------|--------|
| 8 位 | `i8` | `u8` |
| 16 位 | `i16` | `u16` |
| 32 位 | `i32` (默认) | `u32` |
| 64 位 | `i64` | `u64` |
| 128 位 | `i128` | `u128` |
| 平台相关 | `isize` | `usize` |

> **提示**: `usize` 用于"长度 / 索引 / 偏移", 它的位数等于平台字长 (32 位机器是 4 字节, 64 位是 8 字节).

整数字面量支持多种进制和分隔符:

```rust
let dec = 98_222;       // 十进制, 下划线分隔
let hex = 0xff;         // 十六进制
let oct = 0o77;         // 八进制
let bin = 0b1111_0000;  // 二进制
let byte = b'A';        // 字节 (u8)
```

### 浮点

`f32` (单精度) 和 `f64` (双精度, 默认).

### 布尔

`true` / `false`, 占用 1 字节.

### 字符

`char` 是 **32 位 Unicode 标量值**, 用单引号, 可以表示任何 UTF-8 字符:

```rust
let heart = '❤';
let chinese = '中';
let emoji = '🦀';
```

> **注意**: `char` 与字符串 (`&str` / `String`) 不同. `char` 是单个 Unicode 标量, 而字符串是 UTF-8 字节序列. 详见后面的"字符串"小节.

**案例 (保存为 `examples/ch04/02_types.rs`):**

```rust
// examples/ch04/02_types.rs
// Rust 2024 edition

fn main() {
    // 整型
    let a: i8 = -128;
    let b: u8 = 255;
    let c: i32 = -2_147_483_648;
    let d: u32 = 4_294_967_295;
    let e: i64 = 9_223_372_036_854_775_807;
    let f: isize = -1;
    println!("整型: {} {} {} {} {} {}", a, b, c, d, e, f);

    // 浮点
    let g: f32 = 3.14;
    let h: f64 = 2.718281828459045;
    println!("浮点: {} {}", g, h);

    // 布尔
    let t: bool = true;
    let f2: bool = false;

    // 字符
    let heart = '❤';
    let chinese = '中';
    let emoji = '🦀';

    // 元组
    let tup: (i32, f64, char) = (500, 6.4, '中');
    let (x, y, z) = tup;   // 解构
    println!("元组: ({}, {}, {})", x, y, z);

    // 数组
    let arr = [1, 2, 3, 4, 5];
    println!("数组: {:?}", arr);
    println!("arr.len() = {}", arr.len());

    let zeros = [0; 5];   // [value; count] 重复初始化
    println!("zeros: {:?}", zeros);
}
```

## 复合类型

### 元组 (tuple)

固定长度, **可包含不同类型**, 一旦声明长度不可变:

```rust
let tup: (i32, f64, char) = (500, 6.4, '中');
let (x, y, z) = tup;   // 解构
let first = tup.0;     // 索引访问
```

### 数组 (array)

固定长度, **所有元素同类型**, **栈上分配**:

```rust
let arr = [1, 2, 3, 4, 5];
let arr2: [i32; 3] = [10, 20, 30];
let zeros = [0; 5];   // 5 个 0
```

> **与 `Vec` 的区别**: `Vec<T>` 是**堆上**的**可变长度**数组. 数组长度固定, 适合存储长度已知的集合. 大多数时候你会用 `Vec` (第 13 章).

> **警告**: 数组越界访问会在**运行时 panic**:

```rust
let arr = [1, 2, 3];
let x = arr[10];   // thread 'main' panicked at 'index out of bounds: the len is 3 but the index is 10'
```

## 函数

### 基本语法

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b   // 表达式作为返回值 (无分号)
}
```

### 关键规则

- 参数和返回值类型必须显式标注
- 函数体最后一个**表达式** (无分号) 是返回值
- 想提前返回, 用 `return x;`

### 表达式 vs 语句

```rust
let y = {
    let x = 3;
    x + 1   // 块表达式, 最后一行作为值
};
// y = 4
```

**案例 (保存为 `examples/ch04/03_functions.rs`):**

```rust
// examples/ch04/03_functions.rs
// Rust 2024 edition

fn add(a: i32, b: i32) -> i32 { a + b }

fn swap(a: i32, b: i32) -> (i32, i32) { (b, a) }

fn greet(name: &str) { println!("你好, {}!", name); }

fn abs(x: i32) -> i32 {
    if x < 0 { return -x; }
    x
}

fn main() {
    let s = add(3, 4);
    println!("3 + 4 = {}", s);

    let (x, y) = swap(1, 2);
    println!("swap(1, 2) = ({}, {})", x, y);

    greet("Rust");
    println!("abs(-5) = {}", abs(-5));

    // 块表达式
    let y = { let x = 3; x + 1 };
    println!("块表达式的值: {}", y);
}
```

> **小贴士**: Rust 没有"默认参数"语法, 但可以用 `Option` 或 builder 模式实现类似功能 (第 14 章).

## 字符串

Rust 中"字符串"有**两个**主要类型, 容易混淆, 必须分清:

| 类型 | 本质 | 存储位置 | 是否可变 | 是否可增长 |
|------|------|---------|---------|----------|
| `&str` | 字符串切片, 一个 `&[u8]` | 任意 (通常是二进制常量区) | 不可变 | 不可 |
| `String` | 拥有所有权的堆上字符串 | 堆 | 可变 | 可 |

### 字面量是 `&str`

```rust
let s1: &str = "Hello, Rust";   // 类型 &str
let s2 = "你好, Rust";          // 类型 &str (自动推断)
```

### `String` 创建与修改

```rust
let mut s = String::from("Hello");
s.push_str(", world!");   // 追加
s.push('!');              // 追加一个字符
```

### `&str` <-> `String` 转换

```rust
let s: &str = "abc";
let owned: String = s.to_string();     // &str -> String
let owned2: String = String::from(s);  // 同上, 更直接
let owned3: String = "xyz".to_owned(); // 又一种

let owned = String::from("borrow me");
let borrowed: &str = &owned;   // String -> &str (借用)
```

### 拼接

```rust
let s = String::from("Hello") + ", " + "Rust" + "!";
//                              ^ 注意 + 会消费左侧, 右侧必须是 &str

// 推荐: format!
let s = format!("{} 版本 {}", "Rust", "1.85");
```

### 字符 vs 字节

中文等 Unicode 字符在 Rust 中是 UTF-8 编码, 一个字符可能占 1 - 4 字节. `String` 按字节存储, 遍历时需要明确是"字符"还是"字节":

```rust
let s = "中文字符串";
println!("字符数: {}", s.chars().count());   // 5
println!("字节数: {}", s.len());             // 15
```

**案例 (保存为 `examples/ch04/04_strings.rs`):**

```rust
// examples/ch04/04_strings.rs
// Rust 2024 edition

fn main() {
    let s1: &str = "Hello, Rust";
    let s2: &str = "你好, Rust";
    println!("s1 长度 = {} 字节", s1.len());
    println!("s2 长度 = {} 字节", s2.len());

    let mut s3 = String::from("Hello");
    s3.push_str(", world!");
    s3.push('!');
    println!("s3 = {}", s3);

    let s4: &str = "abc";
    let s5: String = s4.to_string();
    let s6: String = String::from(s4);
    println!("s5={}, s6={}", s5, s6);

    let s8: String = String::from("borrow me");
    let s9: &str = &s8;
    println!("s9 = {}", s9);

    let s10 = String::from("Hello") + ", " + "Rust" + "!";
    println!("s10 = {}", s10);

    let s11 = format!("{} 版本 {}", "Rust", "1.85");
    println!("s11 = {}", s11);

    let s12 = "中文字符串";
    println!("字符数: {}, 字节数: {}", s12.chars().count(), s12.len());
}
```

> **为什么这么复杂**: 这是 Rust 零成本抽象和安全性的体现. `&str` 不需要堆分配, 适合常量; `String` 拥有所有权, 可增长, 但需要堆. 把它们分开, 编译器就能更精确地分析每个值的所有权和生命周期, 防止整类 bug.

## 小结

本章我们:

- 掌握了 **4 种变量绑定**: `let` (不可变) / `let mut` (可变) / `const` (编译期常量) / shadowing (重声明)
- 学习了 **4 类标量**: 整型 (i8-i128, u8-u128, isize/usize) / 浮点 (f32, f64) / 布尔 / Unicode 字符
- 学习了 **2 类复合类型**: 元组 (异类, 固定) / 数组 (同类, 固定)
- 掌握了 **函数定义**: 参数类型必填, 表达式返回值, 块表达式
- 区分了 **`&str` vs `String`**: 切片 vs 堆分配
- 学会了**字符 vs 字节**: UTF-8 编码, 一个字符 1-4 字节

下一章我们将进入**运算符与表达式**, 看完这块, 你就能写大部分基础 Rust 程序了.

## 动手试一试

1. **变量练习**: 写一个程序, 用 `let`, `let mut`, `const`, shadowing 各一次, 输出有意义的值
2. **整型溢出**: 写 `let x: u8 = 256;`, 看编译器的提示信息. 然后改成 `let x: u8 = 255;` 再加上 `let y = x + 1;`, 在 `release` 和 `dev` 模式下分别运行, 看有什么不同
3. **元组解构**: 写一个函数返回 `(姓名, 年龄, 城市)`, 在 main 中解构后逐行打印
4. **字符 vs 字节**: 取一句含中文的字符串, 分别用 `len()` 和 `chars().count()` 输出字节数和字符数, 解释差异
5. **(挑战)** 写一个函数 `longest(a: &str, b: &str) -> &str`, 返回较长的那个字符串. 你会发现编译器会"抱怨"——这就是下一章 (借用与切片) 要解决的问题, 先试试看