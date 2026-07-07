// examples/ch10/01_match_patterns.rs
// Rust 2024 edition

#[derive(Debug)]
#[allow(dead_code)]
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(String),  // 带数据: 州名
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("州: {}", state);
            25
        }
    }
}

fn main() {
    let c1 = Coin::Penny;
    let c2 = Coin::Quarter("Alaska".to_string());

    println!("c1 = {} 美分", value_in_cents(c1));
    println!("c2 = {} 美分", value_in_cents(c2));

    // 多模式 |
    let n = 3;
    match n {
        1 | 2 | 3 => println!("小 (1-3)"),
        4..=6 => println!("中 (4-6)"),
        _ => println!("其他"),
    }

    // 守卫 (guard)
    let pair = (2, -3);
    match pair {
        (x, y) if x == y => println!("相等: ({}, {})", x, y),
        (x, y) if x + y == 0 => println!("和为 0: ({}, {})", x, y),
        (x, _) if x > 0 => println!("x > 0: x={}", x),
        _ => println!("其他"),
    }

    // 绑定 @
    let n: i32 = 5;
    match n {
        x @ 1..=9 => println!("单位数: {}", x),
        x => println!("其他: {}", x),
    }
}