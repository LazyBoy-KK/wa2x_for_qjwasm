fn main() {
    println!("cargo:rustc-link-arg=-Wl,--dynamic-list={}/dynsyms.txt", std::env::var("CARGO_MANIFEST_DIR").unwrap())
}