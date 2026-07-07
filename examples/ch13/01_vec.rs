// examples/ch13/01_vec.rs
// Rust 2024 edition

fn main() {
    // ===== Vec 创建 =====
    let v1: Vec<i32> = Vec::new();
    let v2 = vec![1, 2, 3];                 // vec! 宏
    let v3: Vec<i32> = (0..5).collect();    // 从迭代器
    println!("v1 = {:?}", v1);
    println!("v2 = {:?}", v2);
    println!("v3 = {:?}", v3);

    // ===== 修改 =====
    let mut v = vec![1, 2, 3];
    v.push(4);
    v.push(5);
    println!("v 改后 = {:?}", v);

    // 弹出一个 (返回 Option<T>)
    let last = v.pop();   // Some(5)
    println!("弹出: {:?}", last);
    println!("v 弹后 = {:?}", v);

    // ===== 访问 =====
    let third = &v[2];             // 越界 panic
    println!("第三个 = {}", third);

    match v.get(2) {                // 安全, 返回 Option
        Some(x) => println!("get(2) = {}", x),
        None => println!("没有第二个"),
    }

    // ===== 容量 =====
    let mut v: Vec<i32> = Vec::with_capacity(10);
    println!("初始 capacity = {}", v.capacity());
    for i in 0..10 {
        v.push(i);
    }
    println!("10 个后 capacity = {}", v.capacity());
    v.push(100);   // 可能扩容
    println!("11 个后 capacity = {}", v.capacity());

    // ===== 遍历 =====
    let v = vec![10, 20, 30];
    for x in &v { print!("{} ", x); }   // 借用
    println!();

    for x in v.iter() { print!("{} ", x); }
    println!();

    for x in v.iter().enumerate() { print!("({},{}) ", x.0, x.1); }
    println!();

    for x in v.into_iter() { print!("{} ", x); }   // 消费
    println!();

    // ===== 常用方法 =====
    let mut v = vec![3, 1, 4, 1, 5, 9, 2, 6];
    v.sort();
    println!("排序: {:?}", v);
    v.dedup();
    println!("去重: {:?}", v);
    v.reverse();
    println!("反转: {:?}", v);

    // ===== 切片操作 =====
    let v = vec![1, 2, 3, 4, 5];
    let s = &v[1..4];
    println!("切片: {:?}", s);
}