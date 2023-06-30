fn main() {
    cc::Build::new()
        .cpp(true)
        .include("/usr/lib/llvm/16/include/")
        .file("cpp/util.cpp")
        .file("cpp/lld.cpp")
        .compile("llvm_wrapper");
}
