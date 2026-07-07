// examples/ch09/01_struct.rs
// Rust 2024 edition

// ===== 命名结构体 =====
#[derive(Debug)]
#[allow(dead_code)]
struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

// ===== 元组结构体 =====
#[derive(Debug)]
#[allow(dead_code)]
struct Color(i32, i32, i32);

#[derive(Debug)]
#[allow(dead_code)]
struct Point(f64, f64, f64);

// ===== 单元结构体 (无字段) =====
#[derive(Debug)]
struct AlwaysEqual;

impl User {
    // 关联函数 (无 self, 类似静态方法), 通常用作构造函数
    fn new(username: &str, email: &str) -> Self {
        Self {
            username: username.to_string(),
            email: email.to_string(),
            sign_in_count: 1,
            active: true,
        }
    }

    // 方法 (&self: 不可变借用)
    fn info(&self) -> String {
        format!("{} ({})", self.username, self.email)
    }

    // 方法 (&mut self: 可变借用)
    fn deactivate(&mut self) {
        self.active = false;
    }

    // 多个参数的方法
    fn change_email(&mut self, new_email: &str) {
        self.email = new_email.to_string();
    }
}

fn main() {
    // 创建实例
    let user1 = User {
        username: String::from("alice"),
        email: String::from("alice@example.com"),
        sign_in_count: 1,
        active: true,
    };
    println!("user1 = {:?}", user1);

    // 用关联函数创建
    let user2 = User::new("bob", "bob@example.com");
    println!("user2 = {:?}", user2);

    // 调用方法
    println!("user2 info: {}", user2.info());

    // 修改
    let mut user3 = User::new("carol", "carol@example.com");
    user3.deactivate();
    user3.change_email("carol@new.com");
    println!("user3 改后: {}", user3.info());
    println!("user3 active = {}", user3.active);

    // 元组结构体
    let red = Color(255, 0, 0);
    let origin = Point(0.0, 0.0, 0.0);
    println!("red = {:?}", red);
    println!("origin.0 = {}", origin.0);

    // 解构
    let Color(r, g, b) = red;
    println!("RGB = ({}, {}, {})", r, g, b);

    // 单元结构体
    let _ae = AlwaysEqual;
    println!("AlwaysEqual = {:?}", _ae);
}