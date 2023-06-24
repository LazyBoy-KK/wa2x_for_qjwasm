use wasm_llvm::ParserContext;

fn main() {
    color_eyre::install().unwrap();
    const ADD: &str = "../tests/add/add.wasm";
    const HELLO: &str = "../tests/hello/hello.wasm";
    const PRINTF: &str = "../tests/printf/printf.wasm";
    const CORE: &str = "../tests/coremark/coremark.wasm";
    const TEST: &str = "../test.wasm";
    let ctx = inkwell::context::Context::create();
    let buf = std::fs::read(CORE).unwrap();
    let mut ctx = ParserContext::new(&ctx);
    ctx.parse_wasm_bytes(&buf).unwrap();
}