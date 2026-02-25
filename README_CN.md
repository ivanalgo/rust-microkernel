# Rust Microkernel OS

这是一个基于 Rust 语言开发的微内核操作系统，旨在探索现代操作系统的设计与实现。项目采用微内核架构，内核仅负责最基础的 IPC、内存映射和调度，其余功能（文件系统、网络、驱动等）均运行在用户态。

## 核心特性

1.  **微内核架构**: 内核极其精简，通过 IPC 机制协调用户态服务。
2.  **Rust 安全性**: 利用 Rust 的所有权和类型系统保证内存安全。
3.  **Linux ABI 兼容**: 目标是提供 POSIX 接口，并兼容 Linux 二进制程序（ELF）。
4.  **结构化设计**: 采用 Trait 定义接口，实现模块化和可测试性。

## 目录结构

```
rust-microkernel/
├── kernel/             # 微内核核心代码
│   ├── src/main.rs     # 内核入口、中断处理、调度器
│   └── Cargo.toml
├── common/             # 内核与用户态共享的定义 (Syscall, IPC Message)
├── user/               # 用户态空间
│   ├── lib/            # 用户态基础库
│   │   └── ulib/       # 类 libc 实现，封装系统调用
│   └── services/       # 用户态服务
│       └── fs/         # 文件系统服务示例
└── Cargo.toml          # Workspace 配置
```

## 构建与运行

由于本项目依赖底层硬件特性，需要使用 Rust Nightly 版本，并配置交叉编译工具链。

### 前置要求

1.  安装 Rust Nightly:
    ```bash
    rustup install nightly
    rustup default nightly
    ```
2.  安装构建工具:
    ```bash
    cargo install bootimage
    rustup component add llvm-tools-preview
    ```

### 编译内核

```bash
cd kernel
cargo build --target x86_64-unknown-none
```

### 编译用户态服务

```bash
cd user/services/fs
cargo build --target x86_64-unknown-linux-gnu # 或者自定义的用户态 target
```

## 设计细节

### 系统调用 (Syscall)

为了兼容 Linux，我们采用与 Linux x86_64 一致的系统调用号（如 `Read=0`, `Write=1`）。
此外，定义了微内核特有的 IPC 系统调用（如 `IpcSend`, `IpcReceive`）用于进程间通信。

### 进程间通信 (IPC)

采用同步/异步消息传递机制。消息结构体 `Message` 定义在 `common` crate 中，保证内核与用户态的一致性。

### 内存管理

内核仅负责页表的映射与取消映射 (`map_page`, `unmap_page`)。具体的内存分配策略（如 `malloc`）在用户态库 (`ulib`) 中实现。
