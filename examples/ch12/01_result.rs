// examples/ch12/01_result.rs
// Rust 2024 edition

use std::fs;
use std::io;

// Result<T, E> 基础
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("除数不能为 0"))
    } else {
        Ok(a / b)
    }
}

// 读取文件, 返回 Result
fn read_username(path: &str) -> Result<String, io::Error> {
    fs::read_to_string(path)   // ? 之前 fs::read_to_string 直接返回 Result<String, io::Error>
}

fn main() {
    // ===== 1. match 显式处理 =====
    match divide(10.0, 2.0) {
        Ok(v) => println!("10 / 2 = {}", v),
        Err(e) => println!("错误: {}", e),
    }
    match divide(10.0, 0.0) {
        Ok(v) => println!("= {}", v),
        Err(e) => println!("错误: {}", e),
    }

    // ===== 2. if let 简化 =====
    if let Ok(v) = divide(20.0, 4.0) {
        println!("20 / 4 = {}", v);
    }

    // ===== 3. unwrap / expect (原型用) =====
    let v = divide(10.0, 2.0).unwrap();
    println!("unwrap: {}", v);

    let v = divide(10.0, 2.0).expect("除法不能失败");   // 出错时 panic 含此消息
    println!("expect: {}", v);

    // ===== 4. ? 运算符 (try) =====
    match read_username("examples/Cargo.toml") {
        Ok(s) => println!("Cargo.toml 长度: {}", s.len()),
        Err(e) => println!("读取失败: {}", e),
    }

    // ===== 5. Result 的组合: and_then / or_else / map / map_err =====
    let r: Result<i32, &str> = Ok(5);
    let r2 = r.map(|x| x * 2);
    println!("map: {:?}", r2);

    let r3: Result<i32, &str> = Err("err");
    let r4: Result<i32, &str> = r3.or_else(|_| Ok(0));
    println!("or_else: {:?}", r4);

    let r5: Result<i32, &str> = Ok(5);
    let r6 = r5.and_then(|x| if x > 0 { Ok(x) } else { Err("非正") });
    println!("and_then: {:?}", r6);
}