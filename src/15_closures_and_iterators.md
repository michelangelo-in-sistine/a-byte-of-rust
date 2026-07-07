# 第 15 章 闭包与迭代器

## 本章目标

- 掌握**闭包**语法与捕获
- 理解 `Fn` / `FnMut` / `FnOnce` 三大 trait
- 学会用**迭代器**链式处理集合
- 了解**性能特性**: 零成本抽象

> **前置知识**: 已完成第 1 - 14 章.

## 闭包 (Closure): 匿名函数

闭包是**可以捕获环境变量**的匿名函数. 语法: `|args| body`.

```rust
let add_one = |x: i32| x + 1;
let add = |a, b| a + b;       // 类型从调用推断
let print = || println!("hi");

println!("{}", add_one(5));   // 6
println!("{}", add(2, 3));    // 5
print();
```

### 闭包 vs 函数

| | 闭包 | 函数 |
|---|---|---|
| 名字 | 无名 | 有名 |
| 捕获环境 | ✅ | ❌ |
| 类型 | 唯一, 不可标注 | 全局可复用 |
| 性能 | 内联, 0 开销 | 调用 |

## 闭包捕获环境

闭包**自动**以最小权限捕获外部变量:

### 不可变借用

```rust
let x = 10;
let print_x = || println!("x = {}", x);   // 不可变借用 &x
print_x();
print_x();
println!("x 仍可用: {}", x);
```

### 可变借用

```rust
let mut count = 0;
let mut inc = || {
    count += 1;
    println!("{}", count);
};
inc();
inc();
```

### 移动 `move`

```rust
let s = String::from("hello");
let consume = move || println!("{}", s);
consume();
// s 在这里失效, 已被 move 进闭包
```

> **`move` 用于**: 跨线程 (`thread::spawn`), 闭包比变量活得更久.

## Fn / FnMut / FnOnce

闭包按"调用方式"自动实现三个 trait, **从弱到强**:

| Trait | 签名 | 含义 | 自动实现条件 |
|---|---|---|---|
| `Fn` | `fn(&self, ...) -> ...` | 不可变借用, 可多次调用 | 只读取捕获变量 |
| `FnMut` | `fn(&mut self, ...) -> ...` | 可变借用, 可多次调用 | 修改了捕获变量 |
| `FnOnce` | `fn(self, ...) -> ...` | 消费, 只能调用一次 | 移动了捕获变量 |

> **包含关系**: `Fn: FnMut: FnOnce` (实现 Fn 必实现 FnMut, 实现 FnMut 必实现 FnOnce)

```rust
fn call_once<F: FnOnce()>(f: F) { f(); }
fn call_mut<F: FnMut()>(mut f: F) { f(); f(); }
fn call_fn<F: Fn()>(f: F) { f(); f(); }

// 自动选择:
let s = String::from("hi");
call_once(|| drop(s));   // FnOnce (消费 s)

let mut n = 0;
call_mut(|| n += 1);     // FnMut (修改 n)

let x = 10;
call_fn(|| println!("{}", x));   // Fn (只读 x)
```

## 闭包作为参数 / 返回值

### 作为参数 (3 种写法)

```rust
fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 { f(x) }
fn apply_impl(f: impl Fn(i32) -> i32, x: i32) -> i32 { f(x) }
fn apply_dyn(f: &dyn Fn(i32) -> i32, x: i32) -> i32 { f(x) }
```

### 作为返回值

```rust
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

let add5 = make_adder(5);
println!("{}", add5(10));   // 15
```

> **限制**: 每次 `make_adder` 调用的 `impl Fn` 类型必须**一致**. 需要不同类型用 `Box<dyn Fn>`.

**案例 (保存为 `examples/ch15/01_closures.rs`):**

```rust
// examples/ch15/01_closures.rs
// Rust 2024 edition

fn main() {
    let add_one = |x: i32| x + 1;
    println!("add_one(5) = {}", add_one(5));

    let x = 10;
    let print_x = || println!("x = {}", x);
    print_x();

    let mut count = 0;
    let mut inc = || { count += 1; println!("count = {}", count); };
    inc();
    inc();

    let s = String::from("hi");
    let consume = move || println!("消费: {}", s);
    consume();
}
```

## 迭代器 (Iterator)

`Iterator` trait 是 Rust 函数式编程的核心:

```rust
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
    // 还有 70+ 默认方法: map, filter, fold, sum, ...
}
```

### 迭代器三态

```rust
let v = vec![1, 2, 3];
v.iter();        // &v  -> Iterator<Item = &i32>
v.iter_mut();    // &mut v -> Iterator<Item = &mut i32>
v.into_iter();   // v -> Iterator<Item = i32> (消费)
```

### 适配器 (Adapter): 惰性, 返回新迭代器

