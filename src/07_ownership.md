# 第 07 章 所有权 (Ownership)

## 本章目标

- 理解 Rust 最核心的机制: **所有权**
- 掌握 **Move 语义** 与 **Copy 语义**
- 学会 `.clone()` 显式深拷贝
- 理解函数参数和返回值的所有权转移
- 知道 `Drop` trait 的作用

> **前置知识**: 已完成第 1 - 6 章. 本章是 Rust 区别于其他语言的核心, 不建议跳过.

> **难度**: ★★★. 这是 Rust 学习曲线最陡的一章, 但一旦理解, 后续章节会顺畅很多.

## 为什么需要所有权

大部分编程语言都有 GC (如 Java / Python / Go) 或手动内存管理 (如 C / C++). 它们各有痛点:

- **GC**: 运行时开销, 不可控的暂停, 内存占用高
- **手动管理**: 悬垂指针, 双重释放, use-after-free, 内存泄漏

Rust 走了第三条路: **编译期所有权检查**, 既无 GC 开销, 又避免内存错误.

## 栈 vs 堆

理解所有权前, 先复习数据结构基础:

| | 栈 (Stack) | 堆 (Heap) |
|---|---|---|
| 速度 | 极快 (LIFO) | 较慢 (要查空闲块) |
| 分配 | 入栈, 移动栈指针 | malloc, 找空闲块, 记录 |
| 释放 | 弹栈, 移动栈指针 | 跟踪引用计数 / 标记清除 |
| 大小 | 必须**编译期已知** | 可以运行时变化 |
| 存储 | 局部变量, 函数参数 | `String`, `Vec`, `Box` 等 |

```text
栈 (LIFO):
┌──────┐
│ s    │  ← String 的"胖指针": ptr, len, capacity (栈上)
├──────┤
│ ptr ─┼──→ 堆: "hello" 实际字节
└──────┘
```

## 所有权三规则

Rust 的所有权系统建立在三条规则上:

1. **每个值都有一个所有者 (owner) 变量**
2. **同一时刻只能有一个所有者**
3. **所有者离开作用域时, 值被 drop (内存释放)**

> **作用域**: 用 `{}` 划定, 变量在 `{}` 内有效.

## Move 语义: 默认移动, 不复制堆数据

```rust
let s1 = String::from("hello");
let s2 = s1;   // 移动 (move) 所有权
// s1 失效
```

> **它是如何工作的**: `String` 由"栈上的胖指针 (ptr, len, capacity) + 堆上的字节"组成. `let s2 = s1;` 在**栈**上把胖指针复制给 s2 (很快), **不复制堆数据**. 然后 s1 被标记为失效. 这样避免了"双重释放" (如果 s1 和 s2 都能 drop, 会释放同一块堆内存两次).

**案例 (保存为 `examples/ch07/01_move.rs`):**

```rust
// examples/ch07/01_move.rs
// Rust 2024 edition

fn main() {
    // ===== 1. 基础类型 (实现 Copy) =====
    let x = 5;     // i32 实现 Copy
    let y = x;     // 复制, x 仍然有效
    println!("x = {}, y = {}", x, y);

    // ===== 2. 堆分配类型 (不实现 Copy) =====
    let s1 = String::from("hello");
    let s2 = s1;   // 移动! s1 失效
    // println!("s1 = {}", s1);   // 编译错误
    println!("s2 = {}", s2);

    // ===== 3. 深拷贝用 .clone() =====
    let s3 = String::from("world");
    let s4 = s3.clone();
    println!("s3 = {}, s4 = {} (两者都有效)", s3, s4);

    // ===== 4. 各种 Copy 类型 =====
    let a: i32 = 10;
    let b = a;
    println!("a = {}, b = {}", a, b);

    let c: char = '中';
    let d = c;
    println!("c = {}, d = {}", c, d);

    let e: (i32, bool) = (1, true);
    let f = e;
    println!("e = {:?}, f = {:?}", e, f);
}
```

## Copy 语义: 基础类型复制而非移动

所有**编译期已知大小, 且仅在栈上**的类型, Rust 默认实现 `Copy` trait, 复制而非移动:

- 所有整型 (`i8`-`i128`, `u8`-`u128`, `isize`, `usize`)
- 所有浮点 (`f32`, `f64`)
- 布尔 (`bool`)
- 字符 (`char`)
- 元素全为 `Copy` 的元组 `(i32, bool)` 是 `Copy`, `(i32, String)` 不是
- 元素全为 `Copy` 的数组 `[i32; 3]` 是 `Copy`, `[String; 3]` 不是

> **判断标准**: 这个类型**有没有堆上数据**? 没有 -> `Copy`; 有 -> `Move`.

```rust
let x = 5;
let y = x;   // 复制 (i32 是 Copy), x 仍可用
```

## Clone: 显式深拷贝

如果你**确实**需要深拷贝堆数据, 用 `.clone()`:

```rust
let s1 = String::from("hello");
let s2 = s1.clone();   // 深拷贝: 栈 + 堆都复制
// s1, s2 都有效, 各有自己的堆内存
```

> **小贴士**: 任何 `ToOwned` trait 的类型都可以 `.clone()`. 性能成本: 深拷贝 = O(数据大小). 大字符串或大 `Vec` 慎用.

## 函数与所有权

把值传给函数, 等价于 `let y = x;`, 会发生**移动**或**复制**:

**案例 (保存为 `examples/ch07/02_functions.rs`):**

