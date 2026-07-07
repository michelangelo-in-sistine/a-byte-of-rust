// examples/ch01/01_hello.rs
// Rust 2024 edition

/// 向世界打个招呼 —— 我的第一个 Rust 程序
fn main() {
    let greeting = "Hello";
    let target = "Rust";

    // println! 是宏 (注意末尾的 !), 第一个参数是格式字符串
    println!("{}, {}!", greeting, target);
    println!("{} 语言已经 {} 岁了", target, 10);
}