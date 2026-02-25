# Makefile for Rust Microkernel

# Configuration
KERNEL_BIN := target/x86_64-unknown-none/debug/kernel
USER_FS_BIN := target/x86_64-unknown-linux-gnu/debug/fs_service
QEMU := qemu-system-x86_64
QEMU_ARGS := -serial stdio -display none

.PHONY: all build run clean user kernel

all: build

# Build everything
build: kernel user

# Build the kernel
kernel:
	@echo "Building Kernel..."
	cargo build --package kernel --target x86_64-unknown-none

# Build user space services
user:
	@echo "Building User Services..."
	cargo build --package fs_service --target x86_64-unknown-linux-gnu

# Run the kernel in QEMU
# 1. Build bootable image using 'boot' helper
# 2. Launch QEMU manually
run:
	@echo "Building bootable image..."
	cargo run --package boot
	@echo "Launching QEMU..."
	$(QEMU) $(QEMU_ARGS) -drive format=raw,file=target/kernel_build/x86_64-unknown-none/debug/disk.img

# Clean build artifacts
clean:
	cargo clean

# Check code
check:
	cargo check --target x86_64-unknown-none

# Generate documentation
doc:
	cargo doc --open
