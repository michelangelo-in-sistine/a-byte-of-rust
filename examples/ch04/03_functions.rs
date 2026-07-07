// examples/ch04/03_functions.rs
// Rust 2024 edition

// 普通函数
fn add(a: i32, b: i32) -> i32 {
    a + b   // 表达式作为返回值, 无分号
}

// 多返回值 (元组)
fn swap(a: i32, b: i32) -> (i32, i32) {
    (b, a)
}

// 无返回值
fn greet(name: &str) {
    println!("你好, {}!", name);
}

// 提前返回
fn abs(x: i32) -> i32 {
    if x < 0 {
        return -x;   // 提前 return
    }
    x   // 表达式返回值
}

// 永不返回的函数: ! (never type)
#[allow(dead_code)]
fn forever() -> ! {
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
        // 实际不会到这里, 因为 loop 永不结束
    }
}

fn main() {
    let s = add(3, 4);
    println!("3 + 4 = {}", s);

    let (x, y) = swap(1, 2);
    println!("swap(1, 2) = ({}, {})", x, y);

    greet("Rust");

    println!("abs(-5) = {}", abs(-5));
    println!("abs(5)  = {}", abs(5));

    // 表达式 vs 语句
    let y = {
        let x = 3;
        x + 1   // 块表达式, 最后一行无分号则作为值返回
    };
    println!("块表达式的值: {}", y);
}