# 附录 A1 智能指针 (进阶)

## 本章目标

- 理解"智能指针"概念: 行为像指针 + 额外元数据 + 能力
- 掌握 `Box<T>`, `Rc<T>`, `Arc<T>`, `RefCell<T>`, `Weak<T>`
- 理解 `Deref` 与 `Drop` trait
- 知道何时用哪个智能指针

> **前置知识**: 主教程全部内容.

## 为什么需要智能指针

普通引用 `&T` 只是**借**数据, **不拥有**, 引用者无效时数据可能已经没了. 智能指针是**拥有数据**且提供额外能力的"加强版引用":

| 智能指针 | 能力 | 共享? | 线程安全? | 性能 |
|---|---|---|---|---|
| `Box<T>` | 堆分配 | 独占 | ✅ | 极快 |
| `Rc<T>` | 引用计数 | 多所有者 | ❌ 单线程 | 略慢 |
| `Arc<T>` | 原子引用计数 | 多所有者 | ✅ | 略慢 |
| `RefCell<T>` | 内部可变性 | 借出 + 运行时检查 | ❌ | 较慢 |
| `Cow<'a, T>` | 写时复制 | - | ✅ | 视情况 |

## Box<T>: 堆分配

最简单也最常用. 把值搬到**堆**上, 栈上只剩胖指针.

### 三种用途

1. **堆分配大数据** (避免栈溢出)
2. **递归类型** (大小编译期未知)
3. **trait 对象** `Box<dyn Trait>`

```rust
// 1. 堆分配
let b = Box::new(5);

// 2. 递归类型: Cons 列表
enum List {
    Cons(i32, Box<List>),
    Nil,
}
let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));

// 3. trait 对象
let s: Box<dyn std::fmt::Display> = Box::new("hello");
println!("{}", s);
```

## Deref trait: 让智能指针像引用

`Deref` 让 `Box<T>` / `Rc<T>` 等可以**自动解引用**, 像普通 `&T` 一样用:

```rust
let x = Box::new(String::from("hi"));
// x 自动 deref 为 &String, 再 deref 为 &str
println!("{}", x.len());   // 2
```

> **Deref coercion**: 函数参数期望 `&str` 时, 传 `&String` (或 `Box<String>`) 自动转换.

## Drop trait: 离开作用域时清理

几乎所有智能指针都实现 `Drop`:

```rust
struct CustomSmartPointer(String);
impl Drop for CustomSmartPointer {
    fn drop(&mut self) {
        println!("释放: {}", self.0);
    }
}

let c = CustomSmartPointer("hi".to_string());
drop(c);   // 显式提前 drop
println!("c 已 drop");
```

## Rc<T>: 单线程引用计数

**多所有者**场景: 同一个值有多个"持有者", 最后一个 drop 时释放:

```rust
use std::rc::Rc;

let s = Rc::new(String::from("共享"));
let a = Rc::clone(&s);
let b = Rc::clone(&s);
println!("引用数 = {}", Rc::strong_count(&s));   // 3
```

> **`Rc::clone` vs `s.clone()`**: 前者只增加计数 (O(1)), 后者会克隆数据 (深拷贝). 用 `Rc::clone` 性能更好.

## RefCell<T>: 内部可变性

**通常**, 不可变引用 `&T` 指向的数据**不可修改**. `RefCell` 打破这一规则, 在**运行时**检查借用规则.

```rust
use std::cell::RefCell;

let counter = RefCell::new(0);
{
    let mut c = counter.borrow_mut();   // 可变借用
    *c += 1;
}
println!("counter = {}", counter.borrow());   // 不可变借用
```

> **规则**: 同一时刻, 多个 `borrow()` 或 1 个 `borrow_mut()`. 违反会**运行时 panic**, 而不是编译错误.

## Rc<RefCell<T>>: 共享 + 可变

经典组合: 多个所有者 + 每个都能修改:

