use std::fs;

fn main() {
    let mut stub = [0u8; 64];
    stub[0] = b'M';
    stub[1] = b'Z';
    // e_cparhdr (header size in 16-byte paragraphs = 4 -> 64 bytes)
    stub[8] = 4;
    // e_lfanew (offset to PE header = 64)
    stub[0x3C] = 64;

    fs::write("min_stub.exe", stub).unwrap();
    println!("cargo:rustc-link-arg=/STUB:min_stub.exe");
}
