# 附录 A3 unsafe 与 FFI (进阶)

## 本章目标

- 理解 `unsafe` 的边界和责任
- 掌握**原始指针** `*const T` / `*mut T`
- 了解 `extern "C"` 与 FFI
- 知道何时**必须**用 unsafe

> **前置知识**: 主教程全部内容.

> **警告**: unsafe 是一把双刃剑. 它**绕过**编译器的安全检查, 错误使用会导致未定义行为 (UB). 99% 的代码不需要 unsafe.

## unsafe 的五大能力

`unsafe` 块让你能做 5 件事, 块外不行:

1. **解引用原始指针** (`*const T` / `*mut T`)
2. **调用 unsafe 函数 / 方法**
3. **访问 / 修改 `static` 可变变量**
4. **实现 unsafe trait**
5. **访问 `union` 字段**

```rust
unsafe {
    // 5 大能力都在这里
}
```

> **unsafe 不关闭借用检查器**: 普通借用规则仍然生效. `unsafe` 只是"额外的能力", 不是"绕过一切".

## 原始指针

两种原始指针: `*const T` (不可变) 和 `*mut T` (可变). 与引用的区别:

| | `&T` / `&mut T` | `*const T` / `*mut T` |
|---|---|---|
| 解引用 | 安全 | 必须 unsafe |
| 借用检查 | ✅ | ❌ |
| 可以为 null | ❌ | ✅ |
| 可以指向无效 | ❌ | ✅ |

```rust
let mut x = 10;
let r1 = &x as *const i32;     // 不可变原始指针
let r2 = &mut x as *mut i32;   // 可变原始指针

unsafe {
    println!("r1 = {}", *r1);
    *r2 = 20;
}
```

> **警告**: 解引用无效 / null / 错位的原始指针 = **未定义行为 (UB)**. 编译器可能优化掉看似合理的代码.

## 何时必须用 unsafe

1. **与 C 代码交互 (FFI)**: 调用 C 库
2. **实现底层数据结构**: `Vec`, `BTreeMap` 等标准库类型内部
3. **性能极致优化**: 内联汇编, SIMD
4. **调用底层系统调用**: `io_uring`, `epoll`

> **小贴士**: 大部分情况, 用 `Vec` / `HashMap` / `Box` 就够了, **不需要自己写 unsafe**.

## FFI: 调用 C 函数

```toml
# Cargo.toml
[dependencies]
libc = "0.2"
```

```rust
use libc::{c_int, c_char, size_t};

extern "C" {
    fn abs(x: c_int) -> c_int;
    fn strlen(s: *const c_char) -> size_t;
}

fn main() {
    let n = unsafe { abs(-42) };
    println!("abs(-42) = {}", n);

    let s = b"hello\0";   // C 字符串以 \0 结尾
    let len = unsafe { strlen(s.as_ptr() as *const c_char) };
    println!("strlen = {}", len);
}
```

### `extern "C"`: 告诉编译器用 C 调用约定

- `extern "C"`: C ABI
- `extern "Rust"`: 默认 Rust
- `extern "stdcall"`: Windows API

### 暴露 Rust 函数给 C

```rust
#[no_mangle]   // 禁止函数名混淆
pub extern "C" fn rust_add(a: i32, b: i32) -> i32 {
    a + b
}
```

C 端可以链接这个 `librust_add.so`:

```c
extern int rust_add(int a, int b);
int r = rust_add(2, 3);
```

## unsafe trait

```rust
unsafe trait MyUnsafeTrait {
    fn dangerous(&self);
}

unsafe impl MyUnsafeTrait for i32 {
    fn dangerous(&self) { println!("dangerous {}", self); }
}
```

> **`Send` / `Sync` 是 unsafe trait**: 编译器不能验证它们的实现是否真的安全, 实现者负责.

## 安全抽象 (Safe Abstraction)

unsafe 的最佳实践: **封装**在安全 API 后面. 标准库的 `Vec` / `String` / `Box` 都是这样做的.

```rust
// 模拟 std::slice::split_at_mut
fn split_at_mut(slice: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = slice.len();
    let ptr = slice.as_mut_ptr();
    assert!(mid <= len);
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}
```

调用者用起来**安全** (`split_at_mut`), unsafe 在内部, 一次性处理.

**案例 (保存为 `examples/cha3/01_unsafe.rs`):**

```rust
// examples/cha3/01_unsafe.rs
// Rust 2024 edition

fn main() {
    let mut x = 10;
    let r1 = &x as *const i32;
    let r2 = &mut x as *mut i32;

    unsafe {
        println!("r1 = {}", *r1);
        *r2 = 20;
    }

    unsafe fn dangerous() -> i32 { 42 }
    let v = unsafe { dangerous() };
    println!("dangerous = {}", v);

    let mut v = vec![1, 2, 3, 4, 5, 6];
    let (left, right) = split_at_mut(&mut v, 3);
    println!("left = {:?}, right = {:?}", left, right);
}

fn split_at_mut(slice: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = slice.len();
    let ptr = slice.as_mut_ptr();
    assert!(mid <= len);
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}
```

## unsafe 速查清单

用 unsafe 前, 自问:

1. **真的需要吗?** 标准库 / 第三方 crate 是否有等价功能?
2. **我能证明安全性吗?** 不变量是什么, 怎么保证?
3. **是否封装在安全 API 后面?** 调用者不需要 unsafe
4. **有测试覆盖吗?** `cargo miri` / sanitizers

> **Miri**: Rust 官方的 UB 检测器. `rustup component add miri && cargo miri test`.

## 小结

本章我们:

- 了解了 `unsafe` 的**五大能力**与责任边界
- 学会了**原始指针** `*const T` / `*mut T`
- 掌握了 `extern "C"` 与 **FFI** (调用 C 函数)
- 知道了**何时**应该 / 不应该用 unsafe
- 学会了用 `unsafe` 写**安全抽象**

至此, 进阶附录 3 章**全部完成**! 第 17 章"迈出下一步"会给出完整的学习路径和资源.

## 动手试一试

1. **原始指针**: 写一个函数 `swap_ptr(a: *mut i32, b: *mut i32)`, 交换两个 `i32` 的值
2. **safe 抽象**: 实现一个 `SafeVec<T>`, 内部用 `Vec` + 一些不变式 (例如 length 上限)
3. **FFI**: 用 `libc` 调用 `getpid()`, 打印当前进程 ID
4. **暴露 Rust**: 写一个 `pub extern "C" fn` 计算斐波那契, 编译为 `.so` (或 `.dll`), 写一个 C 程序调用它
5. **(挑战)** 读 `Vec::push` 的源码, 理解标准库如何在 unsafe 之上提供安全 API