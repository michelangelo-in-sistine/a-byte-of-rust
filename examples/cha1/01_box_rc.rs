#![allow(dead_code)]
// examples/cha1/01_box_rc.rs
// Rust 2024 edition
// 智能指针: Box / Rc / Arc / RefCell

use std::rc::Rc;
use std::cell::RefCell;

#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn main() {
    // ===== Box<T>: 堆分配 =====
    let b = Box::new(5);
    println!("b = {}", b);

    // 递归类型: Cons list
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))));
    println!("{:?}", list);

    // ===== Rc<T>: 单线程引用计数 =====
    let s = Rc::new(String::from("共享"));
    let a = Rc::clone(&s);
    let b = Rc::clone(&s);
    println!("引用数 = {}", Rc::strong_count(&s));   // 3
    println!("a = {}, b = {}", a, b);

    // ===== RefCell<T>: 内部可变性 (单线程) =====
    let counter = RefCell::new(0);
    {
        let mut c = counter.borrow_mut();
        *c += 1;
    }   // 借用结束
    {
        let mut c = counter.borrow_mut();
        *c += 10;
    }
    println!("counter = {}", counter.borrow());   // 11

    // ===== 组合: Rc<RefCell<T>> 共享 + 可变 =====
    let shared = Rc::new(RefCell::new(vec![1, 2, 3]));
    let a = Rc::clone(&shared);
    let b = Rc::clone(&shared);
    a.borrow_mut().push(4);
    b.borrow_mut().push(5);
    println!("shared = {:?}", shared.borrow());   // [1, 2, 3, 4, 5]
}