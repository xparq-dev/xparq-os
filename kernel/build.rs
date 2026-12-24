use std::env;
use std::path::PathBuf;

fn main() {
    // Select the linker script per target architecture (Gate 1.5, unit
    // A1): x86_64 keeps the original kernel.ld (load address 0x100000,
    // MBR bootloader contract unchanged); aarch64 uses
    // linker-aarch64.ld (QEMU virt RAM). Other targets get no script.
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let script = match arch.as_str() {
        "x86_64" => Some("kernel.ld"),
        "aarch64" => Some("linker-aarch64.ld"),
        _ => None,
    };
    if let Some(script) = script {
        let path = manifest_dir.join(script);
        println!("cargo:rustc-link-arg=-T{}", path.display());
        println!("cargo:rerun-if-changed={}", path.display());
    }
}
