// examples/ch08/02_slices.rs
// Rust 2024 edition

fn main() {
    // ===== 字符串切片 &str =====
    let s = String::from("hello world");

    let hello = &s[0..5];   // "hello"
    let world = &s[6..11];  // "world"
    println!("{} | {}", hello, world);

    // 范围语法糖
    let s1 = &s[..5];       // 从头到 5
    let s2 = &s[6..];       // 从 6 到末尾
    let s3 = &s[..];        // 全部
    println!("{} | {} | {}", s1, s2, s3);

    // 字面量本身就是切片
    let lit: &str = "你好, Rust";
    println!("字面量切片: {}", lit);

    // ===== 数组切片 &[T] =====
    let arr = [1, 2, 3, 4, 5];
    let slice = &arr[1..4];   // 类型 &[i32]
    println!("arr 切片: {:?}", slice);

    // ===== 字符串字面量 =====
    // "abc" 的类型是 &str (实际是 &'static str)
    // 它指向程序二进制中的静态区域, 永远有效

    // ===== 中文切片注意: 必须在 UTF-8 字符边界 =====
    let s = String::from("中文 hello");
    let mid = &s[6..11];   // "hello", 跳过 6 字节 (3 个中文)
    println!("mid = {}", mid);
    // let bad = &s[0..1];  // panic! 1 字节不是字符边界

    // ===== 第一个单词: 经典切片函数 =====
    let s = String::from("hello world");
    let first = first_word(&s);
    println!("第一个单词: {}", first);

    let s2 = "hi rustaceans";   // &str
    let first2 = first_word(s2);
    println!("第一个单词: {}", first2);
}

fn first_word(s: &str) -> &str {
    // 找到第一个空格
    let bytes = s.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    &s[..]   // 整个字符串
}