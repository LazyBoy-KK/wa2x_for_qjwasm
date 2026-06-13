# Wa2X WebAssembly AOT Compiler and Runtime

## Requirement

### Host

 * Rust nightly: `rustup default nightly`

## build aot compiler

```shell
# build aot compiler
cargo build -p wasm-llvm
# build aot compiler in release mode
cargo build -p wasm-llvm -r
# link to libLLVM dynamic instead of static linking
cargo build -p wasm-llvm --features=prefer-dynamic
```

## aot compile wasm file

```shell
# compile hello.wasm to hello.so
wasm-llvm ./tests/hello/hello.wasm
# compile hello.wasm to assembly (hello.s)
wasm-llvm --format=asm ./tests/hello/hello.wasm
# compile hello.wasm to LLVM text IR (hello.ll)
wasm-llvm --format=ll ./tests/hello/hello.wasm
# compile hello.wasm to ELF object file (hello.o, hello.meta.wasm and hello.meta.o)
wasm-llvm --format=object ./tests/hello/hello.wasm
# compile hello.wasm to LLVM IR bitcode (hello.bc)
wasm-llvm --format=bc ./tests/hello/hello.wasm
# output file to gaving directory
wasm-llvm ./tests/hello/hello.wasm -o /tmp
# output file to gaving location
wasm-llvm ./tests/hello/hello.wasm -o /tmp/test.so
# use different linker (e.g. cross compile)
wasm-llvm ./tests/hello/hello.wasm --linker=ld.lld
# use different linker flags
wasm-llvm ./tests/hello/hello.wasm --linker=ld.lld --ldflags="-shared -znow -ztext"
# cross compile to riscv64gcb and set target/cpu/isa extensions
wasm-llvm ./tests/printf/printf.wasm --target=riscv64-unknown-linux-gnu --mcpu=generic-rv64 --mattr=+m,+a,+d,+f,+c,+zba,+zbb,+zbs
# get list of supported cpu and isa extensions
wasm-llvm --target=riscv64-unknown-linux-gnu --mcpu=help
```

## build wasm runtime

```shell
# build wasm runtime with standard features (external_aot)
cargo build -p runtime
# build wasm runtime with JIT compiler
cargo build -p runtime --no-default-features --features=std,wat,mmap,wasi,libloading,jit,prefer-dynamic,target-all
```

## using runtime

```shell
# `./` is needed
$ runtime ./printf.so
Hello, world!
# printf.c has `return 102`
$ echo $?
102
```

```shell
# runtime with external_aot features need command `wasm-llvm` in PATH
$ runtime ./tests/coremark/coremark.wasm
2K performance run parameters for coremark.
CoreMark Size    : 666
Total ticks      : 15834
Total time (secs): 15.834000
Iterations/Sec   : 37893.141341
Iterations       : 600000
Compiler version : Clang 15.0.3 (https://github.com/llvm/llvm-project.git 4a2c05b05ed07f1f620e94f6524a8b4b2760a0b1)
Compiler flags   : -Os -g -ftlo
Memory location  : Please put data memory location here
			(e.g. code in flash, data on heap etc)
seedcrc          : 0xe9f5
[0]crclist       : 0xe714
[0]crcmatrix     : 0x1fd7
[0]crcstate      : 0x8e3a
[0]crcfinal      : 0xa14c
Correct operation validated. See README.md for run and reporting rules.
CoreMark 1.0 : 37893.141341 / Clang 15.0.3 (https://github.com/llvm/llvm-project.git 4a2c05b05ed07f1f620e94f6524a8b4b2760a0b1) -Os -g -ftlo / Heap
```

## run wasm core testsuite

```shell
$ cargo r -p testsuite -- ./tests/wasm-core/align.wast
## align.wast

**test pass: 156/156**


```

see result in TODO.md

## build for lichee

When building the runtime to lichee zero, all the compilation processes need to be completed within the lichee zero docker environment. AOT files also need to be compiled in this environment.

To build the compiler in the lichee zero docker, you need to first build LLVM 15 in this environment and link it to the wa2x wasm compiler.

[The tutorial](https://wiki.sipeed.com/soft/Lichee/zh/Zero-Doc/Start/docker_env.html) to install docker and lichee zero environment.

## trouble shooting

If you can not run AOT files, try to build the wasm file with --disable-native-init
