#![allow(dead_code)]
// examples/ch14/01_generics.rs
// Rust 2024 edition

// 泛型函数
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// 泛型结构体
#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

// 多个泛型参数
#[derive(Debug)]
struct Pair<T, U> {
    first: T,
    second: U,
}

impl<T> Point<T> {
    fn coords(&self) -> (&T, &T) { (&self.x, &self.y) }
}

// 仅为特定类型实现方法
impl Point<f64> {
    fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

fn main() {
    let nums = vec![34, 50, 25, 100, 65];
    let max = largest(&nums);
    println!("nums 最大 = {}", max);

    let chars = vec!['y', 'm', 'a', 'q'];
    let max_c = largest(&chars);
    println!("chars 最大 = {}", max_c);

    let p_int = Point { x: 5, y: 10 };
    let p_float = Point { x: 1.0, y: 4.0 };
    println!("p_int = {:?}", p_int);
    println!("p_float = {:?}", p_float);

    let pair = Pair { first: 1, second: "hello" };
    println!("pair = {:?}", pair);

    let dist = p_float.distance_from_origin();
    println!("p_float 距原点 = {:.2}", dist);
}