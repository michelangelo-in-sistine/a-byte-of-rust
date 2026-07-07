# 第 08 章 借用与切片

## 本章目标

- 理解**借用 (borrowing)** 概念
- 掌握 `&T` (不可变引用) 与 `&mut T` (可变引用)
- 牢记**借用规则**: 同一作用域, 多个 `&` 或 1 个 `&mut`
- 学会字符串切片 `&str` 和数组切片 `&[T]`

> **前置知识**: 已完成第 7 章所有权. 本章是所有权的"日常使用版".

## 为什么需要借用

第 7 章我们看到, 函数传 `String` 会**移动**所有权, 调用后原变量失效. 这在真实代码中**太麻烦**:

```rust
fn print_str(s: String) {
    println!("{}", s);
}

let s = String::from("hi");
print_str(s);
// println!("{}", s);  // 错误, s 已被移动
```

每次都要"还回来", 写起来很啰嗦. 解决办法: **借用** —— 让函数"用一下"数据, 而不夺取所有权.

## 引用 (Reference): `&T`

**`&`** 创建引用 (reference), 也叫"借用":

```rust
fn calculate_length(s: &String) -> usize {
    s.len()
}   // s 离开作用域, 但因为它只是引用, 不会 drop 任何东西

let s = String::from("hello");
let len = calculate_length(&s);   // &s 借出 s 给函数
println!("{} 的长度 = {}", s, len);   // s 仍然有效
```

> **`&` 与 `*` 的关系**: `&x` 创建对 x 的引用, `*r` 解引用. 大部分时候编译器自动处理, 你不需要显式写 `*`.

**示意图:**

```text
s (String)
┌──────────┐
│ ptr ─────┼──→ 堆: "hello"
│ len: 5   │
│ cap: 5   │
└──────────┘
   ↑
   │ &
   │
r: &String  (只是胖指针, 复制得到, 不移动所有权)
┌──────────┐
│ ptr ─────┼── (与 s 指向同一处)
└──────────┘
```

## 可变引用: `&mut T`

变量本身可变 (`let mut`) 才能借出可变引用:

```rust
let mut s = String::from("hello");
let r = &mut s;
r.push_str(", world");
println!("{}", s);   // hello, world
```

或传给函数:

```rust
fn append_world(s: &mut String) {
    s.push_str(", world");
}

let mut s = String::from("hello");
append_world(&mut s);
println!("{}", s);   // hello, world
```

## 借用规则 (三大铁律)

1. **同一时刻, 只能有**:
   - 任意多个 `&T` (不可变引用), **或**
   - 恰好 1 个 `&mut T` (可变引用)
2. **引用必须总是有效** (不能悬垂)
3. **引用比它指向的数据活得更久** (第 16 章生命周期)

**反例 (编译失败):**

```rust
let mut s = String::from("hi");
let r1 = &s;       // 不可变引用 OK
let r2 = &s;       // 不可变引用 OK
let r3 = &mut s;   // 错误! 已有不可变引用
println!("{} {} {}", r1, r2, r3);
```

> **NLL (Non-Lexical Lifetimes)**: 现代 Rust 用非词法生命周期分析. 引用的"生命期"是**最后一次使用**为止, 不是花括号结束. 上面的代码可以这样写, 编译器认为 r1/r2 在 println 后才"死":

```rust
let r1 = &s;
let r2 = &s;
println!("{} {}", r1, r2);   // r1, r2 最后一次使用, 之后"死"
let r3 = &mut s;             // OK, r1, r2 已不再使用
r3.push('!');
```

## 悬垂引用: 编译期阻止

```rust
fn dangle() -> &String {        // 错误! 返回了被 drop 的 String 的引用
    let s = String::from("hi");
    &s                            // s 离开作用域被 drop, 引用悬垂
}                                // 编译器: missing lifetime specifier
```

正确做法: 直接返回 `String` (转移所有权):

```rust
fn no_dangle() -> String {
    String::from("hi")   // 所有权转移给调用者
}
```

**案例 (保存为 `examples/ch08/01_references.rs`):**

```rust
// examples/ch08/01_references.rs
// Rust 2024 edition

fn main() {
    let s = String::from("hello");
    let len = calculate_length(&s);
    println!("{} 的长度 = {}", s, len);

    let mut s = String::from("hello");
    append_world(&mut s);
    println!("追加后: {}", s);

    // 借用规则
    let mut s = String::from("rust");
    let r1 = &s;
    let r2 = &s;
    println!("r1 = {}, r2 = {}", r1, r2);

    let r3 = &mut s;
    r3.push_str(" 2024");
    println!("r3 = {}", r3);
}

fn calculate_length(s: &String) -> usize { s.len() }
fn append_world(s: &mut String) { s.push_str(", world"); }
```

