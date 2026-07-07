#![allow(dead_code)]
// examples/ch16/01_lifetimes.rs
// Rust 2024 edition

// 函数中的生命周期注解
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

// 多个生命周期
fn first_word<'a>(s: &'a str) -> &'a str {
    let bytes = s.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b' ' { return &s[..i]; }
    }
    s
}

// 结构体中的生命周期
#[derive(Debug)]
struct StrSplit<'a> {
    haystack: &'a str,
    delimiter: char,
}

impl<'a> StrSplit<'a> {
    fn new(haystack: &'a str, delimiter: char) -> Self {
        StrSplit { haystack, delimiter }
    }

    // 迭代器方法
    fn next_split(&mut self) -> Option<&'a str> {
        // 简化: 找第一个 delimiter, 返回前段
        if let Some(pos) = self.haystack.find(self.delimiter) {
            let prefix = &self.haystack[..pos];
            self.haystack = &self.haystack[pos + self.delimiter.len_utf8()..];
            Some(prefix)
        } else if !self.haystack.is_empty() {
            let s = self.haystack;
            self.haystack = "";
            Some(s)
        } else {
            None
        }
    }
}

// 'static 生命周期
fn static_str() -> &'static str {
    "我是静态字符串"   // 字面量永远有效
}

fn main() {
    // 1. 基础生命周期
    let s1 = String::from("Rust 编程");
    let s2 = "Rust";
    let result = longest(&s1, s2);
    println!("longest = {}", result);

    // 2. first_word
    let s = String::from("hello world");
    let first = first_word(&s);
    println!("first word: {}", first);

    // 3. 结构体生命周期
    let text = "a,b,c,d";
    let mut splitter = StrSplit::new(text, ',');
    while let Some(part) = splitter.next_split() {
        println!("part: {}", part);
    }

    // 4. 'static
    let s: &'static str = static_str();
    println!("{}", s);
}