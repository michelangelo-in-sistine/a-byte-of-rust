# 第 13 章 集合

## 本章目标

- 掌握 `Vec<T>` 动态数组
- 掌握 `String` 常用操作
- 掌握 `HashMap<K, V>` 哈希表
- 了解 `HashSet<T>` / `BTreeMap` 等其他容器
- 了解**迭代器**初步 (`iter`, `into_iter`, `collect`)

> **前置知识**: 已完成第 1 - 12 章.

## Vec<T>: 动态数组

最常用的集合, **堆上**分配, 可增长.

### 创建

```rust
let v1: Vec<i32> = Vec::new();
let v2 = vec![1, 2, 3];                 // vec! 宏
let v3: Vec<i32> = (0..5).collect();    // 从迭代器
let v4: Vec<i32> = Vec::with_capacity(10);  // 预分配
```

### 修改

```rust
let mut v = vec![1, 2, 3];
v.push(4);          // 追加
v.push(5);
let last = v.pop();  // Some(5) 或 None
```

### 访问

```rust
let v = vec![10, 20, 30];

// 索引 (越界 panic)
let x = &v[2];

// 安全访问 (返回 Option)
match v.get(2) {
    Some(x) => println!("{}", x),
    None => println!("无"),
}
```

### 容量 (Capacity)

`Vec` 内部有"容量"和"长度"两个概念:

- **len**: 实际元素个数
- **capacity**: 已分配空间可容纳的元素数
- `push` 时, 若 `len == capacity`, 自动扩容 (通常是 2 倍)
- 预分配可避免反复扩容: `Vec::with_capacity(n)`

```rust
let mut v: Vec<i32> = Vec::with_capacity(10);
v.push(1);   // 不需要扩容
```

### 遍历

```rust
let v = vec![10, 20, 30];

for x in &v { }            // 借用, v 仍可用
for x in v.iter() { }      // 同上, 显式 iter
for x in v.into_iter() { } // 消费, v 之后不可用
for (i, x) in v.iter().enumerate() { }  // 带索引
```

> **三种 iter**:
> - `&v` / `v.iter()` -> `Iterator<Item = &T>` (不可变借用)
> - `&mut v` / `v.iter_mut()` -> `Iterator<Item = &mut T>` (可变借用)
> - `v` / `v.into_iter()` -> `Iterator<Item = T>` (消费, 获取所有权)

### 常用方法

```rust
let mut v = vec![3, 1, 4, 1, 5, 9, 2, 6];

v.sort();           // 排序
v.dedup();          // 去重 (相邻)
v.reverse();        // 反转
v.len();            // 长度
v.is_empty();       // 是否空
v.contains(&x);     // 包含
v.clear();          // 清空
v.extend(other);    // 合并
v.append(&mut o);   // 追加并清空 o
```

### 切片操作

```rust
let v = vec![1, 2, 3, 4, 5];
let s = &v[1..4];   // &[i32], 长度 3
```

**案例 (保存为 `examples/ch13/01_vec.rs`):**

```rust
// examples/ch13/01_vec.rs
// Rust 2024 edition

fn main() {
    let v = vec![1, 2, 3];
    v.push(4);
    v.push(5);
    println!("v = {:?}", v);

    let last = v.pop();
    println!("弹出: {:?}", last);

    let third = &v[2];
    println!("第三个 = {}", third);

    match v.get(2) {
        Some(x) => println!("get(2) = {}", x),
        None => println!("无"),
    }

    for (i, x) in v.iter().enumerate() {
        println!("v[{}] = {}", i, x);
    }

    let mut v = vec![3, 1, 4, 1, 5, 9, 2, 6];
    v.sort();
    v.dedup();
    println!("排序去重: {:?}", v);
}
```

## String

第 4 章已经学过 `String` (堆上可增长字符串). 常用操作:

```rust
let mut s = String::from("Hello");
s.push_str(", world");   // 追加 &str
s.push('!');             // 追加字符
s.insert(5, ',');        // 在 5 位置插入
s.remove(0);             // 移除 0 位置 (返回 char)
s.pop();                 // 弹出末尾字符

// 拼接
let s = format!("{}-{}", "Rust", "1.85");
let s = ["a", "b", "c"].join("");   // "abc"

// 拆分
let parts: Vec<&str> = "a,b,c".split(',').collect();
let words: Vec<&str> = "hello world".split_whitespace().collect();
let lines: Vec<&str> = "line1\nline2".lines().collect();

// 替换
let s = "hello".replace("l", "L");
let s = "Hello".replacen('l', 'L', 1);

// 大小写
let s = "Hello".to_lowercase();
let s = "Hello".to_uppercase();

// 修剪
let s = "  hi  ".trim();            // "hi"
let s = "  hi  ".trim_start();      // "hi  "
let s = "  hi  ".trim_end();        // "  hi"
```

## HashMap<K, V>

