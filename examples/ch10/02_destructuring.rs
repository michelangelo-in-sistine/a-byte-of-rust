// examples/ch10/02_destructuring.rs
// Rust 2024 edition

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
    z: i32,
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn parse_positive(s: &str) -> Result<i32, String> {
    let n: i32 = s.parse::<i32>().map_err(|e| e.to_string())?;
    if n <= 0 {
        return Err("需要正数".to_string());
    }
    Ok(n)
}

// let-else 演示: 不匹配时必须发散
fn describe_first(v: &[i32]) -> String {
    let Some(first) = v.first() else {
        return "空".to_string();
    };
    format!("首元素: {}", first)
}

fn main() {
    let p = Point { x: 1, y: 2, z: 3 };
    let Point { x, y, z } = p;
    println!("p = ({}, {}, {})", x, y, z);

    let p2 = Point { x: 10, y: 20, z: 30 };
    let Point { x: a, y: b, .. } = p2;
    println!("a={}, b={}, z 略", a, b);

    let msgs = [
        Message::Quit,
        Message::Move { x: 1, y: 2 },
        Message::Write("hi".to_string()),
        Message::ChangeColor(255, 0, 0),
    ];
    for m in &msgs {
        match m {
            Message::Quit => println!("退出"),
            Message::Move { x, y } => println!("移动到 ({}, {})", x, y),
            Message::Write(s) => println!("写: {}", s),
            Message::ChangeColor(r, g, b) => println!("颜色 ({}, {}, {})", r, g, b),
        }
    }

    let tup = (1, 2, 3);
    let (a, b, c) = tup;
    println!("a={}, b={}, c={}", a, b, c);

    let arr = [10, 20, 30];
    let [x, y, z] = arr;
    println!("x={}, y={}, z={}", x, y, z);

    let some = Some(5);
    if let Some(v) = some {
        println!("if let: Some({})", v);
    }

    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("弹出: {}", top);
    }

    println!("parse_positive(42) = {:?}", parse_positive("42"));
    println!("parse_positive(-1) = {:?}", parse_positive("-1"));
    println!("describe_first([1,2,3]) = {}", describe_first(&[1, 2, 3]));
    println!("describe_first([]) = {}", describe_first(&[]));
}