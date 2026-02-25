use std::{process::Command, path::PathBuf};
use bootloader::BiosBoot;

fn main() {
    // 1. Build the kernel
    let kernel_path = build_kernel();
    
    // 2. Create the bootable disk image
    let image_path = create_disk_image(&kernel_path);
    
    // 3. Print the image path for Makefile to use
    // run_qemu(&image_path); // Managed by Makefile now
}

fn build_kernel() -> PathBuf {
    println!("Building kernel...");
    let status = Command::new("cargo")
        .args(&[
            "build", 
            "--package", "kernel", 
            "--target", "x86_64-unknown-none",
            "--target-dir", "target/kernel_build"
        ])
        .status()
        .expect("Failed to execute cargo build");
        
    if !status.success() {
        panic!("Kernel build failed");
    }
    
    // Assume target directory structure
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let kernel_path = PathBuf::from(manifest_dir)
        .parent().unwrap() // workspace root
        .join("target/kernel_build/x86_64-unknown-none/debug/kernel");
        
    if !kernel_path.exists() {
        panic!("Kernel binary not found at {}", kernel_path.display());
    }
    
    kernel_path
}

fn create_disk_image(kernel_path: &PathBuf) -> PathBuf {
    println!("Creating disk image...");
    let boot = BiosBoot::new(kernel_path);
    
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let image_path = PathBuf::from(manifest_dir)
        .parent().unwrap()
        .join("target/kernel_build/x86_64-unknown-none/debug/disk.img");
        
    // Ensure parent dir exists
    if let Some(parent) = image_path.parent() {
        std::fs::create_dir_all(parent).unwrap();
    }
        
    boot.create_disk_image(&image_path).expect("Failed to create disk image");
    println!("Disk image created at {}", image_path.display());
    image_path
}

fn run_qemu(image_path: &PathBuf) {
    println!("Running QEMU...");
    let mut cmd = Command::new("qemu-system-x86_64");
    cmd.arg("-drive").arg(format!("format=raw,file={}", image_path.display()));
    cmd.arg("-serial").arg("stdio");
    cmd.arg("-display").arg("none"); // No graphical output for now
    
    let mut child = cmd.spawn().expect("Failed to start QEMU");
    child.wait().expect("QEMU failed");
}
