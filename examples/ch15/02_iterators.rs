#![allow(dead_code)]
// examples/ch15/02_iterators.rs
// Rust 2024 edition

fn main() {
    let v = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // ===== 适配器 (惰性) =====
    let result: Vec<i32> = v.iter()
        .map(|x| x * 2)             // 翻倍
        .filter(|x| *x > 5)         // 过滤 > 5
        .take(3)                    // 只取前 3 个
        .collect();                 // 收集为 Vec
    println!("map+filter+take = {:?}", result);   // [6, 8, 10]

    // ===== 消费器 (直接产生结果) =====
    let sum: i32 = v.iter().sum();
    println!("sum = {}", sum);

    let product: i32 = v.iter().product();
    println!("product = {}", product);

    let count = v.iter().count();
    println!("count = {}", count);

    let max = v.iter().max();
    println!("max = {:?}", max);

    let found = v.iter().find(|&&x| x > 5);
    println!("found > 5: {:?}", found);

    let any = v.iter().any(|&x| x > 100);
    let all = v.iter().all(|&x| x > 0);
    println!("any > 100 = {}, all > 0 = {}", any, all);

    // ===== fold: 累计 =====
    let sum = v.iter().fold(0, |acc, x| acc + x);
    println!("fold sum = {}", sum);

    let s = v.iter().fold(String::new(), |acc, x| {
        if acc.is_empty() { format!("{}", x) } else { format!("{}, {}", acc, x) }
    });
    println!("fold 字符串 = {}", s);

    // ===== 链式 =====
    let evens_squared: Vec<i32> = v.iter()
        .filter(|x| *x % 2 == 0)
        .map(|x| x * x)
        .collect();
    println!("偶数平方 = {:?}", evens_squared);   // [4, 16, 36, 64, 100]

    // ===== zip + enumerate =====
    let names = vec!["Alice", "Bob", "Carol"];
    let pairs: Vec<(usize, &str)> = names.iter().enumerate().map(|(i, n)| (i, *n)).collect();
    println!("enumerate = {:?}", pairs);

    let nums = vec![1, 2, 3];
    let zipped: Vec<(i32, &str)> = nums.iter().copied().zip(names.iter().copied()).collect();
    println!("zip = {:?}", zipped);

    // ===== 自定义迭代器 =====
    struct Counter { current: u32, max: u32 }
    impl Counter {
        fn new(max: u32) -> Self { Counter { current: 0, max } }
    }
    impl Iterator for Counter {
        type Item = u32;
        fn next(&mut self) -> Option<u32> {
            if self.current < self.max {
                self.current += 1;
                Some(self.current)
            } else {
                None
            }
        }
    }

    let sum: u32 = Counter::new(5).sum();
    println!("Counter(5).sum() = {}", sum);   // 1+2+3+4+5 = 15

    let pairs: Vec<(u32, u32)> = Counter::new(3).zip(Counter::new(3).skip(1)).collect();
    println!("zip = {:?}", pairs);   // [(1,2), (2,3), (3,4)]
}