| 适配器 | 作用 |
|---|---|
| `map(f)` | 元素变换 |
| `filter(p)` | 元素过滤 |
| `take(n)` | 取前 n 个 |
| `skip(n)` | 跳过前 n 个 |
| `step_by(n)` | 步长 |
| `rev()` | 反向 |
| `zip(other)` | 配对 |
| `chain(other)` | 串联 |
| `enumerate()` | 加索引 |
| `cloned()` / `copied()` | 解引用并复制 |

### 消费器 (Consumer): 立即执行, 产生结果

| 消费器 | 作用 |
|---|---|
| `collect()` | 收集为集合 |
| `sum()` / `product()` | 求和 / 求积 |
| `count()` | 计数 |
| `fold(init, f)` | 累计 |
| `find(p)` | 找第一个 |
| `any(p)` / `all(p)` | 是否有 / 是否都 |
| `max()` / `min()` | 最大 / 最小 |
| `for_each(f)` | 对每个调用 f |

### 链式调用

```rust
let v = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

let result: Vec<i32> = v.iter()
    .map(|x| x * 2)        // [2, 4, 6, ..., 20]
    .filter(|x| *x > 5)    // [6, 8, 10, ..., 20]
    .take(3)               // [6, 8, 10]
    .collect();
```

**案例 (保存为 `examples/ch15/02_iterators.rs`):**

```rust
// examples/ch15/02_iterators.rs
// Rust 2024 edition

fn main() {
    let v = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    let sum: i32 = v.iter().sum();
    let product: i32 = v.iter().product();
    let count = v.iter().count();
    println!("sum={}, product={}, count={}", sum, product, count);

    let evens_squared: Vec<i32> = v.iter()
        .filter(|x| *x % 2 == 0)
        .map(|x| x * x)
        .collect();
    println!("偶数平方 = {:?}", evens_squared);

    // 自定义迭代器
    struct Counter { cur: u32, max: u32 }
    impl Counter {
        fn new(max: u32) -> Self { Self { cur: 0, max } }
    }
    impl Iterator for Counter {
        type Item = u32;
        fn next(&mut self) -> Option<u32> {
            if self.cur < self.max { self.cur += 1; Some(self.cur) } else { None }
        }
    }

    let sum: u32 = Counter::new(5).sum();
    println!("Counter(5).sum() = {}", sum);
}
```

## 性能: 零成本抽象

迭代器链 = 编译期展开的内联循环, **与手写循环性能几乎一样**, 但表达力强 10 倍.

> **小贴士**: 优先用迭代器, 而不是 `for` + `if`. 编译器 (LLVM) 会做"循环融合", 把多个适配器合并成一个循环, 没有中间分配.

## 闭包 vs 迭代器实战

```rust
// 计算 1..=100 中偶数的平方和
let result: i32 = (1..=100)
    .filter(|n| n % 2 == 0)
    .map(|n| n * n)
    .sum();
```

等价手写:

```rust
let mut result = 0;
for n in 1..=100 {
    if n % 2 == 0 {
        result += n * n;
    }
}
```

迭代器版本更声明式, 不易出错.

## 小结

本章我们:

- 掌握了**闭包**语法 `|args| body`, 知道它**捕获环境**
- 学会了 `move` 关键字强制移动捕获变量
- 理解了 `Fn` / `FnMut` / `FnOnce` 三大 trait 的关系与区别
- 学会了闭包作为**参数** (`impl Fn`, `&dyn Fn`) 和**返回值** (`impl Fn`, `Box<dyn Fn>`)
- 掌握了 **Iterator** trait, 包括 `iter` / `iter_mut` / `into_iter`
- 学会了 8 大**适配器** (`map` / `filter` / `take` / `skip` / `step_by` / `rev` / `zip` / `chain`) 和 8 大**消费器** (`collect` / `sum` / `count` / `fold` / `find` / `any` / `all` / `for_each`)
- 体验了**零成本抽象**: 迭代器 = 内联循环, 没有运行时开销

下一章**生命周期、测试与项目**是主教程的收官, 会学到 Rust 最难的"生命周期"概念, 然后用一个迷你 CLI 工具串起前 15 章所有内容.

## 动手试一试

1. **闭包捕获**: 写一个闭包, 捕获外部 `Vec<i32>`, 每次调用 push 一个新数
2. **Fn 三大 trait**: 写 3 个不同闭包, 分别实现 `Fn` / `FnMut` / `FnOnce`, 验证能传入对应泛型函数
3. **闭包返回**: 写一个 `make_multiplier(n)` 返回 `impl Fn(i32) -> i32`, 把传入的数乘 n
4. **迭代器链**: 给定 `vec![1, 2, 3, 4, 5, 6, 7, 8]`, 算出"奇数的立方之和"
5. **(挑战)** 实现一个 `MyRange { current, end }` 的迭代器, 像 `(0..5)` 一样工作