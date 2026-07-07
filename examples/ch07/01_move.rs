// examples/ch07/01_move.rs
// Rust 2024 edition

fn main() {
    // ===== 1. 基础类型 (实现 Copy) =====
    let x = 5;     // i32 实现 Copy
    let y = x;     // 复制, x 仍然有效
    println!("x = {}, y = {}", x, y);   // 5, 5

    // ===== 2. 堆分配类型 (不实现 Copy) =====
    let s1 = String::from("hello");
    let s2 = s1;   // 移动! s1 失效
    // println!("s1 = {}", s1);   // 编译错误: s1 已被移动
    println!("s2 = {}", s2);

    // ===== 3. 深拷贝用 .clone() =====
    let s3 = String::from("world");
    let s4 = s3.clone();
    println!("s3 = {}, s4 = {} (两者都有效)", s3, s4);

    // ===== 4. 整数 / 浮点 / 布尔 / 字符 都是 Copy =====
    let a: i32 = 10;
    let b = a;     // Copy
    println!("a = {}, b = {}", a, b);

    let c: char = '中';
    let d = c;     // Copy
    println!("c = {}, d = {}", c, d);

    let e: (i32, bool) = (1, true);
    let f = e;     // 元组如果所有元素都 Copy, 整体也 Copy
    println!("e = {:?}, f = {:?}", e, f);
}