#![allow(dead_code)]
// examples/cha2/01_threads.rs
// Rust 2024 edition
// 线程, 消息传递, 共享状态

use std::thread;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::time::Duration;

fn main() {
    // ===== 1. 基础线程 =====
    let handle = thread::spawn(|| {
        for i in 1..=3 {
            println!("子线程: {}", i);
            thread::sleep(Duration::from_millis(10));
        }
    });
    for i in 1..=3 {
        println!("主线程: {}", i);
        thread::sleep(Duration::from_millis(10));
    }
    handle.join().unwrap();

    // ===== 2. 消息传递 (mpsc) =====
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let vals = vec!["hi", "from", "thread"];
        for v in vals {
            tx.send(v).unwrap();
            thread::sleep(Duration::from_millis(10));
        }
    });
    for received in rx {
        println!("收到: {}", received);
    }

    // ===== 3. 共享状态 (Mutex) =====
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for _ in 0..5 {
        let c = Arc::clone(&counter);
        let h = thread::spawn(move || {
            let mut n = c.lock().unwrap();
            *n += 1;
        });
        handles.push(h);
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("counter = {}", *counter.lock().unwrap());   // 5
}