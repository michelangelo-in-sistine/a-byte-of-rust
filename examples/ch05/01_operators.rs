// examples/ch05/01_operators.rs
// Rust 2024 edition

fn main() {
    // ===== 算术 =====
    let a = 10;
    let b = 3;
    println!("{} + {} = {}", a, b, a + b);
    println!("{} - {} = {}", a, b, a - b);
    println!("{} * {} = {}", a, b, a * b);
    println!("{} / {} = {} (整数除)", a, b, a / b);
    println!("{} % {} = {}", a, b, a % b);

    // 浮点除法
    let x: f64 = 10.0;
    let y: f64 = 3.0;
    println!("{:.2} / {:.2} = {:.4}", x, y, x / y);

    // ===== 比较 =====
    println!("5 == 5: {}", 5 == 5);
    println!("5 != 3: {}", 5 != 3);
    println!("5 > 3: {}", 5 > 3);
    println!("5 <= 5: {}", 5 <= 5);

    // ===== 逻辑 =====
    let t = true;
    let f = false;
    println!("true && false = {}", t && f);
    println!("true || false = {}", t || f);
    println!("!true = {}", !t);

    // 短路求值
    let _ = false && panic!("不会执行");    // 右侧不求值
    let _ = true || panic!("也不会执行");   // 右侧不求值

    // ===== 位运算 =====
    let x: u8 = 0b1100_1100;
    let y: u8 = 0b1010_1010;
    println!("x        = {:08b}", x);
    println!("y        = {:08b}", y);
    println!("x & y    = {:08b}", x & y);
    println!("x | y    = {:08b}", x | y);
    println!("x ^ y    = {:08b}", x ^ y);
    println!("!x       = {:08b}", !x);
    println!("x << 2   = {:08b}", x << 2);
    println!("x >> 2   = {:08b}", x >> 2);

    // ===== 复合赋值 =====
    let mut n = 10;
    n += 5;   // n = 15
    n -= 3;   // n = 12
    n *= 2;   // n = 24
    n /= 4;   // n = 6
    n %= 4;   // n = 2
    println!("n 最终 = {}", n);

    // ===== 类型转换 (as) =====
    let i: i32 = 42;
    let f: f64 = i as f64;   // 不会丢失精度 (小 -> 大)
    println!("i32 {} -> f64 {}", i, f);

    let big: i32 = 1000;
    let small: i8 = big as i8;  // 截断! 1000 & 0xFF = -24
    println!("i32 {} -> i8 {} (截断)", big, small);
}