键值对, **哈希表**实现 (O(1) 查询).

### 创建与插入

```rust
use std::collections::HashMap;

let mut scores: HashMap<String, i32> = HashMap::new();
scores.insert(String::from("Alice"), 95);
```

### 访问

```rust
match scores.get("Alice") {
    Some(s) => println!("{}", s),
    None => println!("无"),
}

// 越界 panic
let s = &scores["Alice"];   // 找不到 panic
```

### entry API (常用)

`entry` 是 HashMap 的精髓, 避免"先 get 再 insert"的两步操作:

```rust
// 字符计数
let mut counts: HashMap<char, usize> = HashMap::new();
for c in "hello world".chars() {
    *counts.entry(c).or_insert(0) += 1;
}
```

**`or_insert(v)`**: 如果 key 不存在, 插入 `(k, v)`, 返回 `&mut V`.

### 更新

```rust
h.insert("x", 1);
h.insert("x", 2);                  // 覆盖
h.entry("x").or_insert(100);       // 已有则不动, 无则插入 100
```

### 遍历

```rust
for (k, v) in &scores {
    println!("{}: {}", k, v);
}
```

**案例 (保存为 `examples/ch13/02_hashmap.rs`):**

```rust
// examples/ch13/02_hashmap.rs
// Rust 2024 edition

use std::collections::HashMap;

fn main() {
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert(String::from("Alice"), 95);
    scores.insert(String::from("Bob"), 87);

    let name = String::from("Bob");
    println!("{} 的分数: {:?}", name, scores.get(&name));

    // 字符计数
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in "hello world".chars() {
        *counts.entry(c).or_insert(0) += 1;
    }
    println!("字符计数: {:?}", counts);
}
```

## HashSet<T>

只有 key 没有 value 的 HashMap, **集合**:

```rust
use std::collections::HashSet;

let mut set: HashSet<i32> = HashSet::new();
set.insert(1);
set.insert(2);
set.insert(2);   // 重复
println!("{:?}", set);   // {1, 2}

// 集合操作
let a: HashSet<i32> = [1, 2, 3].iter().cloned().collect();
let b: HashSet<i32> = [2, 3, 4].iter().cloned().collect();

let inter: HashSet<&i32> = a.intersection(&b).collect();  // 交集 {2, 3}
let union: HashSet<&i32>  = a.union(&b).collect();        // 并集 {1, 2, 3, 4}
let diff:  HashSet<&i32>  = a.difference(&b).collect();   // 差集 {1}
```

## 其他常用集合

| 集合 | 特点 |
|------|------|
| `VecDeque<T>` | 双端队列, `push_front` / `pop_front` O(1) |
| `LinkedList<T>` | 双向链表, 极少用 |
| `BTreeMap<K, V>` | 有序 map, 按 key 排序, O(log n) |
| `BTreeSet<T>` | 有序 set |
| `BinaryHeap<T>` | 大顶堆, 适合"第 K 大" |

## 迭代器初步 (Iterator trait)

迭代器是 Rust 处理集合的核心方式, **惰性** (lazy):

```rust
let v = vec![1, 2, 3, 4, 5];

// 1. 适配器 (返回新迭代器, 惰性)
let iter = v.iter().map(|x| x * 2).filter(|x| *x > 4);

// 2. 收集器 (消费, 产生结果)
let result: Vec<i32> = iter.collect();
println!("{:?}", result);   // [6, 8, 10]
```

> **第 15 章**会深入迭代器, 包括 `map` / `filter` / `fold` / `collect` / `sum` 等适配器.

## 小结

本章我们:

- 掌握了 **`Vec<T>`**: 创建, 修改, 访问, 容量, 遍历, 切片
- 巩固了 **`String`** 常用操作: 追加, 拼接, 拆分, 替换, 修剪
- 掌握了 **`HashMap<K, V>`**: 创建, 访问, **entry API**, 遍历
- 了解了 **`HashSet<T>`** 集合操作: 交集, 并集, 差集
- 认识了其他集合: `VecDeque`, `BTreeMap`, `BinaryHeap` 等
- 初步接触了**迭代器**与 `collect`

下一章**泛型与 Trait** 是 Rust 抽象能力的两大支柱, 会让你的代码既灵活又类型安全.

## 动手试一试

1. **Vec 练习**: 写一个 `median(v: &mut Vec<i32>) -> f64`, 求中位数 (排序后取中间或中间两数平均)
2. **字符计数**: 给定一个字符串, 统计每个字符出现次数, 用 HashMap
3. **两数之和**: 给定 `Vec<i32>` 和 target, 找出和为 target 的两个数的下标 (用 HashMap O(n) 解)
4. **HashSet 去重**: 把一个 `Vec<i32>` 转为去重后的 `Vec<i32>` (用 HashSet)
5. **(挑战)** 用 `entry` API 实现一个**单词索引**: 给定若干句子, 统计每个单词出现在哪些句子中