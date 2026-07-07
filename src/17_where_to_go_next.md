# 第 17 章 迈出下一步

## 本章目标

- 给出**完整的学习路径**与资源
- 推荐**领域常用 crate**
- 介绍 Rust **社区**与**贡献方式**
- 鼓励"边做边学"的项目驱动学习法

> **恭喜你**读完了《A Byte of Rust》! 本章是末章, 帮你把"读完"变成"会用".

## 学习路径图

```text
入门 (本书)
  ↓
进阶阅读
  ↓
选择一个领域深入
  ↓
做 3-5 个真实项目
  ↓
参与开源 / 找工作
  ↓
成为社区贡献者
```

## 必读资源

### 官方文档 (English)

| 资源 | 说明 | 适合 |
|---|---|---|
| [The Rust Book](https://doc.rust-lang.org/book/) | 官方系统教程, 最权威 | 所有人, 必读 |
| [Rust by Example](https://doc.rust-lang.org/rust-by-example/) | 一段代码一个概念 | 喜欢看代码的 |
| [The Rustonomicon](https://doc.rust-lang.org/nomicon/) | unsafe / 底层魔法 | 进阶 |
| [std 文档](https://doc.rust-lang.org/std/) | 标准库 API 索引 | 日常查询 |
| [cargo book](https://doc.rust-lang.org/cargo/) | cargo 完整手册 | 构建相关 |
| [rustdoc book](https://doc.rust-lang.org/rustdoc/) | 文档生成 | 写库时 |

### 中文资源

| 资源 | 说明 |
|---|---|
| [Rust 语言圣经 (Rust Course)](https://course.rs/) | 通俗中文教程, 内容全面 |
| [Rust 异步编程](https://huangjj27.github.io/async-book/) | Tokio 异步中文实践 |
| [RustPrimer](https://rustcc.github.io/RustPrimer/) | 中文社区教程合集 |
| [Rustcc 社区](https://rustcc.cn/) | 中文 Rust 论坛 |
| [知乎 Rust 话题](https://www.zhihu.com/topic/19559498) | 中文讨论 |

### 视频

- [Rust 官方 YouTube 频道](https://www.youtube.com/channel/UCaYHCUwR3ocQ3m-9Pje9kgg) (英文)
- [Jon Gjengset YouTube](https://www.youtube.com/c/JonGjengset) (深度专题, 强烈推荐)
- B 站搜索 "Rust 入门" 大量中文教程

## 练习平台

| 平台 | 特点 | 适合 |
|---|---|---|
| [Rustlings](https://github.com/rust-lang/rustlings) | 小练习, 修代码补全 | 巩固语法 |
| [Exercism Rust Track](https://exercism.org/tracks/rust) | 真实小问题 | 算法 + 实践 |
| [LeetCode](https://leetcode.cn/) | 算法题 (Rust 已支持) | 面试准备 |
| [Codewars](https://www.codewars.com/) | 趣味挑战 | 巩固语言 |
| [Advent of Code](https://adventofcode.com/) | 年度解谜 | 节日挑战 |

## 领域常用 Crate

### Web 后端

| Crate | 用途 |
|---|---|
| `axum` | 现代化 Web 框架, 基于 tokio + tower (推荐) |
| `actix-web` | 高性能 Web 框架 |
| `rocket` | 易用 Web 框架 |
| `warp` | 函数式 Web 框架 |
| `reqwest` | 异步 HTTP 客户端 |
| `hyper` | 底层 HTTP 实现 |

### 数据 / 序列化

| Crate | 用途 |
|---|---|
| `serde` | 序列化框架, 必装 |
| `serde_json` | JSON 支持 |
| `serde_yaml` | YAML 支持 |
| `toml` | TOML 解析 (Rust 自己的配置格式) |
| `bincode` | 高效二进制序列化 |
| `protobuf` / `prost` | Protobuf 支持 |

### 异步 / 并发

| Crate | 用途 |
|---|---|
| `tokio` | 事实标准异步运行时 (A2 章介绍) |
| `async-std` | 另一种异步运行时 |
| `futures` | Future 工具集 |
| `rayon` | 数据并行 (CPU bound) |

### 命令行

| Crate | 用途 |
|---|---|
| `clap` | 参数解析 (推荐 derive 模式) |
| `indicatif` | 进度条 |
| `dialoguer` | 交互式问答 |
| `colored` | 终端彩色输出 |

### 错误处理

| Crate | 用途 |
|---|---|
| `anyhow` | 应用层 `Result<T, anyhow::Error>` |
| `thiserror` | 库层 `enum Error + #[derive(Error)]` |

### 数据库

| Crate | 用途 |
|---|---|
| `sqlx` | 异步 SQL, 编译期 SQL 校验 |
| `diesel` | 同步 ORM |
| `sea-orm` | 异步 ORM |
| `redis` | Redis 客户端 |
| `mongodb` | MongoDB 驱动 |

### 测试

| Crate | 用途 |
|---|---|
| `proptest` | 基于属性的测试 |
| `mockall` | Mock 框架 |
| `criterion` | 性能基准测试 |
| `pretty_assertions` | 美化 assert 输出 |

### 其他领域

| 领域 | 推荐 Crate |
|---|---|
| WebAssembly | `wasm-bindgen`, `wasm-pack`, `yew` |
| 嵌入式 | `embedded-hal`, `rtic`, `cortex-m` |
| 游戏 | `bevy`, `amethyst` |
| GUI | `egui`, `iced`, `tauri` |
| 数值计算 | `ndarray`, `nalgebra` |
| 加密 | `ring`, `rustls`, `aes-gcm` |
| 操作系统 | `libc`, `nix` |
| 编译器 | `syn`, `quote`, `proc-macro2` |

## 项目驱动学习

读完本书, **最好的学习方式是做项目**. 推荐 5 个适合新手的项目:

### 1. 命令行 todo 工具
- 技能: 文件 I/O, JSON 序列化 (serde), 错误处理
- 涉及 crate: `clap`, `serde`, `serde_json`, `anyhow`

### 2. Markdown 博客生成器
- 技能: 文件遍历, 字符串处理, 模板
- 涉及 crate: `pulldown-cmark`, `tera`, `clap`

### 3. HTTP API 客户端
- 技能: 异步编程, JSON 解析, 错误处理
- 涉及 crate: `reqwest`, `tokio`, `serde`

### 4. Web 服务器 (axum)
- 技能: 异步, 路由, 中间件
- 涉及 crate: `axum`, `tokio`, `tower`, `serde`

### 5. 简单 Redis clone
- 技能: 异步 I/O, 协议解析, 性能
- 涉及 crate: `tokio`, `bytes`

## Rust 社区

### 英文社区

- [users.rust-lang.org](https://users.rust-lang.org/) - 官方论坛
- [/r/rust](https://www.reddit.com/r/rust/) - Reddit
- [This Week in Rust](https://this-week-in-rust.org/) - 每周精选
- [Rust Discord](https://discord.gg/rust-lang) - 实时聊天

### 中文社区

- [Rustcc 论坛](https://rustcc.cn/)
- [Rust 知乎专栏](https://zhuanlan.zhihu.com/rust-lang)
- [Rust 中文 Telegram](https://t.me/rust_zh)
- [RustCC 公众号]

## 贡献方式

Rust 是真正"由社区驱动"的开源项目, 任何人都有贡献机会:

1. **写 crate** - 你工作中需要的功能, 也许别人也需要
2. **翻译文档** - 中文化是长期需要
3. **提 Issue / PR** - 几乎每个 crate 都欢迎贡献
4. **回答问题** - 在论坛 / Discord 帮助新手
5. **写教程** - 像本书一样, 帮助更多人来学

> **第一个 PR 建议**: 找一个标注 `good first issue` 的 issue, 改个文档 / 修个 typo / 加个测试.

## 找 Rust 工作

| 方向 | 公司 / 机会 |
|---|---|
| 系统编程 | Cloudflare, Amazon, Microsoft, Google |
| Web 后端 | Discord, Cloudflare Workers, Figma |
| 区块链 | Solana, Polkadot, Near, Cosmos |
| 数据库 | TiKV (PingCAP), Materialize, InfluxData |
| 嵌入式 | 各大硬件公司 |
| WebAssembly | Fermyon, Suborbital |
| 开源 | 各种 OSS 基金会项目 |

> **薪资参考**: Rust 工程师在欧美, 高级岗位 200K-500K+ USD / 年. 国内一线 50K-150K+ RMB / 月 (2024 数据).

## 给读者的最后建议

1. **坚持写代码** - 每周至少 5 小时, 比一次性学 50 小时有效
2. **读优秀开源项目** - `tokio`, `ripgrep`, `fd`, `bat`, `deno` 都是学习好材料
3. **加入社区** - 提问 / 回答 / 分享, 教别人是最好的学
4. **不要怕编译器** - 它的错误信息是最好的老师
5. **拥抱所有权** - 一旦理解, 你会爱上这种"编译器帮你挡 bug"的感觉

## 写在最后

Rust 不是银弹, 它**有学习曲线**, **编译慢**, **生态还在发展**. 但它也**给你前所未有的安全感**和**性能**, 让系统编程**不再令人恐惧**.

如果你读完了本书, 你已经走过了最陡的一段. 接下来, 用项目驱动继续学习, 用 Rust 解决你真实的问题.

**祝你在 Rust 之旅中玩得开心! 🦀**

## 资源链接速查

```text
官方:   https://www.rust-lang.org/
中文:   https://rustcc.cn/
教程:   https://course.rs/
练习:   https://github.com/rust-lang/rustlings
crates: https://crates.io/
文档:   https://docs.rs/
社区:   https://users.rust-lang.org/
新闻:   https://this-week-in-rust.org/
本书:   https://github.com/lvhaifeng/a-byte-of-rust
```

> **本书所有源码**: `src/` 目录, 配套示例 `examples/` 目录. 欢迎提 Issue / PR.

🦀 Happy Rusting!