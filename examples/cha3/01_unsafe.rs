#![allow(dead_code)]
// examples/cha3/01_unsafe.rs
// Rust 2024 edition
// unsafe 与原始指针

fn main() {
    // ===== 1. 原始指针 =====
    let mut x = 10;
    let r1 = &x as *const i32;          // *const 不可变
    let r2 = &mut x as *mut i32;        // *mut 可变

    unsafe {
        println!("r1 = {}", *r1);
        *r2 = 20;
        println!("改后 x = {}", *r1);
    }

    // ===== 2. unsafe 函数 =====
    unsafe fn dangerous() -> i32 {
        42
    }
    let v = unsafe { dangerous() };
    println!("dangerous = {}", v);

    // ===== 3. 安全抽象: split_at_mut =====
    let mut v = vec![1, 2, 3, 4, 5, 6];
    let (left, right) = split_at_mut(&mut v, 3);
    println!("left = {:?}, right = {:?}", left, right);

    // ===== 4. 调用 C 函数 (libc) =====
    // 启用 libc: 在 examples/Cargo.toml 添加 libc = "0.2"
    // 然后: use libc::{abs, strlen};
    //       let n = unsafe { abs(-42) };
}

// 模拟 std::slice::split_at_mut
fn split_at_mut(slice: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = slice.len();
    let ptr = slice.as_mut_ptr();
    assert!(mid <= len);
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}