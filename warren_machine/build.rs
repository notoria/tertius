use std::env;
use std::path::Path;
use std::process::{self, Command};

fn main() {
    let out_dir = env::var_os("OUT_DIR").unwrap();
    let out_dir = out_dir.to_str().unwrap();
    let status = Command::new("nasm")
        .current_dir("src") // Work around NASM issue
        .args(&[
            "-W+error", // "-i",
            // "src",
            "-g", "-F", "dwarf", "-f", "elf64", // "src/wm.S",
            "wm.S", "-o",
        ])
        .arg(&format!("{}/wm.o", out_dir))
        .status()
        .unwrap();
    if !status.success() {
        process::exit(1)
    }
    let status = Command::new("ar")
        .args(&["crus", "libwm.a", "wm.o"])
        .current_dir(&Path::new(&out_dir))
        .status()
        .unwrap();
    if !status.success() {
        process::exit(1)
    }
    println!("cargo::rustc-link-search=native={}", out_dir);
    println!("cargo::rustc-link-lib=static=wm");
    println!("cargo::rerun-if-changed=src")
}