```rust
use std::rc::Rc;
use std::cell::RefCell;

let shared = Rc::new(RefCell::new(vec![1, 2, 3]));
let a = Rc::clone(&shared);
let b = Rc::clone(&shared);
a.borrow_mut().push(4);
b.borrow_mut().push(5);
println!("{:?}", shared.borrow());
```

> **注意**: 这就是单线程的"图"结构基础. 跨线程用 `Arc<Mutex<T>>`.

## Arc<T>: 跨线程引用计数

`Arc` (Atomically Reference Counted) 是 `Rc` 的**线程安全**版, 用原子操作计数:

```rust
use std::sync::Arc;
use std::thread;

let s = Arc::new(String::from("hi"));
let mut handles = vec![];

for _ in 0..3 {
    let s = Arc::clone(&s);
    let h = thread::spawn(move || {
        println!("子线程: {}", s);
    });
    handles.push(h);
}
for h in handles { h.join().unwrap(); }
```

## Weak<T>: 弱引用, 解决循环引用

`Rc` / `Arc` 是**强**引用 (增加计数). `Weak` 是弱引用, **不增加计数**, 防止循环引用导致内存泄漏:

```rust
use std::rc::{Rc, Weak};
use std::cell::RefCell;

#[derive(Debug)]
struct Node {
    children: RefCell<Vec<Rc<Node>>>,
    parent: RefCell<Weak<Node>>,
}

let parent = Rc::new(Node {
    children: RefCell::new(vec![]),
    parent: RefCell::new(Weak::new()),
});
```

> **使用**: `parent.upgrade()` -> `Option<Rc<Node>>`, 如果父节点已 drop, 返回 None.

**案例 (保存为 `examples/cha1/01_box_rc.rs`):**

```rust
// examples/cha1/01_box_rc.rs
// Rust 2024 edition

use std::rc::Rc;
use std::cell::RefCell;

enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn main() {
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil)))));
    println!("{:?}", list);

    let s = Rc::new(String::from("共享"));
    let a = Rc::clone(&s);
    let b = Rc::clone(&s);
    println!("引用数 = {}", Rc::strong_count(&s));

    let shared = Rc::new(RefCell::new(vec![1, 2, 3]));
    let a = Rc::clone(&shared);
    a.borrow_mut().push(4);
    println!("{:?}", shared.borrow());
}
```

## 智能指针速查

| 场景 | 选择 |
|------|------|
| 堆分配大数据 | `Box<T>` |
| 递归类型 | `Box<T>` |
| trait 对象 | `Box<dyn Trait>` |
| 多所有者, 单线程 | `Rc<T>` |
| 内部可变性, 单线程 | `RefCell<T>` |
| 多所有者 + 可变, 单线程 | `Rc<RefCell<T>>` |
| 多所有者, 多线程 | `Arc<T>` |
| 多所有者 + 可变, 多线程 | `Arc<Mutex<T>>` (A2 章) |
| 防止循环引用 | `Weak<T>` |

## 小结

本章我们:

- 学会了 `Box<T>` 堆分配 / 递归类型 / trait 对象
- 理解了 `Deref` 自动解引用 与 `Drop` 自动清理
- 掌握了 `Rc<T>` 引用计数, `RefCell<T>` 内部可变性
- 学会了经典组合 `Rc<RefCell<T>>`
- 知道了 `Arc<T>` 跨线程版本, `Weak<T>` 弱引用

下一章 **A2 并发与异步** 会进入多线程与 `async` / `await`.

## 动手试一试

1. **Cons 列表**: 写一个 `enum List` 支持 `push_back(v)`, `len()`, `print()`
2. **Rc 计数**: 写一个 `cache: Rc<HashMap<K, V>>`, 多个结构体共享
3. **RefCell**: 写一个 `Logger`, 内部用 `RefCell<Vec<String>>`, 提供 `log(msg)` 和 `get_logs()` 方法
4. **循环引用**: 创建两个 `Rc<RefCell<...>>` 互相引用, 验证内存泄漏, 然后改用 `Weak` 修复
5. **(挑战)** 实现一个简单的 LRU 缓存 `LruCache<K, V>`, 用 `Rc<RefCell<...>>` 实现 get 时更新位置