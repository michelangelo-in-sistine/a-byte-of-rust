#![allow(dead_code)]
// examples/ch14/02_traits.rs
// Rust 2024 edition

use std::fmt;

// ===== 自定义 trait =====
trait Summary {
    fn summarize(&self) -> String;
    // 默认实现 (可选)
    fn default_summary(&self) -> String {
        String::from("(阅读更多...)")
    }
}

#[derive(Debug)]
struct NewsArticle {
    headline: String,
    location: String,
    author: String,
    content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
    // 不覆盖 default_summary, 用默认
}

#[derive(Debug)]
struct Tweet {
    username: String,
    content: String,
    reply: bool,
    retweet: bool,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}: {}", self.username, self.content)
    }
    fn default_summary(&self) -> String {
        "推文 (默认)".to_string()
    }
}

// ===== trait 作为参数 =====
fn notify(item: &impl Summary) {
    println!("通知: {}", item.summarize());
}

// 等价 (trait bound):
fn notify_v2<T: Summary>(item: &T) {
    println!("通知 v2: {}", item.summarize());
}

// 多 trait bound
fn notify_v3<T: Summary + fmt::Debug>(item: &T) {
    println!("通知 v3: {} (debug: {:?})", item.summarize(), item);
}

// where 子句 (多 bound 时更清晰)
fn notify_v4<T>(item: &T)
where
    T: Summary + fmt::Debug,
{
    println!("通知 v4: {} (debug: {:?})", item.summarize(), item);
}

// 返回实现 trait 的类型
fn make_tweet() -> impl Summary {
    Tweet {
        username: String::from("rust"),
        content: String::from("学习 Rust"),
        reply: false,
        retweet: false,
    }
}

// ===== 为外部类型实现自定义 trait (孤儿规则) =====
trait MyDisplay {
    fn my_display(&self) -> String;
}

// OK: 本 crate 的 trait
impl MyDisplay for i32 {
    fn my_display(&self) -> String {
        format!("(i32: {})", self)
    }
}

// 错误: 不能为外部类型实现外部 trait
// impl std::fmt::Display for i32 { ... }  // E0117

fn main() {
    let article = NewsArticle {
        headline: "Rust 1.85 发布".to_string(),
        location: "全球".to_string(),
        author: "Rust 团队".to_string(),
        content: "...".to_string(),
    };
    notify(&article);
    println!("默认摘要: {}", article.default_summary());

    let tweet = Tweet {
        username: "rustlang".to_string(),
        content: "2024 edition 来了".to_string(),
        reply: false,
        retweet: false,
    };
    notify(&tweet);
    println!("默认摘要: {}", tweet.default_summary());

    let t = make_tweet();
    notify(&t);

    let x: i32 = 42;
    println!("i32 的 MyDisplay: {}", x.my_display());
}