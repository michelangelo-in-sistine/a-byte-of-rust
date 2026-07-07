// examples/ch05/02_ranges.rs
// Rust 2024 edition

fn main() {
    // ===== Range 类型 =====
    // 1..5 是 Range { start: 1, end: 5 }, 不含 5
    // 1..=5 是 RangeInclusive, 含 5
    // 1.. 是 RangeFrom, 1 到无穷

    // 范围用于 for 循环
    print!("1..5: ");
    for i in 1..5 {
        print!("{} ", i);   // 1 2 3 4
    }
    println!();

    print!("1..=5: ");
    for i in 1..=5 {
        print!("{} ", i);   // 1 2 3 4 5
    }
    println!();

    // 范围类型是独立的, 可以传给函数
    let r = 1..10;
    println!("r = {:?}", r);
    println!("r.contains(&5) = {}", r.contains(&5));
    println!("r.contains(&10) = {}", r.contains(&10));

    // 步长 (Rust 1.85+ 稳定 step_by 替代 .step_by)
    print!("0..20 步长 3: ");
    for i in (0..20).step_by(3) {
        print!("{} ", i);
    }
    println!();

    // 反向 (Rust 1.85+ stable reverse)
    print!("(1..=5).rev(): ");
    for i in (1..=5).rev() {
        print!("{} ", i);
    }
    println!();

    // 数组索引
    let arr = [10, 20, 30, 40, 50];
    let slice = &arr[1..4];   // 索引 1 到 3 (不含 4)
    println!("arr[1..4] = {:?}", slice);
    let slice2 = &arr[..3];   // 开头到 3
    println!("arr[..3] = {:?}", slice2);
    let slice3 = &arr[2..];   // 索引 2 到末尾
    println!("arr[2..] = {:?}", slice3);
    let slice4 = &arr[..];    // 全部
    println!("arr[..] = {:?}", slice4);
}