# 第 02 章 安装

## 本章目标

- 在你的系统上安装 Rust 工具链 (rustup + cargo + rustc)
- 验证安装成功, 看到版本号
- 了解 Rust 工具链的组成与各自职责
- 配置好编辑器, 获得 IDE 级别的代码提示

> **前置知识**: 会使用终端 (PowerShell / bash / zsh). 不需要任何 Rust 基础.

## 什么是 rustup

**`rustup` 是 Rust 的官方工具链安装与管理器**. 类似于:

- `pyenv` (Python 多版本管理)
- `nvm` (Node 多版本管理)
- `gvm` (Go 多版本管理)

它帮你:

- 下载并安装 Rust 编译器 (`rustc`)
- 安装包管理器 (`cargo`)
- 管理多个 Rust 版本 (stable / beta / nightly)
- 根据项目自动切换版本
- 跨平台统一安装流程

> **提示**: `rustup` 安装的不是单一程序, 而是一整套"工具链". 默认会安装 stable 版的 `rustc` + `cargo` + 常用组件. 这是推荐的安装方式.

## 安装 rustup

### Windows

**方法 1 (推荐): 用 winget**

```powershell
winget install Rustlang.Rustup
```

**方法 2: 官网安装脚本**

前往 [https://rustup.rs/](https://rustup.rs/) 下载 `rustup-init.exe`, 双击运行, 按提示选择默认安装 (选项 `1`) 即可.

> **注意**: 安装过程中, 看到 *"Press the Enter key to continue"* 时直接回车; 看到 *"Choose options"* 时输入 `1` (Proceed with installation); 看到 *"Press the Enter key to continue with default toolchain"* 时再次回车.

安装完成后, **关闭并重新打开** PowerShell / Windows Terminal, 让 `PATH` 环境变量生效.

### macOS / Linux

打开终端, 运行:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

按提示输入 `1` 选择默认安装. 安装完成后, 按提示执行 (或重启终端):

```sh
source "$HOME/.cargo/env"
```

或者直接把以下内容加到 `~/.bashrc` / `~/.zshrc`:

```sh
. "$HOME/.cargo/env"
```

### 验证安装

```sh
rustc --version
cargo --version
rustup --version
```

你应该看到类似输出 (版本号可能更新):

```
rustc 1.85.0 (abc123 2025-02-20)
cargo 1.85.0 (abc123 2025-02-20)
rustup 1.27.1 (abc123 2025-02-24)
```

> **警告**: 如果提示 `command not found` / `'rustc' is not recognized`, 说明 `~/.cargo/bin` (Linux / macOS) 或 `%USERPROFILE%\.cargo\bin` (Windows) 不在 `PATH` 中. 参考上方说明添加, 然后重启终端.

## Rust 工具链的组成

一次 `rustup` 安装, 实际上给了你 5 个常用命令:

| 命令 | 作用 | 对标 |
|------|------|------|
| `rustc` | Rust 编译器, 负责把 `.rs` 编译成可执行文件 | `gcc`, `clang` |
| `cargo` | 构建 / 依赖 / 测试 / 发布 / 文档, 一站式 | `npm`, `pip`, `make` |
| `rustup` | 工具链版本管理 | `pyenv`, `nvm` |
| `rustfmt` | 强制统一代码风格, 无需争论 | `prettier`, `gofmt` |
| `clippy` | 静态分析, 上百条 lint 规则 | `eslint`, `pylint` |

### 工具链组件

`rustup` 默认还会安装几个组件:

```sh
rustup component list --installed
```

输出类似:

```
cargo-x86_64-pc-windows-msvc
clippy-x86_64-pc-windows-msvc
rust-docs-x86_64-pc-windows-msvc
rust-src-x86_64-pc-windows-msvc
rust-std-x86_64-pc-windows-msvc
rustc-x86_64-pc-windows-msvc
rustfmt-x86_64-pc-windows-msvc
```

- `rust-std`: 标准库 (绝大多数程序都依赖)
- `rust-docs`: 本地文档 (`rustup doc` 打开)
- `rust-src`: 标准库源码, 给 IDE / rust-analyzer 用
- `clippy`: lint
- `rustfmt`: 格式化

## 查看本地文档

Rust 文档质量极高, 完全离线可用:

```sh
rustup doc                    # 打开默认浏览器看 std / book / reference
rustup doc --book             # The Rust Programming Language (官方教程)
rustup doc --std              # 标准库 API 文档
rustup doc --reference        # 语言参考
rustup doc --clippy           # clippy lint 列表
```

> **提示**: 编写 Rust 代码时, 如果不确定某个函数怎么用, **优先看 `rustup doc` 而不是 Google**. 文档是权威且完整的, 还能避免错过新特性.

## 编辑器配置

Rust 生态的工具链与 IDE 解耦, 你可以用任何编辑器, 通过 **language server 协议 (LSP)** 获得 IDE 级别的体验. `rust-analyzer` 是目前的事实标准 LSP 实现.

### VS Code (强烈推荐)

1. 安装 [VS Code](https://code.visualstudio.com/)
2. 安装扩展: [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)
3. (可选) 安装扩展: [CodeLLDB](https://marketplace.visualstudio.com/items?itemName=vadimcn.vscode-lldb) (调试用)
4. (可选) 安装扩展: [Even Better TOML](https://marketplace.visualstudio.com/items?itemName=tamasfe.even-better-toml) (编辑 `Cargo.toml` 友好)

`rust-analyzer` 会给你:

- 实时类型检查 (写错立刻红波浪线)
- 自动补全 (IntelliSense)
- 跳转到定义 / 查找引用
- 重命名重构
- 内联类型提示
- 悬浮文档 (hover)

> **提示**: 第一次打开 Rust 项目时, `rust-analyzer` 会花几秒到几十秒索引标准库, 之后就会非常流畅. 如果卡顿, 在 VS Code 设置里把 `rust-analyzer.cargo.buildScripts.enable` 设为 `false`, 或在项目根目录创建 `.vscode/settings.json` 优化.

### JetBrains 系列

[RustRover](https://www.jetbrains.com/rust/) (JetBrains 官方 Rust IDE, 2024 起独立, 之前作为 IntelliJ 插件) 提供完整的 Rust 支持: 智能提示, 重构, 调试, 性能分析, 内置 Cargo, 数据库工具等. 适合已经习惯 JetBrains 生态的开发者.

### Vim / Neovim

- `vim-lsp` + `rust-analyzer` (官方推荐)
- `coc.nvim` + `coc-rust-analyzer`
- `nvim-lspconfig` + `rust-analyzer`

### 其它编辑器

- **Helix**: 内置 LSP, 开箱即用 (`rust-analyzer` 自动发现)
- **Zed**: 新兴高性能编辑器, Rust 原生, 内置 Rust 支持
- **Sublime Text**: LSP-grammarly + rust-analyzer
- **Emacs**: `lsp-mode` + `rust-analyzer`, 或 `eglot`

## Cargo: 你的新朋友

`cargo` 是 Rust 的构建系统, 也是包管理器. 你会用它做所有事情: 编译, 运行, 测试, 添加依赖, 发布 crate.

```sh
cargo new hello_world          # 创建一个新项目 (二进制)
cargo new --lib my_library     # 创建一个库
cargo build                    # 编译
cargo run                      # 编译并运行
cargo test                     # 运行测试
cargo doc --open               # 生成并打开文档
cargo add serde                # 添加依赖 (需要 1.62+)
cargo update                   # 更新依赖
cargo publish                  # 发布到 crates.io
cargo fmt                      # 格式化代码
cargo clippy                   # 静态检查
```

> **提示**: 第 3 章我们会深入 `cargo`. 现在你只需要知道 `cargo run` 是你日常最常用的命令.

## 更新与卸载

### 更新 Rust

```sh
rustup update                  # 更新所有已安装工具链
rustup update stable           # 只更新 stable
```

### 安装 nightly

```sh
rustup install nightly         # 安装 nightly 版本
rustup default nightly         # 切换默认到 nightly
rustup default stable          # 切回 stable
```

nightly 版有一些 unstable 特性, 适合探索前沿. 本书所有示例都在 **stable** 上验证.

### 卸载

```sh
rustup self uninstall          # 卸载 rustup 及其管理的所有工具链
```

## 离线备用方案

如果你无法访问外网, 或者处于受限网络环境:

1. **本地 docs**: `rustup doc` 完全离线
2. **本地源码**: `rustup component add rust-src` 安装标准库源码
3. **国内镜像**: `RUSTUP_DIST_SERVER=https://mirrors.tuna.tsinghua.edu.cn/rustup rustup` 可临时切换镜像
4. **crates.io 镜像**: 在 `~/.cargo/config.toml` 中配置:
   ```toml
   [source.crates-io]
   replace-with = "ustc"
   [source.ustc]
   registry = "sparse+https://mirrors.ustc.edu.cn/crates.io-index/"
   ```
   (此例使用中国科学技术大学镜像; 其它常用镜像: 清华, 阿里, 字节, rsproxy.)

## 小结

本章我们完成了:

- **安装 rustup** (Windows / macOS / Linux)
- **验证安装**: `rustc --version` / `cargo --version`
- **了解 Rust 工具链**: rustc / cargo / rustup / rustfmt / clippy 五件套
- **配置编辑器**: VS Code + rust-analyzer 强烈推荐
- **首次接触 cargo**: `cargo new` / `build` / `run` 命令
- **离线资料**: `rustup doc` 完全离线
- **国内网络**: crates.io 镜像配置示例

如果 `rustc --version` 输出了正确版本号, 你的 Rust 环境就准备好了. 下一章我们将用 `cargo` 真正动手创建并运行第一个项目, 了解 cargo 的完整工作流.

## 动手试一试

1. **安装验证**: 在终端运行 `rustc --version`, `cargo --version`, `rustup --version`, 把三行输出截图或复制到笔记中
2. **本地文档**: 运行 `rustup doc --book`, 浏览 "The Rust Programming Language" 官方教程首页 (可不读, 只看看官方教程长什么样)
3. **编辑器配置**: 用你常用的编辑器 (推荐 VS Code) 安装 `rust-analyzer`, 然后新建一个 `test.rs` 文件, 输入 `fn main() {}`, 看是否能得到语法高亮和自动补全
4. **(挑战)** 运行 `rustup show`, 解读输出 —— 它告诉了你哪些关于当前工具链的信息?