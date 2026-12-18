use std::fs;

fn main() {
    let mut stub = [0u8; 64];
    stub[0] = b'M';
    stub[1] = b'Z';
    stub[8] = 4;
    stub[0x3C] = 64;

    fs::write("target/header.exe", stub).unwrap();
    println!("cargo:rustc-link-arg=/STUB:target/header.exe");
}
