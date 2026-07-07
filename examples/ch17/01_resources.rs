#![allow(dead_code)]
// examples/ch17/01_resources.rs
// Rust 2024 edition
// 资源汇总示例: 演示常用 crate 的用法
// (本示例是文档性, 不需要全部可用, 仅展示典型 API)

fn main() {
    println!("=== Rust 学习路径示例 ===\n");

    // ===== 1. 序列化 / 反序列化 (serde) =====
    // 概念演示 (需 cargo add serde + serde_json):
    // use serde::{Serialize, Deserialize};
    // #[derive(Serialize, Deserialize, Debug)]
    // struct User { name: String, age: u8 }
    // let u = User { name: "Alice".to_string(), age: 30 };
    // let json = serde_json::to_string(&u).unwrap();
    // let u2: User = serde_json::from_str(&json).unwrap();
    println!("[serde]    JSON 序列化 / 反序列化 (业界标准)");

    // ===== 2. HTTP 客户端 (reqwest) =====
    // 概念演示 (需 cargo add reqwest):
    // let body = reqwest::get("https://api.github.com")
    //     .await?.text().await?;
    println!("[reqwest]  异步 HTTP 客户端");

    // ===== 3. 异步运行时 (tokio) =====
    // 概念演示 (需 cargo add tokio):
    // #[tokio::main] async fn main() { ... }
    println!("[tokio]    异步运行时 (A2 章已介绍)");

    // ===== 4. 命令行参数解析 (clap) =====
    // 概念演示 (需 cargo add clap):
    // use clap::Parser;
    // #[derive(Parser)] struct Cli { name: String }
    println!("[clap]     命令行参数解析 (derive 宏式 API)");

    // ===== 5. 错误处理增强 (anyhow / thiserror) =====
    // anyhow: 简单, Box<dyn Error> 替代
    // thiserror: 自定义错误 enum, 派生 Display + Error
    println!("[anyhow]   应用层错误: anyhow::Result<T>");
    println!("[thiserror] 库层错误: #[derive(thiserror::Error)]");

    // ===== 6. 日志 (log / tracing) =====
    println!("[log/tracing] 结构化日志");

    // ===== 7. 数据库 (sqlx / diesel) =====
    println!("[sqlx]     异步 SQL, 编译期 SQL 校验");
    println!("[diesel]   同步 ORM, 类型安全查询");

    // ===== 8. Web 框架 (axum / actix-web) =====
    println!("[axum]     基于 tokio + tower 的 Web 框架");
    println!("[actix-web] 高性能 Web 框架");

    // ===== 9. WebAssembly (wasm-bindgen) =====
    println!("[wasm-pack] Rust -> WebAssembly 一键打包");

    // ===== 10. 嵌入式 (embedded-hal) =====
    println!("[embedded-hal] 嵌入式硬件抽象层");

    // ===== 11. 游戏引擎 (bevy) =====
    println!("[bevy]     数据驱动的 ECS 游戏引擎");

    // ===== 12. 数值计算 (ndarray) =====
    println!("[ndarray]  N 维数组, NumPy 风格");

    // ===== 13. 加密 (ring / rustls) =====
    println!("[rustls]   现代 TLS 库");

    println!("\n=== 选择适合你领域的 crate ===");
}