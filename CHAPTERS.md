# 章节大纲 (锁定)

本文件定义全书章节结构, 编写过程中不再变更. 进度跟踪见 [PROGRESS.md](./PROGRESS.md).

## 主章 (16)

| # | 标题 | 核心主题 |
|---|------|---------|
| 01 | 介绍 | Rust 是什么, 与 C++/Go/Python 对比, 适合谁, 怎么读 |
| 02 | 安装 | rustup, cargo, rustc, VS Code + rust-analyzer, Hello World |
| 03 | 第一步 | cargo new/build/run, println!, 注释, rustfmt |
| 04 | 基础 | 变量与可变性, 标量/复合类型, 函数初步, 字符串字面量 |
| 05 | 运算符与表达式 | 算术/比较/逻辑/位运算, 范围表达式 |
| 06 | 控制流 | if/else, loop (含返回值), while, for, match 初步 |
| 07 | 所有权 | 栈堆, Move 语义, Copy/Clone, 函数传值 |
| 08 | 借用与切片 | `&` / `&mut`, 借用规则, 字符串 slice, 数组 slice |
| 09 | 结构体与枚举 | struct 三种形式, enum + Option, impl 方法 |
| 10 | 模式匹配 | match, 模式语法, if let / while let / let-else |
| 11 | 模块与 Crate | mod 树, pub 可见性, use 路径, Cargo.toml 依赖 |
| 12 | 错误处理 | panic!, Result, `?` 运算符, 自定义错误, Box<dyn Error> |
| 13 | 集合 | Vec, String, HashMap, 迭代器初步 |
| 14 | 泛型与 Trait | 泛型函数/结构体, trait 定义/实现/继承, 常用 trait |
| 15 | 闭包与迭代器 | 闭包语法, Fn/FnMut/FnOnce, 适配器 (map/filter/collect) |
| 16 | 生命周期、测试与项目 | 生命周期注解, 借用检查器, cargo test, `///` 文档, 迷你 CLI 工具 (汇总前 15 章) |

## 附录 (3, 进阶)

| # | 标题 | 核心主题 |
|---|------|---------|
| A1 | 智能指针 | Box, Rc/Arc, RefCell/Cell, 弱引用 |
| A2 | 并发与异步 | 线程 spawn/join, mpsc, Mutex, async/await, tokio 简介 |
| A3 | unsafe 与 FFI | unsafe 五大能力, extern "C", libc 调用 |

## 末章 (1)

| # | 标题 | 核心主题 |
|---|------|---------|
| 17 | 迈出下一步 | 学习资源, 社区, 常用 crate, 贡献方式 |