# Rust Microkernel OS

This is a microkernel operating system developed in Rust, designed to explore the design and implementation of modern operating systems. The project adopts a microkernel architecture, where the kernel is responsible only for basic IPC, memory mapping, and scheduling, while other functions (file system, network, drivers, etc.) run in user space.

## Core Features

1.  **Microkernel Architecture**: The kernel is extremely minimal, coordinating user-space services through IPC mechanisms.
2.  **Rust Safety**: Leverages Rust's ownership and type system to ensure memory safety.
3.  **Linux ABI Compatibility**: Aims to provide POSIX interfaces and compatibility with Linux binaries (ELF).
4.  **Structured Design**: Uses Traits to define interfaces, achieving modularity and testability.

## Directory Structure

```
rust-microkernel/
├── kernel/             # Microkernel core code
│   ├── src/main.rs     # Kernel entry, interrupt handling, scheduler
│   └── Cargo.toml
├── common/             # Shared definitions between kernel and user space (Syscall, IPC Message)
├── user/               # User space
│   ├── lib/            # User space base library
│   │   └── ulib/       # libc-like implementation, wrapping system calls
│   └── services/       # User space services
│       └── fs/         # File system service example
└── Cargo.toml          # Workspace configuration
```

## Build and Run

Since this project relies on low-level hardware features, it requires the Rust Nightly version and a configured cross-compilation toolchain.

### Prerequisites

1.  Install Rust Nightly:
    ```bash
    rustup install nightly
    rustup default nightly
    ```
2.  Install build tools:
    ```bash
    cargo install bootimage
    rustup component add llvm-tools-preview
    ```

### Compile Kernel

```bash
cd kernel
cargo build --target x86_64-unknown-none
```

### Compile User Space Services

```bash
cd user/services/fs
cargo build --target x86_64-unknown-linux-gnu # Or custom user space target
```

## Design Details

### System Calls (Syscall)

To be compatible with Linux, we use system call numbers consistent with Linux x86_64 (e.g., `Read=0`, `Write=1`).
In addition, microkernel-specific IPC system calls (e.g., `IpcSend`, `IpcReceive`) are defined for inter-process communication.

### Inter-Process Communication (IPC)

Adopts a synchronous/asynchronous message passing mechanism. The `Message` struct is defined in the `common` crate to ensure consistency between the kernel and user space.

### Memory Management

The kernel is only responsible for mapping and unmapping page tables (`map_page`, `unmap_page`). Specific memory allocation strategies (e.g., `malloc`) are implemented in the user space library (`ulib`).
