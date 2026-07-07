// examples/ch08/01_references.rs
// Rust 2024 edition

fn main() {
    // ===== 1. 不可变引用 &T =====
    let s = String::from("hello");
    let len = calculate_length(&s);   // 借出, 不转移所有权
    println!("{} 的长度 = {}", s, len);

    // ===== 2. 可变引用 &mut T =====
    let mut s = String::from("hello");
    append_world(&mut s);
    println!("追加后: {}", s);

    // ===== 3. 借用规则演示 =====
    let mut s = String::from("rust");

    // OK: 多个不可变引用
    let r1 = &s;
    let r2 = &s;
    println!("r1 = {}, r2 = {}", r1, r2);

    // OK: 不可变引用的作用域结束后, 才能创建可变引用
    let r3 = &mut s;
    r3.push_str(" 2024");
    println!("r3 = {}", r3);

    // ===== 4. 同一作用域不能同时有 & 和 &mut =====
    let mut s = String::from("test");
    let r1 = &s;
    let r2 = &s;
    // let r3 = &mut s;  // 错误! r1, r2 还活着
    // println!("{} {} {}", r1, r2, r3);
    println!("r1={}, r2={}", r1, r2);
    // r1, r2 在这里最后一次使用, 之后 (NLL) 编译器认为它们的生命周期结束

    let r3 = &mut s;
    r3.push('!');
    println!("r3 = {}", r3);

    // ===== 5. 悬垂引用 (编译期阻止) =====
    // let r = dangle();   // 错误! dangle 返回了被 drop 的 String 的引用
}

fn calculate_length(s: &String) -> usize {
    s.len()
}   // s 是引用, 不 drop 任何东西

fn append_world(s: &mut String) {
    s.push_str(", world");
}

// fn dangle() -> &String {   // 错误: 返回局部值的引用
//     let s = String::from("dangling");
//     &s
// }