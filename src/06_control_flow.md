# 第 06 章 控制流

## 本章目标

- 掌握 `if` / `else` 表达式
- 学会 `loop`, `while`, `for` 三种循环
- 理解 Rust 的 `match` 模式匹配 (初步, 第 10 章深入)
- 了解带标签的循环 (loop label)

> **前置知识**: 已完成第 1 - 5 章.

## if / else

Rust 的 `if` 没有什么特别, **但它是表达式** (expression), 可以直接赋值:

```rust
let n = 7;
if n < 0 {
    println!("负数");
} else if n == 0 {
    println!("零");
} else {
    println!("正数");
}

// if 是表达式
let parity = if n % 2 == 0 { "偶" } else { "奇" };
```

> **小贴士**: 由于 `if` 是表达式, 它有返回值, 所以 `if` 和 `else` 分支的"最后一行"类型必须一致. 上例中两个分支都是 `&str`, 没问题.

> **注意**: Rust **没有三元运算符** `a ? b : c`. 直接用 `if` 表达式即可: `let x = if cond { a } else { b };`.

**案例 (保存为 `examples/ch06/01_if_loop.rs`):**

```rust
// examples/ch06/01_if_loop.rs
// Rust 2024 edition

fn main() {
    let n = 7;
    if n < 0 {
        println!("{} 是负数", n);
    } else if n == 0 {
        println!("0");
    } else if n % 2 == 0 {
        println!("{} 是正偶数", n);
    } else {
        println!("{} 是正奇数", n);
    }

    let parity = if n % 2 == 0 { "偶" } else { "奇" };
    println!("{} 是 {} 数", n, parity);

    let mut count = 0;
    loop {
        count += 1;
        if count == 3 { break; }
        if count % 2 == 0 { continue; }
        println!("loop: count = {}", count);
    }

    // loop 返回值
    let result = loop {
        count += 1;
        if count == 10 { break count * 2; }
    };
    println!("loop 返回: {}", result);

    // 标签循环
    'outer: for i in 1..=3 {
        '_inner: for j in 1..=3 {
            if i == 2 && j == 2 {
                println!("break 'outer at ({},{})", i, j);
                break 'outer;
            }
            println!("({}, {})", i, j);
        }
    }
}
```

## loop: 无限循环 + break

`loop` 是 Rust 唯一的"无限循环"原语:

```rust
loop {
    // 循环体
    if 条件 { break; }   // 退出
    if 条件 { continue; }  // 跳到下一轮
}
```

### loop 是表达式, 可以返回值

`break value` 让 `loop` 整体作为表达式返回:

```rust
let result = loop {
    count += 1;
    if count == 10 { break count * 2; }
};
// result = 20
```

> **实战场景**: 状态机 / 事件循环 / 重试逻辑 / 服务主循环.

### 标签循环 (loop label)

嵌套循环中, `break` 默认只跳出一层. 用 `'label` 标记可以跳到指定层:

```rust
'outer: for i in 1..=3 {
    '_inner: for j in 1..=3 {
        if i == 2 && j == 2 {
            break 'outer;   // 跳出整个外层
        }
    }
}
```

## while: 条件循环

```rust
let mut n = 3;
while n > 0 {
    println!("{}", n);
    n -= 1;
}
```

`while` 适合"条件未知迭代次数"的场景 (例如"读文件直到 EOF").

> **注意**: 条件可能为假但循环体完全不执行, 类似 C / Java. 这点与 `loop` 不同 (loop 至少执行一次).

## for: 遍历 (Rust 中最常用)

`for` 遍历**迭代器**或**集合** (实际 Rust 会隐式调用 `.into_iter()`):

```rust
let arr = [10, 20, 30, 40, 50];
for x in arr {
    println!("{}", x);
}

for (i, v) in arr.iter().enumerate() {
    println!("arr[{}] = {}", i, v);
}
```

> **小贴士**: 默认 `for x in arr` 会**消费** (move) `arr`. 如果你之后还要用 `arr`, 用 `for x in &arr` (借用, 不可变) 或 `for x in &mut arr` (借用, 可变). 详见第 8 章 (借用) 和第 13 章 (集合).

### 实用技巧

