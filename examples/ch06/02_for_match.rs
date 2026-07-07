// examples/ch06/02_for_match.rs
// Rust 2024 edition

fn main() {
    // ===== while: 条件循环 =====
    let mut n = 3;
    while n > 0 {
        println!("while: n = {}", n);
        n -= 1;
    }
    println!("发射!");

    // ===== for: 遍历迭代器 (最常用) =====
    let arr = [10, 20, 30, 40, 50];
    for x in arr {   // 消费 arr
        print!("{} ", x);
    }
    println!();

    for x in arr.iter() {   // 借用, 上面已消费, 这里不行
        print!("{} ", x);
    }
    println!();

    // enumerate: 带索引
    for (i, v) in arr.iter().enumerate() {
        println!("arr[{}] = {}", i, v);
    }

    // ===== match: 模式匹配 (本章初步) =====
    let dice = 4;
    match dice {
        1 => println!("一点, 起点"),
        2 | 3 | 5 => println!("小点数"),
        4 => println!("四点!"),
        6 => println!("六六大顺"),
        // _ 通配, 必须穷尽所有可能
        _ => println!("其他"),
    }

    // match 也是表达式
    let mood = match dice {
        1..=3 => "谨慎",
        4..=6 => "乐观",
        _ => "未知",
    };
    println!("掷出 {}, 心情: {}", dice, mood);
}