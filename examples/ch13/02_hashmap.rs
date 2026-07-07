// examples/ch13/02_hashmap.rs
// Rust 2024 edition

use std::collections::HashMap;

fn main() {
    // ===== 创建 =====
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert(String::from("Alice"), 95);
    scores.insert(String::from("Bob"), 87);
    scores.insert(String::from("Carol"), 76);

    // 从两个 Vec 创建
    let teams = vec![String::from("Blue"), String::from("Red")];
    let initial_scores = vec![10, 50];
    let mut map: HashMap<&String, i32> = HashMap::new();
    for (k, v) in teams.iter().zip(initial_scores.iter()) {
        map.insert(k, *v);
    }
    println!("map = {:?}", map);

    // ===== 访问 =====
    let name = String::from("Bob");
    match scores.get(&name) {
        Some(s) => println!("{} 的分数: {}", name, s),
        None => println!("{} 不存在", name),
    }

    // 越界不存在返回 None
    println!("无 key: {:?}", scores.get("Dave"));

    // ===== 遍历 =====
    for (k, v) in &scores {
        println!("{}: {}", k, v);
    }

    // ===== entry API: 不存在则插入 =====
    let mut counts: HashMap<char, usize> = HashMap::new();
    for c in "hello world".chars() {
        // or_insert 返回 &mut V
        *counts.entry(c).or_insert(0) += 1;
    }
    println!("字符计数: {:?}", counts);

    // ===== 更新 =====
    let mut h = HashMap::new();
    h.insert("x", 1);

    // 覆盖
    h.insert("x", 2);
    println!("x = {}", h["x"]);

    // 只在 key 不存在时插入
    h.entry("x").or_insert(100);
    h.entry("y").or_insert(200);
    println!("h = {:?}", h);

    // ===== HashSet (基于 HashMap, 只有 key) =====
    use std::collections::HashSet;
    let mut set: HashSet<i32> = HashSet::new();
    set.insert(1);
    set.insert(2);
    set.insert(2);   // 重复
    println!("set = {:?}", set);   // {1, 2}
    println!("包含 1: {}", set.contains(&1));

    // 集合操作
    let a: HashSet<i32> = [1, 2, 3].iter().cloned().collect();
    let b: HashSet<i32> = [2, 3, 4].iter().cloned().collect();
    let inter: HashSet<&i32> = a.intersection(&b).collect();
    println!("交集: {:?}", inter);   // {2, 3}
}