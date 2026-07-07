# A Byte of Rust

> 一本面向有编程经验初学者的 Rust 中文入门书.

本书模仿 *A Byte of Python* 的简明风格, 通过 20 个章节 (16 主章 + 3 进阶附录 + 1 末章) 系统讲解 Rust 的关键概念. 每章配套独立可运行的 `.rs` 示例代码, 支持在线 [Rust Playground](https://play.rust-lang.org/) 试运行.

## 阅读路径

- 在线版: 克隆本仓库后用任意 Markdown 阅读器打开 `src/` 下的章节
- PDF 版: 运行 `make pdf` 或 `build.ps1 -Target pdf` 生成 `build/a-byte-of-rust.pdf`
- EPUB 版: 运行 `make epub` 或 `build.ps1 -Target epub` 生成 `build/a-byte-of-rust.epub`
- HTML 版: 运行 `make html` 或 `build.ps1 -Target html` 生成可浏览的 HTML

## 章节目录

完整大纲见 [CHAPTERS.md](./CHAPTERS.md). 进度跟踪见 [PROGRESS.md](./PROGRESS.md).

| # | 标题 |
|---|------|
| 01 | 介绍 |
| 02 | 安装 |
| 03 | 第一步 |
| 04 | 基础 |
| 05 | 运算符与表达式 |
| 06 | 控制流 |
| 07 | 所有权 |
| 08 | 借用与切片 |
| 09 | 结构体与枚举 |
| 10 | 模式匹配 |
| 11 | 模块与 Crate |
| 12 | 错误处理 |
| 13 | 集合 |
| 14 | 泛型与 Trait |
| 15 | 闭包与迭代器 |
| 16 | 生命周期、测试与项目 |
| A1 | 智能指针 (进阶) |
| A2 | 并发与异步 (进阶) |
| A3 | unsafe 与 FFI (进阶) |
| 17 | 迈出下一步 |

## 代码示例

所有示例位于 `examples/` 目录, 按章节组织 (如 `examples/ch07/`). 验证全部示例可编译:

```sh
cd examples
cargo build --examples
```

各示例也可单独运行:

```sh
cargo run --example ch07_01_move
```

运行单元测试 (第 16 章):

```sh
cargo test --example ch16_02_tests
```

## 环境要求

- **Rust 2024 edition** (Rust 1.85+)
- **Doxygen 1.9+** (生成 PDF/HTML, 可选)
- **XeLaTeX** (PDF 编译, 需要 Noto Sans CJK 或等价中文字体, 可选)
- **pandoc** (生成 EPUB, 可选)
- **make** (Linux/macOS) 或 **PowerShell** (Windows)

## 版权与许可

本书采用 [CC BY-NC-SA 4.0](https://creativecommons.org/licenses/by-nc-sa/4.0/) (知识共享 - 署名 - 非商业性使用 - 相同方式共享 4.0 国际) 协议发布. 详见 [LICENSE](./LICENSE) 文件.

- ✅ **自由分享**: 教学, 学习, 个人使用, 翻译, 修改均可
- ✅ **必须署名**: 保留原作者署名, 注明是否修改
- ❌ **禁止商用**: 不得用于商业目的
- ❌ **衍生同源**: 衍生作品必须用相同许可

参考 *A Byte of Python* 的章节结构与风格, 但内容为 Rust 原创中文教程.

## 致谢

- [Swaroop C H](https://github.com/swaroopch) - 《A Byte of Python》作者
- Rust 社区 - The Rust Programming Language
- 所有 Rust 工具链贡献者