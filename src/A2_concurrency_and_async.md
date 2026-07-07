# 附录 A2 并发与异步 (进阶)

## 本章目标

- 掌握**线程** `thread::spawn` / `join`
- 学会**消息传递** `mpsc::channel`
- 掌握**共享状态** `Mutex` / `RwLock`
- 理解 `Send` / `Sync` trait
- 初步掌握 `async` / `await` 异步编程
- 了解 `tokio` 异步运行时

> **前置知识**: 主教程全部内容 + A1 智能指针 (Arc).

## 线程基础

```rust
use std::thread;
use std::time::Duration;

let handle = thread::spawn(|| {
    for i in 1..=3 {
        println!("子线程: {}", i);
        thread::sleep(Duration::from_millis(10));
    }
});

for i in 1..=3 {
    println!("主线程: {}", i);
    thread::sleep(Duration::from_millis(10));
}

handle.join().unwrap();   // 等待子线程结束
```

> **`move` 闭包**: 把变量所有权移入线程闭包:
> ```rust
> let v = vec![1, 2, 3];
> let h = thread::spawn(move || println!("{:?}", v));
> ```

## 消息传递 (mpsc)

**"不要通过共享内存通信, 而是通过通信共享内存"** —— Go 的哲学, Rust 同样支持.

```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel();

thread::spawn(move || {
    tx.send("hi").unwrap();
});

let received = rx.recv().unwrap();   // 阻塞
println!("收到: {}", received);
```

### 多生产者

```rust
let (tx, rx) = mpsc::channel();
for i in 0..3 {
    let tx = tx.clone();
    thread::spawn(move || {
        tx.send(i).unwrap();
    });
}
for received in rx {   // 迭代, 自动阻塞
    println!("{}", received);
}
```

## 共享状态 (Mutex)

当**多线程要改同一份数据**, 用 `Mutex` (mutual exclusion):

```rust
use std::sync::Mutex;

let m = Mutex::new(5);
{
    let mut num = m.lock().unwrap();
    *num = 10;
}
println!("{:?}", m.lock().unwrap());   // 10
```

> **`lock()` 返回 `LockResult<MutexGuard<T>>`**: 拿到锁失败时 (例如另一个线程 panic 持有锁) 返回 `Err`.
> **`MutexGuard`**: 实现 `Deref` 和 `DerefMut`, 离开作用域自动**释放锁** (RAII).

### Arc<Mutex<T>>: 跨线程共享

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let counter = Arc::new(Mutex::new(0));
let mut handles = vec![];

for _ in 0..5 {
    let c = Arc::clone(&counter);
    let h = thread::spawn(move || {
        let mut n = c.lock().unwrap();
        *n += 1;
    });
    handles.push(h);
}
for h in handles { h.join().unwrap(); }
println!("counter = {}", *counter.lock().unwrap());   // 5
```

> **`Arc` 计数**, `Mutex` 互斥. 这是 Rust 跨线程共享可变数据的标准模式.

## Send / Sync trait

两个**标记 trait**, 编译器自动派生:

- `Send`: 类型**可以**被移动到另一个线程
- `Sync`: 类型**可以**被多个线程同时借用 (`&T` 是 `Send`)

**几乎所有**类型都自动 `Send` + `Sync`, 例外:

- `Rc<T>`: 不是 `Send` / `Sync` (计数非原子)
- `RefCell<T>`: 不是 `Sync` (运行时检查, 非线程安全)
- 原始指针 `*const T` / `*mut T`: 既不 `Send` 也不 `Sync`

> **编译错误示范**:
> ```rust
> let r = Rc::new(5);
> thread::spawn(move || println!("{}", r));   // 错误: Rc 不能 Send
> ```
> 修复: 用 `Arc`.

## 死锁

两个线程互相等对方释放锁:

```rust
// 错误示范
let a = Arc::new(Mutex::new(0));
let b = Arc::new(Mutex::new(0));

// 线程 1: 锁 a -> 锁 b
// 线程 2: 锁 b -> 锁 a
// -> 死锁
```

**预防**:
- 锁按固定顺序获取
- 持锁时间尽量短
- 用 `try_lock` 而非 `lock`

## async / await 基础

`async` 函数返回 `Future`, 调用 `.await` 才执行:

```rust
async fn hello() -> &'static str {
    "hello"
}

async fn run() {
    let s = hello().await;
    println!("{}", s);
}
```

> **必须用 runtime**: 裸 `Future` 不会自动执行. 实际项目用 `tokio` 或 `async-std`.

## tokio 入门

```toml
# Cargo.toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

```rust
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    let h1 = tokio::spawn(async {
        sleep(Duration::from_millis(100)).await;
        println!("任务 1 完成");
    });
    let h2 = tokio::spawn(async {
        sleep(Duration::from_millis(50)).await;
        println!("任务 2 完成");
    });
    let _ = tokio::join!(h1, h2);
}
```

### tokio 关键 API

| API | 作用 |
|---|---|
| `#[tokio::main]` | async main 宏 |
| `tokio::spawn` | 派生任务 |
| `tokio::join!` | 等多个 future |
| `tokio::select!` | 第一个完成 |
| `tokio::time::sleep` | 异步 sleep |
| `tokio::sync::mpsc` | 异步 channel |
| `tokio::sync::Mutex` | 异步 Mutex |

**案例 (保存为 `examples/cha2/01_threads.rs`):**

```rust
// examples/cha2/01_threads.rs
// Rust 2024 edition

use std::thread;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn main() {
    // 消息传递
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let vals = vec!["hi", "from", "thread"];
        for v in vals {
            tx.send(v).unwrap();
            thread::sleep(Duration::from_millis(10));
        }
    });
    for received in rx {
        println!("收到: {}", received);
    }

    // Arc<Mutex<T>>
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..5 {
        let c = Arc::clone(&counter);
        let h = thread::spawn(move || {
            let mut n = c.lock().unwrap();
            *n += 1;
        });
        handles.push(h);
    }
    for h in handles { h.join().unwrap(); }
    println!("counter = {}", *counter.lock().unwrap());
}
```

## 小结

本章我们:

- 学会了**线程** `thread::spawn` + `join`
- 掌握了**消息传递** `mpsc::channel`
- 学会了**共享状态** `Mutex` + `Arc<Mutex<T>>`
- 理解了 **`Send` / `Sync`** 标记 trait
- 初步掌握了 **`async` / `await`** 与 **`tokio`**

下一章 **A3 unsafe 与 FFI** 探索 Rust 的"逃生舱口", 用于与 C 代码交互.

## 动手试一试

1. **并行求和**: 把 `vec![1..=1_000_000]` 切成 4 段, 4 个线程分别求和, 主线程汇总
2. **生产者消费者**: 用 mpsc 模拟, 一个线程生产 1..=10, 主线程消费并打印
3. **共享计数**: 用 `Arc<Mutex<i32>>` 实现多线程安全计数器
4. **tokio ping**: 用 `tokio::spawn` 起两个任务, 一发一收, 模拟 ping-pong
5. **(挑战)** 实现一个**线程池** `ThreadPool`, 接受闭包, 复用 N 个 worker 线程