```rust
// examples/ch07/02_functions.rs
// Rust 2024 edition

fn takes_ownership(s: String) {
    println!("接收到: {}", s);
}   // s 在这里 drop

fn makes_copy(n: i32) {
    println!("接收到: {}", n);
}

fn gives_ownership() -> String {
    String::from("hello from func")
}

fn takes_and_gives_back(s: String) -> String {
    s
}

fn main() {
    let s = String::from("hello");
    takes_ownership(s);
    // println!("{}", s);   // 错误! s 已被移动

    let n = 42;
    makes_copy(n);
    println!("n 仍然有效: {}", n);

    let s1 = gives_ownership();
    println!("s1 = {}", s1);

    let s2 = String::from("move and back");
    let s3 = takes_and_gives_back(s2);
    // println!("{}", s2);  // 错误! s2 已被移动
    println!("s3 = {}", s3);
}
```

> **实战模式**: 函数 `takes_and_gives_back` 太啰嗦, 真实代码几乎不用. 实际开发中, 你会**借** (`&`) 数据, 而不是移动它. 详见**第 8 章 借用与切片**.

## Drop: 离开作用域时自动清理

当所有者离开作用域, Rust 自动调用 `drop` 函数 (来自 `Drop` trait), 释放堆内存.

**案例 (保存为 `examples/ch07/03_drop.rs`):**

```rust
// examples/ch07/03_drop.rs
// Rust 2024 edition

struct Custom { data: String }

impl Drop for Custom {
    fn drop(&mut self) {
        println!("释放: {}", self.data);
    }
}

fn main() {
    {
        let _a = Custom { data: "A".to_string() };
        let _b = Custom { data: "B".to_string() };
        println!("块内, 即将结束");
    }   // _b 先 drop, _a 后 drop (与声明相反的顺序)

    let c = Custom { data: "C".to_string() };
    drop(c);   // 显式提前 drop
    println!("c 已 drop");
}
```

**输出:**

```
块内, 即将结束
释放: B
释放: A
释放: C
c 已 drop
```

> **drop 顺序**: 多个变量离开作用域时, **后声明的先 drop** (与栈 LIFO 一致).

> **手动 drop**: 想提前释放, 用 `std::mem::drop(value)` (注意: 不是 `value.drop()`, 那是禁用方法). 之后不能再用该值.

## Copy 与 Clone 的区别

| | `Copy` | `Clone` |
|---|---|---|
| 触发方式 | 隐式 (赋值时) | 显式 (`x.clone()`) |
| 性能 | 极快 (栈上) | 可能慢 (深拷贝堆) |
| 约束 | 必须只含栈数据, 编译器派生 | 任何类型可手动实现 |
| 关系 | `Copy: Clone` (`Copy` 是 `Clone` 的子集) | `Clone` 是显式深拷贝接口 |

> **实战约定**: 实现 `Copy` 必须同时实现 `Clone` (实际上 `Copy` 是空 trait, 只是标记, 复制逻辑由编译器默认实现). `Copy` 类型可以省略 `Clone` impl, 编译器会替你写.

## 复制 vs 移动的判断方法

拿到一个值, 问自己:

1. **它的数据全在栈上吗?** (整型, 浮点, 布尔, 字符, 小型元组) -> 复制
2. **它有堆数据吗?** (`String`, `Vec`, `Box`) -> 移动
3. **想要保留原值, 又想要副本?** -> 用 `.clone()`

## 所有权速查表

```rust
// 栈值: 复制
let a = 5;
let b = a;       // 复制
println!("{} {}", a, b);   // OK

// 堆值: 移动
let s = String::from("x");
let t = s;       // 移动, s 失效
// println!("{}", s);   // 错误

// 堆值: 深拷贝
let u = s.clone();   // s 和 u 都有效
println!("{} {}", s, u);

// 函数传参
let v = String::from("y");
takes(v);            // 移动, v 失效
let n = 5;
takes(n);            // 复制, n 仍可用
```

## 小结

本章我们:

- 理解了**栈 vs 堆**的本质区别
- 掌握了**所有权三规则**: 每个值有唯一所有者, 同时只能一个, 所有者离开作用域值被 drop
- 学会了 **Move 语义**: 堆分配类型赋值时移动, 原变量失效
- 掌握了 **Copy 语义**: 栈上基础类型复制而非移动
- 用 `.clone()` 显式深拷贝
- 理解了**函数传值 / 返回值**的所有权转移
- 知道了 `Drop` trait 的作用与 drop 顺序

> **预告**: 所有权看起来很"麻烦", 每次传值都要想半天? 别担心, 下一章**借用 (Borrowing)** 会解决这个问题 —— 让函数"用一下"数据, 而不夺取所有权, 这才是 Rust 实际开发的常规模式.

## 动手试一试

1. **判断 Copy vs Move**: 对 `i32`, `f64`, `bool`, `char`, `String`, `Vec<i32>`, `(i32, bool)`, `(String, i32)` 各举一个 `let a = b;` 的例子, 判断 a 复制还是移动
2. **函数传 String**: 写一个 `print_str(s: String)`, 在 main 中创建 `String`, 传入并打印, 然后在 main 中再尝试打印, 看看报什么错
3. **`.clone()` 验证**: 写一个程序, 创建 `String`, 用 `.clone()` 复制 10000 次, 看耗时 (提示: `Instant::now()`)
4. **手动 drop**: 写一个结构体 `Box<T>`, 给它实现 `Drop`, 验证 drop 顺序
5. **(挑战)** 写一个函数 `longest_owned(a: String, b: String) -> String` 返回较长的字符串. 在 main 中调用后, 你会怎么写? 下一章会给出"借用"版本