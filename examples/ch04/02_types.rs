// examples/ch04/02_types.rs
// Rust 2024 edition

fn main() {
    // ===== 整型 (默认 i32) =====
    let a: i8 = -128;             // 8 位有符号
    let b: u8 = 255;              // 8 位无符号
    let c: i32 = -2_147_483_648;  // 32 位有符号 (默认)
    let d: u32 = 4_294_967_295;   // 32 位无符号
    let e: i64 = 9_223_372_036_854_775_807;
    let f: isize = -1;            // 平台相关 (32 或 64 位)
    println!("整型: {} {} {} {} {} {}", a, b, c, d, e, f);

    // ===== 浮点 (默认 f64) =====
    let g: f32 = 3.14;
    let h: f64 = 2.718281828459045;
    println!("浮点: {} {}", g, h);

    // ===== 布尔 =====
    let t: bool = true;
    let f2: bool = false;
    println!("布尔: {} {}", t, f2);

    // ===== 字符 (32 位 Unicode 标量值) =====
    let heart = '❤';
    let chinese = '中';
    let emoji = '🦀';
    println!("字符: {} {} {}", heart, chinese, emoji);

    // ===== 元组 (tuple): 固定长度, 可异类型 =====
    let tup: (i32, f64, char) = (500, 6.4, '中');
    let (x, y, z) = tup;  // 解构
    println!("元组: ({}, {}, {})", x, y, z);
    println!("元组.0 = {}", tup.0);
    println!("元组.1 = {}", tup.1);

    // ===== 数组 (array): 固定长度, 同类型, 栈上 =====
    let arr = [1, 2, 3, 4, 5];
    println!("数组: {:?}", arr);
    println!("arr[0] = {}", arr[0]);
    println!("arr.len() = {}", arr.len());

    // 带类型标注
    let arr2: [i32; 3] = [10, 20, 30];
    println!("arr2: {:?}", arr2);

    // 重复初始化: [value; count]
    let zeros = [0; 5];
    println!("zeros: {:?}", zeros);   // [0, 0, 0, 0, 0]

    // ===== 越界检查 (运行期 panic) =====
    // let oob = arr[10];  // thread 'main' panicked at index out of bounds
}