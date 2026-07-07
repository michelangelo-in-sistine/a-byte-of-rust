// examples/ch04/01_variables.rs
// Rust 2024 edition

fn main() {
    // 1. 不可变变量 (默认)
    let x = 5;
    println!("x = {}", x);

    // 2. 报错! 默认不可重新赋值
    // x = 10;  // error[E0384]: cannot assign twice to immutable variable

    // 3. 用 mut 声明可变变量
    let mut y = 10;
    println!("y = {}", y);
    y = 20;
    println!("y 修改后 = {}", y);

    // 4. 常量 (永远不可变, 编译期就确定值)
    const MAX_POINTS: u32 = 100_000;
    println!("MAX_POINTS = {}", MAX_POINTS);

    // 5. shadowing (变量遮蔽): 重新用 let 声明, 可以改变类型
    let z = 5;
    let z = z + 1;
    let z = z * 2;
    println!("z = {}", z);   // 12

    // shadowing 改变类型
    let s = "123";
    let s = s.len();    // s 现在是 usize
    println!("s 的长度 = {}", s);

    // 6. 类型标注 (显式)
    let a: i32 = 42;
    let b: f64 = 3.14;
    let c: bool = true;
    let d: char = '中';
    println!("a={}, b={}, c={}, d={}", a, b, c, d);
}