// examples/ch09/02_enum.rs
// Rust 2024 edition

// ===== 经典枚举 (无数据) =====
#[derive(Debug)]
#[allow(dead_code)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

// ===== 枚举带数据 (每种变体可携带不同类型数据) =====
#[derive(Debug)]
enum Shape {
    Circle(f64),                // 半径
    Rectangle(f64, f64),        // 宽, 高
    Triangle { base: f64, height: f64 },   // 命名字段
    None,
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rectangle(w, h) => w * h,
            Shape::Triangle { base, height } => 0.5 * base * height,
            Shape::None => 0.0,
        }
    }
}

// ===== Option<T>: 标准库最常用枚举 =====
fn find(haystack: &str, needle: char) -> Option<usize> {
    for (i, c) in haystack.chars().enumerate() {
        if c == needle { return Some(i); }
    }
    None
}

fn main() {
    // 经典枚举
    let dir = Direction::Up;
    println!("dir = {:?}", dir);
    match dir {
        Direction::Up => println!("↑ 向上"),
        Direction::Down => println!("↓ 向下"),
        Direction::Left => println!("← 向左"),
        Direction::Right => println!("→ 向右"),
    }

    // 枚举带数据
    let shapes = vec![
        Shape::Circle(2.0),
        Shape::Rectangle(3.0, 4.0),
        Shape::Triangle { base: 3.0, height: 4.0 },
        Shape::None,
    ];
    for s in &shapes {
        println!("{:?} 面积 = {:.2}", s, s.area());
    }

    // Option<T>
    let s = "hello world";
    match find(s, 'w') {
        Some(i) => println!("'{}' 在索引 {}", 'w', i),
        None => println!("没找到 'w'"),
    }
    match find(s, 'x') {
        Some(i) => println!("'{}' 在索引 {}", 'x', i),
        None => println!("没找到 'x'"),
    }

    // if let (简化)
    if let Some(i) = find(s, 'o') {
        println!("'o' 首次出现: {}", i);
    }
}