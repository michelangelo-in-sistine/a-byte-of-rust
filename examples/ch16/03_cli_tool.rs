#![allow(dead_code)]
// examples/ch16/03_cli_tool.rs
// Rust 2024 edition
// 迷你 CLI 工具: 统计文件 / 标准输入的行数 / 单词数 / 字符数
// 演示 cargo new / clap 替代 / std::env / std::fs / Result

use std::env;
use std::fs;
use std::io::{self, BufRead, BufReader};
use std::process;

#[derive(Debug)]
struct Config {
    files: Vec<String>,
    lines: bool,
    words: bool,
    chars: bool,
    bytes: bool,
}

impl Config {
    fn new() -> Self {
        Config {
            files: Vec::new(),
            lines: true,
            words: true,
            chars: true,
            bytes: false,
        }
    }

    fn from_args() -> Self {
        let mut cfg = Config::new();
        for arg in env::args().skip(1) {
            match arg.as_str() {
                "-l" => { cfg.lines = true; cfg.words = false; cfg.chars = false; }
                "-w" => { cfg.words = true; cfg.lines = false; cfg.chars = false; }
                "-c" => { cfg.bytes = true; cfg.lines = false; cfg.words = false; cfg.chars = false; }
                "-h" | "--help" => { print_help(); process::exit(0); }
                a if a.starts_with('-') => {
                    eprintln!("未知选项: {}", a);
                    process::exit(1);
                }
                _ => cfg.files.push(arg),
            }
        }
        if cfg.files.is_empty() {
            cfg.files.push("-".to_string());   // 默认 stdin
        }
        cfg
    }
}

fn print_help() {
    println!("用法: cli_tool [选项] [文件...]");
    println!();
    println!("选项:");
    println!("  -l    只显示行数");
    println!("  -w    只显示单词数");
    println!("  -c    只显示字节数");
    println!("  -h    显示帮助");
}

#[derive(Debug, Default)]
struct Counts {
    lines: usize,
    words: usize,
    chars: usize,
    bytes: usize,
}

fn count<R: BufRead>(reader: R) -> io::Result<Counts> {
    let mut c = Counts::default();
    for line in reader.lines() {
        let line = line?;
        c.lines += 1;
        c.words += line.split_whitespace().count();
        c.chars += line.chars().count();
        c.bytes += line.len() + 1;   // +1 for newline (简化)
    }
    Ok(c)
}

fn main() {
    let cfg = Config::from_args();
    let mut total = Counts::default();
    let mut first = true;

    for file in &cfg.files {
        let counts = if file == "-" {
            let stdin = io::stdin();
            count(BufReader::new(stdin.lock()))
        } else {
            match fs::File::open(file) {
                Ok(f) => count(BufReader::new(f)),
                Err(e) => {
                    eprintln!("无法打开 {}: {}", file, e);
                    process::exit(1);
                }
            }
        };

        let counts = match counts {
            Ok(c) => c,
            Err(e) => {
                eprintln!("读取 {} 失败: {}", file, e);
                process::exit(1);
            }
        };

        // 累加
        total.lines += counts.lines;
        total.words += counts.words;
        total.chars += counts.chars;
        total.bytes += counts.bytes;

        // 输出
        let parts: Vec<String> = [
            if cfg.lines { Some(format!("{:>4}", counts.lines)) } else { None },
            if cfg.words { Some(format!("{:>4}", counts.words)) } else { None },
            if cfg.chars { Some(format!("{:>4}", counts.chars)) } else { None },
            if cfg.bytes { Some(format!("{:>4}", counts.bytes)) } else { None },
        ].iter().filter_map(|x| x.clone()).collect();

        let label = if file == "-" { "" } else { file };
        if !first { print!(" "); }
        first = false;
        let label_str = if label.is_empty() { String::new() } else { format!(" {}", label) };
        print!("{}{}", parts.join(" "), label_str);
    }
    println!();

    if cfg.files.len() > 1 {
        let parts: Vec<String> = [
            if cfg.lines { Some(format!("{:>4}", total.lines)) } else { None },
            if cfg.words { Some(format!("{:>4}", total.words)) } else { None },
            if cfg.chars { Some(format!("{:>4}", total.chars)) } else { None },
            if cfg.bytes { Some(format!("{:>4}", total.bytes)) } else { None },
        ].iter().filter_map(|x| x.clone()).collect();
        println!("{} 总计", parts.join(" "));
    }
}