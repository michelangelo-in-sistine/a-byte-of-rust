// examples/ch04/04_strings.rs
// Rust 2024 edition

fn main() {
    // ===== &str: 字符串切片, 不可增长, 通常硬编码或借用 =====
    let s1: &str = "Hello, Rust";
    let s2: &str = "你好, Rust";
    println!("s1 = {}, 长度 = {} 字节", s1, s1.len());
    println!("s2 = {}, 长度 = {} 字节", s2, s2.len());

    // ===== String: 堆上分配, 可增长, 可修改 =====
    let mut s3 = String::from("Hello");
    s3.push_str(", world!");
    s3.push('!');
    println!("s3 = {}", s3);

    // ===== &str -> String =====
    let s4: &str = "abc";
    let s5: String = s4.to_string();
    let s6: String = String::from(s4);
    let s7: String = "xyz".to_owned();
    println!("s5={}, s6={}, s7={}", s5, s6, s7);

    // ===== String -> &str (解引用强制转换) =====
    let s8: String = String::from("borrow me");
    let s9: &str = &s8;
    println!("s9 = {}", s9);

    // ===== 字符串拼接 =====
    let s10 = String::from("Hello") + ", " + "Rust" + "!";
    //                                              ^ 注意: + 会消费左侧
    println!("s10 = {}", s10);

    // 推荐: format!
    let name = "Rust";
    let version = "1.85";
    let s11 = format!("{} 版本 {}", name, version);
    println!("s11 = {}", s11);

    // ===== 遍历字符 vs 字节 =====
    let s12 = "中文字符串";
    println!("字符数 (按 Unicode 标量): {}", s12.chars().count());
    println!("字节数 (UTF-8): {}", s12.len());
    print!("字符: ");
    for c in s12.chars() {
        print!("[{}]", c);
    }
    println!();
}