## 切片 (Slice): 引用一段连续序列

切片是"指向集合中一段连续区间"的引用. 它本身没有所有权.

### 字符串切片 `&str`

```rust
let s = String::from("hello world");
let hello = &s[0..5];    // 类型 &str
let world = &s[6..11];

// 语法糖
let a = &s[..5];    // 头到 5
let b = &s[6..];    // 6 到末尾
let c = &s[..];     // 全部
```

> **字符串字面量就是 `&str`**: `let s: &str = "hi";` `"hi"` 的类型是 `&'static str`, 它指向程序二进制的静态区域, 整个程序运行期都有效.

### 数组切片 `&[T]`

```rust
let arr = [1, 2, 3, 4, 5];
let slice = &arr[1..4];   // 类型 &[i32]
```

### 中文 / Unicode 注意

`&s[start..end]` 必须落在 UTF-8 字符边界, 否则运行期 panic:

```rust
let s = String::from("中文 hello");
let mid = &s[6..11];   // "hello" (跳过 3 个中文, 6 字节)
// let bad = &s[0..1];  // panic: byte index 1 is not a char boundary
```

**案例 (保存为 `examples/ch08/02_slices.rs`):**

```rust
// examples/ch08/02_slices.rs
// Rust 2024 edition

fn main() {
    let s = String::from("hello world");
    let hello = &s[0..5];
    let world = &s[6..11];
    println!("{} | {}", hello, world);

    let arr = [1, 2, 3, 4, 5];
    let slice = &arr[1..4];
    println!("arr 切片: {:?}", slice);

    // first_word
    let s = String::from("hello world");
    let first = first_word(&s);
    println!("第一个单词: {}", first);

    let s2 = "hi rustaceans";
    let first2 = first_word(s2);
    println!("第一个单词: {}", first2);
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b' ' { return &s[..i]; }
    }
    &s[..]
}
```

## 借用与函数: 最佳实践

| 需求 | 写法 |
|------|------|
| 函数只需要"读"数据 | `fn f(s: &T)` |
| 函数需要"修改"数据 | `fn f(s: &mut T)` |
| 函数需要"拥有"数据 | `fn f(s: T)` (移动) |
| 函数需要"返回新数据" | `fn f() -> T` |

> **经验法则**: 99% 的函数参数用 `&T` 或 `&mut T`, 少用 `T` (除非你确实想夺取所有权).

## `&str` vs `&String` 参数

```rust
fn f(s: &String) { }   // 只能传 &String
fn g(s: &str)   { }    // 能传 &String, &str, "字面量"
```

> **小贴士**: 函数参数**优先用 `&str` 而不是 `&String`**. 这样调用更灵活, 也更符合 Rust 习惯.

## 借用速查

```rust
let v = vec![1, 2, 3];

// 不可变借用
for x in &v { print!("{} ", x); }
println!();
println!("v 仍有效: {:?}", v);

// 可变借用
let mut v = vec![1, 2, 3];
for x in &mut v { *x += 10; }
println!("v 改后: {:?}", v);
```

## 小结

本章我们:

- 学会了用 `&T` 借出**不可变引用**, 函数用完不夺取所有权
- 学会了用 `&mut T` 借出**可变引用**, 让函数能修改原数据
- 牢记了**借用三规则**: 多个 `&` 或 1 个 `&mut`, 引用必须有效
- 体验了**悬垂引用**被编译器阻止
- 掌握了**字符串切片** `&str` 与**数组切片** `&[T]`
- 知道了字符串字面量就是 `&'static str`
- 理解了 NLL (非词法生命周期) 让借用更灵活

> **预告**: 有了借用, 我们的函数签名是不是越来越复杂? 比如 `&mut [T]`, `&Vec<T>`, 多个引用交叉? 下一章**结构体与枚举**会带来大量"组合所有权"的应用场景, 借用的价值会充分体现.

## 动手试一试

1. **借用规则**: 写一个程序, 同时有 `&mut` 和 `&` 引用同一变量, 看看 NLL 怎么影响编译结果
2. **first_word**: 把 `first_word` 函数改成返回 `Option<&str>` (没找到空格时返回 None)
3. **数组切片求和**: 写 `fn sum(slice: &[i32]) -> i32`, 对任意 `&[i32]` 求和
4. **中文切片**: 给定 `"中文字符串"`, 用切片提取 `"字符"`, 算一下要跳过几个字节
5. **(挑战)** 实现一个 `longest(s1: &str, s2: &str) -> &str`, 返回较长的. 你会得到编译错误, 这就引出了下一章 (生命周期) 的主题