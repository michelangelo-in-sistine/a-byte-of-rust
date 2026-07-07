// examples/ch11/01_modules.rs
// Rust 2024 edition
// 在单文件内演示多模块: mod 嵌套, pub/use/path

mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {
            println!("加入等待列表");
        }

        pub fn seat_at_table() {
            println!("安排座位");
        }
    }

    pub mod serving {
        pub fn take_order() {
            println!("点单");
        }

        pub fn serve_order() {
            println!("上菜");
        }

        pub fn take_payment() {
            println!("收款");
        }
    }
}

mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }
    pub fn sub(a: i32, b: i32) -> i32 { a - b }
}

use front_of_house::hosting;
use front_of_house::serving;
use math::{add, sub as subtract};

fn main() {
    // 1. 绝对路径 (从 crate 根)
    crate::front_of_house::hosting::add_to_waitlist();

    // 2. 相对路径 (use 后)
    hosting::add_to_waitlist();
    hosting::seat_at_table();
    serving::take_order();
    serving::serve_order();
    serving::take_payment();

    // 3. use 后的简化路径
    println!("3 + 5 = {}", add(3, 5));
    println!("10 - 4 = {}", subtract(10, 4));
}