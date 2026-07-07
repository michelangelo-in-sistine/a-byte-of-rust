// examples/ch07/02_functions.rs
// Rust 2024 edition

fn takes_ownership(s: String) {
    println!("接收到: {}", s);
}   // s 在这里 drop (内存释放)

fn makes_copy(n: i32) {
    println!("接收到: {}", n);
}   // n 是 Copy, 离开作用域无操作

fn gives_ownership() -> String {
    String::from("hello from func")
}

fn takes_and_gives_back(s: String) -> String {
    s   // 返回所有权
}

fn main() {
    // ===== 传 String (移动) =====
    let s = String::from("hello");
    takes_ownership(s);
    // println!("{}", s);   // 错误! s 已被移动

    // ===== 传 i32 (复制) =====
    let n = 42;
    makes_copy(n);
    println!("n 仍然有效: {}", n);

    // ===== 返回值带所有权 =====
    let s1 = gives_ownership();
    println!("s1 = {}", s1);

    let s2 = String::from("move and back");
    let s3 = takes_and_gives_back(s2);
    // println!("{}", s2);  // 错误! s2 已被移动
    println!("s3 = {}", s3);
}