```rust
// 步长迭代
for i in (0..20).step_by(3) { print!("{} ", i); }
// 0 3 6 9 12 15 18

// 反向
for i in (1..=5).rev() { print!("{} ", i); }
// 5 4 3 2 1
```

## match: 模式匹配 (初步)

`match` 把一个值与多个**模式**比较, 匹配成功则执行对应分支:

```rust
let dice = 4;
match dice {
    1 => println!("起点"),
    2 | 3 | 5 => println!("小"),
    4 => println!("四点!"),
    6 => println!("大"),
    _ => println!("其他"),   // 通配, 兜底
}
```

### 关键规则

- **穷尽性 (exhaustive)**: 必须覆盖所有可能, 否则编译失败
- `_` 是通配, 匹配"任何" (但不绑定)
- 多个模式用 `|` 分隔
- 模式可以是字面量, 范围 (`1..=6`), 或其他 (第 10 章深入)
- `match` 本身是表达式

```rust
let mood = match dice {
    1..=3 => "谨慎",
    4..=6 => "乐观",
    _ => "未知",
};
```

**案例 (保存为 `examples/ch06/02_for_match.rs`):**

```rust
// examples/ch06/02_for_match.rs
// Rust 2024 edition

fn main() {
    let mut n = 3;
    while n > 0 {
        println!("while: n = {}", n);
        n -= 1;
    }
    println!("发射!");

    let arr = [10, 20, 30, 40, 50];
    for x in arr.iter() {
        print!("{} ", x);
    }
    println!();

    for (i, v) in arr.iter().enumerate() {
        println!("arr[{}] = {}", i, v);
    }

    let dice = 4;
    match dice {
        1 => println!("一点, 起点"),
        2 | 3 | 5 => println!("小点数"),
        4 => println!("四点!"),
        6 => println!("六六大顺"),
        _ => println!("其他"),
    }

    let mood = match dice {
        1..=3 => "谨慎",
        4..=6 => "乐观",
        _ => "未知",
    };
    println!("掷出 {}, 心情: {}", dice, mood);
}
```

## if let 与 while let (简写)

当你只关心**一个模式**时, `match` 太啰嗦. `if let` 是简写:

```rust
let some = Some(3);

// 啰嗦
match some {
    Some(3) => println!("三"),
    _ => {},
}

// 简洁
if let Some(3) = some {
    println!("三");
}
```

类似地, `while let` 在循环中持续匹配:

```rust
let mut stack = vec![1, 2, 3];
while let Some(top) = stack.pop() {
    println!("弹出: {}", top);
}
```

> **第 10 章**会深入模式匹配, 包括解构, 守卫, 绑定等.

## 小结

本章我们:

- 掌握了 **`if` / `else if` / `else`**, 知道 `if` 是表达式
- 学会了 **`loop`**, 包括 `break value` 返回值, `continue` 跳过, `'label` 标签跳出
- 学会了 **`while`** 条件循环
- 掌握了 **`for`**, 知道它遍历迭代器, `.iter()` 借用, `.iter().enumerate()` 带索引
- 初步了解了 **`match`**, 包括穷尽性, `|` 多模式, `_` 通配, 范围模式
- 知道了 **`if let` / `while let`** 是 `match` 的简写

到此你已经能写绝大多数 Rust 程序了! 下一章**所有权**是 Rust 真正区别于其他语言的核心, 也是初学者最陡的坎. 一旦理解了它, 你会发现 Rust 编译器的"严格"其实是在保护你.

## 动手试一试

1. **FizzBuzz**: 用 `for i in 1..=30` 循环, 输出 FizzBuzz 经典题 (3 整除 -> Fizz, 5 整除 -> Buzz, 15 整除 -> FizzBuzz, 其他 -> 数字本身)
2. **while 倒计时**: 用 `while` 实现 10 到 0 倒计时, 0 时输出 "发射!"
3. **loop 找第一个偶数**: 用 `loop` 遍历 `1..`, 找到第一个能被 7 整除的偶数, `break` 返回这个数
4. **match 季节**: 给定月份 `1-12`, 用 `match` 输出对应季节 (春季 3-5, 夏季 6-8, 秋季 9-11, 冬季 12, 1, 2)
5. **(挑战)** 实现一个 9x9 乘法表打印, 用两层 `for` 加 `print!` 控制格式