#![allow(dead_code)]
// examples/ch15/01_closures.rs
// Rust 2024 edition

fn main() {
    // ===== 1. 闭包基础 =====
    let add_one = |x: i32| x + 1;
    let add = |a, b| a + b;     // 类型推断
    let print = || println!("无参闭包");

    println!("add_one(5) = {}", add_one(5));
    println!("add(2, 3) = {}", add(2, 3));
    print();

    // ===== 2. 捕获环境 =====
    let x = 10;
    let print_x = || println!("x = {}", x);   // 不可变借用
    print_x();
    print_x();

    // 可变借用
    let mut count = 0;
    let mut inc = || {
        count += 1;
        println!("count = {}", count);
    };
    inc();
    inc();

    // 移动
    let s = String::from("hello");
    let consume = move || {
        println!("消费: {}", s);
    };
    consume();
    // s 在这里不可用 (已被 move 到闭包)

    // ===== 3. Fn / FnMut / FnOnce 三大 trait =====
    // Fn: &self 不可变借用
    fn call_fn<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 { f(x) }

    // FnMut: &mut self 可变借用
    fn call_fn_mut<F: FnMut()>(mut f: F) {
        f();
        f();
    }

    // FnOnce: self 消费 (只能调用一次)
    fn call_fn_once<F: FnOnce() -> String>(f: F) -> String { f() }

    let _ = call_fn(|x| x * 2, 5);   // 10

    let mut n = 0;
    call_fn_mut(|| {
        n += 1;
        println!("n = {}", n);
    });

    let s = String::from("once");
    let r = call_fn_once(move || s);   // s 被 move
    println!("r = {}", r);

    // ===== 4. 闭包作为参数: 三种写法 =====
    fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 { f(x) }
    fn apply_impl(f: impl Fn(i32) -> i32, x: i32) -> i32 { f(x) }
    fn apply_dyn(f: &dyn Fn(i32) -> i32, x: i32) -> i32 { f(x) }

    let doubler = |x| x * 2;
    println!("apply  = {}", apply(doubler, 5));
    println!("impl   = {}", apply_impl(doubler, 5));
    println!("dyn    = {}", apply_dyn(&doubler, 5));
}