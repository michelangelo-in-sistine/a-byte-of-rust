// examples/ch03/03_comments.rs
// Rust 2024 edition

//! 这是一个 crate 级的文档注释 (内层 //!).
//! 通常放在 lib.rs 或 main.rs 的最顶部.
//! `cargo doc` 会把它显示在 crate 文档的首页.

/// 计算两个数的和 (文档注释, 三个斜杠)
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    // 单行注释: 解释下面这一行在做什么
    let x = 5; // 行尾注释也可以

    /*
     * 多行注释: 用于临时屏蔽一大段代码,
     * 或者写较长的内部说明.
     */
    let y = 10;

    // 注意: `///` 文档注释在 main() 函数内通常没有意义,
    // 它会被附加到下一个 item, 而不是当前函数.
    let z = x + y;
    println!("{} + {} = {}", x, y, z);
}