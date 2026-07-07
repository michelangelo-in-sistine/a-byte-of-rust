// examples/ch12/02_custom_error.rs
// Rust 2024 edition

use std::fmt;
use std::io;

// ===== 自定义错误枚举 =====
#[derive(Debug)]
pub enum AppError {
    Io(io::Error),
    Parse(String),
    OutOfRange { value: i32, min: i32, max: i32 },
    Custom(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "IO 错误: {}", e),
            AppError::Parse(s) => write!(f, "解析错误: {}", s),
            AppError::OutOfRange { value, min, max } => {
                write!(f, "值 {} 超出范围 [{}, {}]", value, min, max)
            }
            AppError::Custom(s) => write!(f, "自定义错误: {}", s),
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AppError::Io(e) => Some(e),
            _ => None,
        }
    }
}

// 让 io::Error 自动转为 AppError
impl From<io::Error> for AppError {
    fn from(e: io::Error) -> Self { AppError::Io(e) }
}

// 解析 + 范围检查
fn parse_score(s: &str) -> Result<i32, AppError> {
    let n: i32 = s.parse().map_err(|_| AppError::Parse(s.to_string()))?;
    if !(0..=100).contains(&n) {
        return Err(AppError::OutOfRange { value: n, min: 0, max: 100 });
    }
    Ok(n)
}

// 多步操作组合
fn load_and_check(path: &str) -> Result<i32, AppError> {
    let content = std::fs::read_to_string(path)?;   // io::Error -> AppError::Io
    let first_line = content.lines().next().ok_or_else(|| {
        AppError::Custom("文件为空".to_string())
    })?;
    parse_score(first_line)
}

fn main() {
    // 自定义错误
    let r1 = parse_score("85");
    println!("parse_score(85) = {:?}", r1);

    let r2 = parse_score("abc");
    println!("parse_score(abc) = {:?}", r2);

    let r3 = parse_score("150");
    println!("parse_score(150) = {:?}", r3);

    // 错误信息格式化
    let r4 = parse_score("999");
    if let Err(e) = r4 {
        println!("Display: {}", e);
        println!("Debug:   {:?}", e);
    }

    // 复合操作
    let r5 = load_and_check("examples/Cargo.toml");
    println!("load_and_check = {:?}", r5);
}