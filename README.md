# A very small hello world program
This is a very small hello world program, made with `no_std` Rust and the `windows-sys` crate as well as linker optimizations

# Details
1. uses `no_std` and `no_main` to not link the whole Rust `std`
2. uses `windows-sys` crate to directly call `WriteConsoleA` function
3. uses symbol stripping as well as panic aborting and some other linker optimizations
4. Reduces the size of the MS DOS stub header, in `build.rs`