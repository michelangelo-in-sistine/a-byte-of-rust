// examples/ch11/02_crate_deps.rs
// Rust 2024 edition
// 演示 Cargo.toml 依赖 (在 examples/Cargo.toml 中已声明依赖)
//
// 在 examples/Cargo.toml 添加:
//   [dependencies]
//   rand = "0.8"
//
// 这里通过 std 演示模块级功能

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

// 重新导出 (re-export)
pub use std::error::Error as StdError;

#[allow(dead_code)]
pub fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    counts
}

#[allow(dead_code)]
pub fn write_greeting<W: Write>(mut w: W, name: &str) -> io::Result<()> {
    writeln!(w, "你好, {}!", name)
}

fn main() {
    // HashMap 来自 std::collections
    let text = "hello world hello rust hello world";
    let counts = count_words(text);
    println!("单词计数: {:?}", counts);

    // io 来自 std::io
    let mut buf = Vec::new();
    write_greeting(&mut buf, "Rust").unwrap();
    print!("写入缓冲区: {}", String::from_utf8(buf).unwrap());

    // path 来自 std::path
    let p = Path::new(".");
    println!("当前路径存在: {}", p.exists());

    // fs 来自 std::fs
    match fs::read_to_string("examples/Cargo.toml") {
        Ok(content) => println!("Cargo.toml 长度: {} 字节", content.len()),
        Err(e) => println!("读取失败: {}", e),
    }
}