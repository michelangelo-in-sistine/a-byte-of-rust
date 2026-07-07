#![allow(dead_code)]
// examples/ch16/02_tests.rs
// Rust 2024 edition

fn add(a: i32, b: i32) -> i32 { a + b }

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 { Err(String::from("除数为 0")) } else { Ok(a / b) }
}

#[derive(Debug, PartialEq)]
struct Point { x: i32, y: i32 }

impl Point {
    fn new(x: i32, y: i32) -> Self { Point { x, y } }
    fn distance(&self, other: &Point) -> f64 {
        let dx = (self.x - other.x) as f64;
        let dy = (self.y - other.y) as f64;
        (dx * dx + dy * dy).sqrt()
    }
}

fn main() {
    // 这里只演示运行, 测试在下面 #[cfg(test)] 模块
    println!("2 + 3 = {}", add(2, 3));
    println!("distance = {}", Point::new(0, 0).distance(&Point::new(3, 4)));
}

// ===== 单元测试 =====
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn test_divide_ok() {
        assert!(divide(10.0, 2.0).is_ok());
        assert_eq!(divide(10.0, 2.0).unwrap(), 5.0);
    }

    #[test]
    fn test_divide_err() {
        let r = divide(10.0, 0.0);
        assert!(r.is_err());
        assert_eq!(r.unwrap_err(), "除数为 0");
    }

    #[test]
    fn test_point_distance() {
        let p1 = Point::new(0, 0);
        let p2 = Point::new(3, 4);
        assert_eq!(p1.distance(&p2), 5.0);
    }

    #[test]
    #[should_panic]
    fn test_panic() {
        let _ = vec![1, 2, 3][99];
    }

    // 自定义错误信息
    #[test]
    fn test_with_message() {
        let p = Point::new(1, 2);
        assert_eq!(p, Point::new(1, 2), "point 不相等: {:?}", p);
    }
}