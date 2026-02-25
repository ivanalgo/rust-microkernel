use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let linker_script = "linker.ld";
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let linker_path = PathBuf::from(manifest_dir).join(linker_script);

    // Tell cargo to rerun this script if the linker script changes
    println!("cargo:rerun-if-changed={}", linker_path.display());

    // Pass the linker script to the linker
    // Method 1: Tell rustc to pass -Tlinker.ld to the linker, and add the search path
    println!("cargo:rustc-link-arg=-T{}", linker_path.display());
}
