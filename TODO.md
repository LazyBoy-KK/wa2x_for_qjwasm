# aot

## pass ratio of testsuite

total pass tatio: 27628/28247 = 97.8%

| item                        | pass | total | status                    |
| --------------------------- | ---- | ----- | ------------------------- |
| address.wast                | 232  | 260   | DCE?                      |
| align.wast                  | 162  | 162   | pass                      |
| atomic.wast                 | 314  | 314   | pass                      |
| atomic_wait_notify.wast     | 21   | 21    | pass(uaf!!!)              |
| binary-leb128.wast          | 91   | 91    | pass                      |
| binary.wast                 | 112  | 112   | pass                      |
| block.wast                  | 223  | 223   | pass                      |
| br.wast                     | 97   | 97    | pass                      |
| br_if.wast                  | 118  | 118   | pass                      |
| br_table.wast               | 174  | 174   | pass                      |
| bulk.wast                   | 117  | 117   | pass                      |
| call.wast                   | 89   | 91    | todo: stackoverflow check |
| call_indirect.wast          | 168  | 170   | todo: stackoverflow check |
| comments.wast               | 7    | 8     | parser error              |
| const.wast                  | 778  | 778   | pass                      |
| conversions.wast            | 619  | 619   | pass                      |
| custom.wast                 | 11   | 11    | pass                      |
| data.wast                   | 61   | 61    | pass                      |
| elem.wast                   | 94   | 98    | todo: ref                 |
| endianness.wast             | 69   | 69    | pass                      |
| exports.wast                | 96   | 96    | pass                      |
| f32.wast                    | 2370 | 2514  | todo: nan canonical       |
| f32_bitwise.wast            | 364  | 364   | pass                      |
| f32_cmp.wast                | 2407 | 2407  | pass                      |
| f64.wast                    | 2370 | 2514  | todo: nan canonical       |
| f64_bitwise.wast            | 364  | 364   | pass                      |
| f64_cmp.wast                | 2407 | 2407  | pass                      |
| fac.wast                    | 7    | 8     | todo: stackoverflow check |
| float_exprs.wast            | 900  | 900   | pass                      |
| float_literals.wast         | 179  | 179   | pass                      |
| float_memory.wast           | 90   | 90    | pass                      |
| float_misc.wast             | 441  | 441   | pass                      |
| forward.wast                | 5    | 5     | pass                      |
| func.wast                   | 172  | 172   | pass                      |
| func_ptrs.wast              | 36   | 36    | pass                      |
| global.wast                 | 108  | 108   | pass                      |
| i32.wast                    | 460  | 460   | pass                      |
| i64.wast                    | 416  | 416   | pass                      |
| if.wast                     | 241  | 241   | pass                      |
| imports.wast                | 180  | 186   | runtime check             |
| inline-module.wast          | 1    | 1     | pass                      |
| int_exprs.wast              | 96   | 108   | const fold?               |
| int_literals.wast           | 51   | 51    | pass                      |
| labels.wast                 | 29   | 29    | pass                      |
| left-to-right.wast          | 96   | 96    | pass                      |
| linking.wast                | 79   | 121   | crash  !!!                |
| load.wast                   | 97   | 97    | pass                      |
| local_get.wast              | 36   | 36    | pass                      |
| local_set.wast              | 53   | 53    | pass                      |
| local_tee.wast              | 97   | 97    | pass                      |
| loop.wast                   | 120  | 120   | pass                      |
| memory.wast                 | 88   | 88    | pass                      |
| memory_copy.wast            | 4450 | 4450  | pass                      |
| memory_fill.wast            | 100  | 100   | pass                      |
| memory_grow.wast            | 96   | 96    | pass                      |
| memory_init.wast            | 240  | 240   | pass                      |
| memory_redundancy.wast      | 8    | 8     | pass                      |
| memory_size.wast            | 42   | 42    | pass                      |
| memory_trap.wast            | 182  | 182   | pass                      |
| names.wast                  | 486  | 486   | pass                      |
| nop.wast                    | 88   | 88    | pass                      |
| obsolete-keywords.wast      | 11   | 11    | pass                      |
| ref_func.wast               | 5    | 17    | todo:ref                  |
| ref_is_null.wast            | 2    | 16    | todo:ref                  |
| ref_null.wast               | 3    | 3     | pass                      |
| return.wast                 | 84   | 84    | pass                      |
| select.wast                 | 148  | 148   | pass                      |
| skip-stack-guard-page.wast  | 0    | 10    | todo: stackoverflow check |
| stack.wast                  | 7    | 7     | pass                      |
| start.wast                  | 20   | 20    | pass                      |
| store.wast                  | 68   | 68    | pass                      |
| switch.wast                 | 28   | 28    | pass                      |
| table-sub.wast              | 2    | 2     | pass                      |
| table.wast                  | 19   | 19    | pass                      |
| table_copy.wast             | 1728 | 1728  | pass                      |
| table_fill.wast             | 43   | 45    | todo:ref                  |
| table_get.wast              | 16   | 16    | todo:ref                  |
| table_grow.wast             | 7    | 50    | todo:ref                  |
| table_init.wast             | 780  | 780   | pass                      |
| table_set.wast              | 7    | 26    | todo:ref                  |
| table_size.wast             | 2    | 39    | todo:ref                  |
| token.wast                  | 58   | 58    | pass                      |
| traps.wast                  | 14   | 36    | DCE?                      |
| type.wast                   | 3    | 3     | pass                      |
| unreachable.wast            | 64   | 64    | pass                      |
| unreached-invalid.wast      | 118  | 118   | pass                      |
| unreached-valid.wast        | 7    | 7     | pass                      |
| unwind.wast                 | 50   | 50    | pass                      |
| utf8-custom-section-id.wast | 176  | 176   | pass                      |
| utf8-import-field.wast      | 176  | 176   | pass                      |
| utf8-import-module.wast     | 176  | 176   | pass                      |
| utf8-invalid-encoding.wast  | 176  | 176   | pass                      |

## issue found by testsuite

### rewrite init_vmctx

performance regression: 99e2755c1ace1ecd1edf6d2c36a9f8e52e2a1e39

zen4: **-11.37%**

zen4 old:

```
2K performance run parameters for coremark.
CoreMark Size    : 666
Total ticks      : 13593
Total time (secs): 13.593000
Iterations/Sec   : 44140.366365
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
CoreMark 1.0 : 44140.366365 / Clang 15.0.3 (https://github.com/llvm/llvm-project.git 4a2c05b05ed07f1f620e94f6524a8b4b2760a0b1) -Os -g -ftlo / Heap
```

zen4 new:

```
2K performance run parameters for coremark.
CoreMark Size    : 666
Total ticks      : 15336
Total time (secs): 15.336000
Iterations/Sec   : 39123.630673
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
CoreMark 1.0 : 39123.630673 / Clang 15.0.3 (https://github.com/llvm/llvm-project.git 4a2c05b05ed07f1f620e94f6524a8b4b2760a0b1) -Os -g -ftlo / Heap
```

m1 old:

```
Total ticks      : 14500
Total time (secs): 14.500000
Iterations/Sec   : 27586.206897
Iterations       : 400000
```

m1 new:

```
Total ticks      : 14554
Total time (secs): 14.554000
Iterations/Sec   : 27483.853236
Iterations       : 400000
```

### DCE: address.wast traps.wast

traps in dead code removed by optimization

 * https://github.com/bytecodealliance/wasm-micro-runtime/issues/2773

working with --bound-check=branch but --bound-check=hardware do not

### stack limit check

* call.wast, call_indirect.wast

Those functions will stack overflow

```wasm
(module
(func $runaway (export "runaway") (call $runaway))
(func $mutual-runaway1 (export "mutual-runaway") (call $mutual-runaway2))
(func $mutual-runaway2 (call $mutual-runaway1))
(func $runaway (export "runaway") (call_indirect (type $proc) (i32.const 16)))
(func $mutual-runaway1 (export "mutual-runaway") (call_indirect (type $proc) (i32.const 18)))
(func $mutual-runaway2 (call_indirect (type $proc) (i32.const 17)))
)
```

* fac.wast

Recursive function call

```wasm
(module
  ;; Recursive factorial
  (func (export "fac-rec") (param i64) (result i64)
    (if (result i64) (i64.eq (local.get 0) (i64.const 0))
      (then (i64.const 1))
      (else
        (i64.mul (local.get 0) (call 0 (i64.sub (local.get 0) (i64.const 1))))
      )
    )
  )
)
(assert_exhaustion (invoke "fac-rec" (i64.const 1073741824)) "call stack exhausted")
```

* skip-stack-guard-page.wast

### comments.wast

parser error: Newline recognition. need report to wasmparser? 

### obsolete-keywords.wast

```wat
(assert_malformed
  (module quote
    "(global $g anyfunc (ref.null func))"
  )
  "unknown operator anyfunc"
)
```

### f32.wast/f64.wast

nan canonical in {f32, f64}.{min ,max}

### int_exprs.wast

pass with `--check-divided-by-zero` or non x86 cpu

* x/x is not folded to 1. (x = 0)
* x%x is not folded to 0. (x = 0)
* x/0 works

### Ref as value

```
;; Initializing a table with an externref-type element segment

(module $m
  (table $t (export "table") 2 externref)
  (func (export "get") (param $i i32) (result externref)
        (table.get $t (local.get $i)))
  (func (export "set") (param $i i32) (param $x externref)
        (table.set $t (local.get $i) (local.get $x))))

(register "exporter" $m)

(assert_return (invoke $m "get" (i32.const 0)) (ref.null extern))
(assert_return (invoke $m "get" (i32.const 1)) (ref.null extern))

(assert_return (invoke $m "set" (i32.const 0) (ref.extern 42)))
(assert_return (invoke $m "set" (i32.const 1) (ref.extern 137)))

(assert_return (invoke $m "get" (i32.const 0)) (ref.extern 42))
(assert_return (invoke $m "get" (i32.const 1)) (ref.extern 137))

(module
  (import "exporter" "table" (table $t 2 externref))
  (elem (i32.const 0) externref (ref.null extern)))

(assert_return (invoke $m "get" (i32.const 0)) (ref.null extern))
(assert_return (invoke $m "get" (i32.const 1)) (ref.extern 137))

;; Initializing a table with imported funcref global

(module $module4
  (func (result i32)
    i32.const 42
  )
  (global (export "f") funcref (ref.func 0))
)

(register "module4" $module4)

(module
  (import "module4" "f" (global funcref))
  (type $out-i32 (func (result i32)))
  (table 10 funcref)
  (elem (offset (i32.const 0)) funcref (global.get 0))
  (func (export "call_imported_elem") (type $out-i32)
    (call_indirect (type $out-i32) (i32.const 0))
  )
)

(assert_return (invoke "call_imported_elem") (i32.const 42))
```

funcref as value/global
externref as nullable boxed value

* elem.wast
* ref_func.wast
* ref_is_null.wast
* ref_null.wast
* table_fill.wast
* table_get.wast
* table_grow.wast
* table_set.wast
* table_size.wast

### atomic_wait_notify use-after-free

```
     Running `/var/tmp/rust/x86_64-unknown-linux-musl/debug/testsuite tests/wasm-core/atomic_wait_notify.wast`
call init: [I64(281474976710655)]
call init: [I64(281474976710655)] finished: []
call memory.atomic.wait32: [I32(0), I32(0), I64(0)]
call memory.atomic.wait32: [I32(0), I32(0), I64(0)] finished: [I32(1)]
call memory.atomic.wait64: [I32(0), I64(0), I64(0)]
call memory.atomic.wait64: [I32(0), I64(0), I64(0)] finished: [I32(1)]
call memory.atomic.wait32: [I32(0), I32(-1), I64(10)]
call memory.atomic.wait32: [I32(0), I32(-1), I64(10)] finished: [I32(2)]
call memory.atomic.wait64: [I32(0), I64(281474976710655), I64(10)]
call memory.atomic.wait64: [I32(0), I64(281474976710655), I64(10)] finished: [I32(2)]
call memory.atomic.notify: [I32(0), I32(0)]
call memory.atomic.notify: [I32(0), I32(0)] finished: [I32(0)]
call memory.atomic.notify: [I32(0), I32(10)]
call memory.atomic.notify: [I32(0), I32(10)] finished: [I32(0)]
call memory.atomic.wait32: [I32(65536), I32(0), I64(0)]
call memory.atomic.wait64: [I32(65536), I64(0), I64(0)]
=================================================================
==3236045==ERROR: AddressSanitizer: heap-use-after-free on address 0x5060000017d0 at pc 0x55cd42d2a891 bp 0x7ffc804ef470 sp 0x7ffc804ef468
READ of size 4 at 0x5060000017d0 thread T0
/usr/lib/llvm/18/bin/llvm-symbolizer: error: '/home/han/Project/runtime/.tmp1hcxYi/module.so': No such file or directory
    #0 0x55cd42d2a890 in core::sync::atomic::atomic_load::hc1e88c63b280cbe6 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/sync/atomic.rs:3314:24
    #1 0x55cd42bc840c in core::sync::atomic::AtomicU32::load::h2cbf79ca3f57a175 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/sync/atomic.rs:2421:26
    #2 0x55cd42bc20e1 in runtime::instance::inner::VMMemoryInstance::size::h82e1fceba7f97877 /home/han/Project/runtime/runtime/src/instance/inner.rs:1066:47
    #3 0x55cd42c2ff6c in runtime::unwind::init_signal_handler::memory_outofbound_handler::_$u7b$$u7b$closure$u7d$$u7d$::hc7d78480458a8046 /home/han/Project/runtime/runtime/src/unwind.rs:240:48
    #4 0x55cd42bcf887 in runtime::instance::inner::InstanceInner::from_vmctx::h3d12412e17796c9c /home/han/Project/runtime/runtime/src/instance/inner.rs:170:9
    #5 0x55cd42baea93 in runtime::unwind::init_signal_handler::memory_outofbound_handler::h43e1907dad57d35f /home/han/Project/runtime/runtime/src/unwind.rs:238:23
    #6 0x7fca3cdd25ff  /tmp/portage/sys-libs/musl-1.2.5-r1/work/musl-1.2.5/src/signal/x86_64/restore.S:169
    #7 0x7fca3c7ae70f  (/home/han/Project/runtime/.tmp1hcxYi/module.so+0x170f)
    #8 0x7fca3c7ae796  (/home/han/Project/runtime/.tmp1hcxYi/module.so+0x1796)
    #9 0x55cd42bd36de in runtime::instance::inner::VMFuncRef::call_unchecked::_$u7b$$u7b$closure$u7d$$u7d$::h3942c53f3f788d11 /home/han/Project/runtime/runtime/src/instance/inner.rs:1447:48
    #10 0x55cd42bdb938 in core::ops::function::FnOnce::call_once::h9473907542a5ba12 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:250:5
    #11 0x55cd42c4f366 in std::panicking::try::do_call::hfe23890fb76ddc00 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #12 0x55cd42c4f1ca in __rust_try bgozb31wcqu3vu3db46gwk409
    #13 0x55cd42c4ef33 in std::panicking::try::hfd5e26796a0e8990 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #14 0x55cd42c4ef33 in std::panic::catch_unwind::h146ca41b0ebb95af /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #15 0x55cd42c2fc21 in runtime::unwind::catch_unwind::hf90e4bcf1e19ee77 /home/han/Project/runtime/runtime/src/unwind.rs:85:5
    #16 0x55cd42bc40b4 in runtime::instance::inner::VMFuncRef::call_unchecked::hb38669443a41747e /home/han/Project/runtime/runtime/src/instance/inner.rs:1447:9
    #17 0x55cd427723ff in runtime::instance::store::func::Func::call::h2c0a748a5167d6ff /home/han/Project/runtime/runtime/src/instance/store/func.rs:205:48
    #18 0x55cd4274fd83 in testsuite::interpreter::WastInterpreter::invoke_handler::hbb71e2fa11246769 /home/han/Project/runtime/testsuite/src/interpreter.rs:161:9
    #19 0x55cd4274e3e4 in testsuite::interpreter::WastInterpreter::assert_trap::h2c55d95e8e1da169 /home/han/Project/runtime/testsuite/src/interpreter.rs:85:44
    #20 0x55cd4279ab8b in testsuite::interpreter::WastInterpreter::run::h8a5ce4cfe876b281 /home/han/Project/runtime/testsuite/src/interpreter.rs:339:21
    #21 0x55cd4273df30 in testsuite::run_test::h3db1a06805796486 /home/han/Project/runtime/testsuite/src/main.rs:10:45
    #22 0x55cd4273f756 in testsuite::main::hb560914b653c877e /home/han/Project/runtime/testsuite/src/main.rs:25:9
    #23 0x55cd4278b3ea in core::ops::function::FnOnce::call_once::hb8f59705c3e4236d /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:250:5
    #24 0x55cd42793f3d in std::sys::backtrace::__rust_begin_short_backtrace::h09124b72b5d9687c /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/sys/backtrace.rs:152:18
    #25 0x55cd42783ab4 in std::rt::lang_start::_$u7b$$u7b$closure$u7d$$u7d$::hfdb8f78506049bb1 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:162:18
    #26 0x55cd42d88f36 in core::ops::function::impls::_$LT$impl$u20$core..ops..function..FnOnce$LT$A$GT$$u20$for$u20$$RF$F$GT$::call_once::h0c633869f535598f /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:284:13
    #27 0x55cd42d88f36 in std::panicking::try::do_call::h9b1eb85772834adc /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #28 0x55cd42d88f36 in std::panicking::try::he9aae974e8bbf2fa /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #29 0x55cd42d88f36 in std::panic::catch_unwind::h718ce26a1b296680 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #30 0x55cd42d88f36 in std::rt::lang_start_internal::_$u7b$$u7b$closure$u7d$$u7d$::h8749a3b3440528ab /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:141:48
    #31 0x55cd42d88f36 in std::panicking::try::do_call::h0ed8002c38a5a9f0 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #32 0x55cd42d88f36 in std::panicking::try::h25a0ea1f78153742 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #33 0x55cd42d88f36 in std::panic::catch_unwind::h30c14427b055df76 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #34 0x55cd42d88f36 in std::rt::lang_start_internal::h0520a7d82352a371 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:141:20
    #35 0x55cd42783958 in std::rt::lang_start::h7659ab62126dfe40 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:161:17
    #36 0x55cd4273fa2d in main (/var/tmp/rust/x86_64-unknown-linux-musl/debug/testsuite+0x3a2a2d)

0x5060000017d0 is located 16 bytes inside of 56-byte region [0x5060000017c0,0x5060000017f8)
freed by thread T0 here:
    #0 0x55cd42708077 in free.part.0 /checkout/src/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:52:3
    #1 0x55cd42c754f6 in alloc::alloc::dealloc::h563562066bc32269 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/alloc.rs:119:14
    #2 0x55cd42c754f6 in _$LT$alloc..alloc..Global$u20$as$u20$core..alloc..Allocator$GT$::deallocate::h5c6e0be17bf79bb9 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/alloc.rs:256:22
    #3 0x55cd42c73780 in _$LT$$RF$A$u20$as$u20$core..alloc..Allocator$GT$::deallocate::h22e8db52eb58f399 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/alloc/mod.rs:392:18
    #4 0x55cd42bdf928 in _$LT$alloc..sync..Arc$LT$T$C$A$GT$$u20$as$u20$core..ops..drop..Drop$GT$::drop::h633dfc6bf03a6272 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/sync.rs:2531:13
    #5 0x55cd42bcf887 in runtime::instance::inner::InstanceInner::from_vmctx::h3d12412e17796c9c /home/han/Project/runtime/runtime/src/instance/inner.rs:170:9
    #6 0x7fca3cdd25ff  /tmp/portage/sys-libs/musl-1.2.5-r1/work/musl-1.2.5/src/signal/x86_64/restore.S:169
    #7 0x55cd42c4f1ca in __rust_try bgozb31wcqu3vu3db46gwk409
    #8 0x55cd42c2fc21 in runtime::unwind::catch_unwind::hf90e4bcf1e19ee77 /home/han/Project/runtime/runtime/src/unwind.rs:85:5
    #9 0x55cd42bc40b4 in runtime::instance::inner::VMFuncRef::call_unchecked::hb38669443a41747e /home/han/Project/runtime/runtime/src/instance/inner.rs:1447:9
    #10 0x55cd427723ff in runtime::instance::store::func::Func::call::h2c0a748a5167d6ff /home/han/Project/runtime/runtime/src/instance/store/func.rs:205:48
    #11 0x55cd4274fd83 in testsuite::interpreter::WastInterpreter::invoke_handler::hbb71e2fa11246769 /home/han/Project/runtime/testsuite/src/interpreter.rs:161:9
    #12 0x55cd4274e3e4 in testsuite::interpreter::WastInterpreter::assert_trap::h2c55d95e8e1da169 /home/han/Project/runtime/testsuite/src/interpreter.rs:85:44
    #13 0x55cd4279ab8b in testsuite::interpreter::WastInterpreter::run::h8a5ce4cfe876b281 /home/han/Project/runtime/testsuite/src/interpreter.rs:339:21
    #14 0x55cd4273df30 in testsuite::run_test::h3db1a06805796486 /home/han/Project/runtime/testsuite/src/main.rs:10:45
    #15 0x55cd4273f756 in testsuite::main::hb560914b653c877e /home/han/Project/runtime/testsuite/src/main.rs:25:9
    #16 0x55cd4278b3ea in core::ops::function::FnOnce::call_once::hb8f59705c3e4236d /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:250:5
    #17 0x55cd42d88f36 in core::ops::function::impls::_$LT$impl$u20$core..ops..function..FnOnce$LT$A$GT$$u20$for$u20$$RF$F$GT$::call_once::h0c633869f535598f /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:284:13
    #18 0x55cd42d88f36 in std::panicking::try::do_call::h9b1eb85772834adc /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #19 0x55cd42d88f36 in std::panicking::try::he9aae974e8bbf2fa /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #20 0x55cd42d88f36 in std::panic::catch_unwind::h718ce26a1b296680 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #21 0x55cd42d88f36 in std::rt::lang_start_internal::_$u7b$$u7b$closure$u7d$$u7d$::h8749a3b3440528ab /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:141:48
    #22 0x55cd42d88f36 in std::panicking::try::do_call::h0ed8002c38a5a9f0 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #23 0x55cd42d88f36 in std::panicking::try::h25a0ea1f78153742 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #24 0x55cd42d88f36 in std::panic::catch_unwind::h30c14427b055df76 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #25 0x55cd42d88f36 in std::rt::lang_start_internal::h0520a7d82352a371 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:141:20
    #26 0x55cd42783958 in std::rt::lang_start::h7659ab62126dfe40 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:161:17
    #27 0x55cd4273fa2d in main (/var/tmp/rust/x86_64-unknown-linux-musl/debug/testsuite+0x3a2a2d)

previously allocated by thread T0 here:
    #0 0x55cd42708caf in malloc /checkout/src/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:68:3
    #1 0x55cd42c6715f in alloc::alloc::alloc::h388e4d09938039b6 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/alloc.rs:100:9
    #2 0x55cd42c6743e in alloc::alloc::Global::alloc_impl::ha3bd803313cabe4e /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/alloc.rs:183:73
    #3 0x55cd42c66f9a in _$LT$alloc..alloc..Global$u20$as$u20$core..alloc..Allocator$GT$::allocate::hd460ec57c6864362 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/alloc.rs:243:9
    #4 0x55cd42c66f9a in alloc::alloc::exchange_malloc::hc56a3120ae845657 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/alloc.rs:332:18
    #5 0x55cd42bbb5f1 in runtime::instance::inner::InstanceInner::init_vmctx::h24f1272b680c6f1e /home/han/Project/runtime/runtime/src/instance/inner.rs:499:33
    #6 0x55cd42c23b86 in runtime::instance::store::types::Instance::init::hdfcab987720a5732 /home/han/Project/runtime/runtime/src/instance/store/types.rs:785:9
    #7 0x55cd42c22feb in runtime::instance::store::types::Instance::new_inner::ha3f38fbc8d6f6d1c /home/han/Project/runtime/runtime/src/instance/store/types.rs:642:24
    #8 0x55cd427936f6 in runtime::instance::store::types::Instance::new::hb2b214bdcc77d4ff /home/han/Project/runtime/runtime/src/instance/store/types.rs:630:24
    #9 0x55cd427b4187 in runtime::instance::store::linker::Linker$LT$T$GT$::instantiate::hb45e9f07d20dc35c /home/han/Project/runtime/runtime/src/instance/store/linker.rs:228:9
    #10 0x55cd4274cf1c in testsuite::interpreter::WastInterpreter::module_handler::h0e180bcac18024a4 /home/han/Project/runtime/testsuite/src/interpreter.rs:47:24
    #11 0x55cd4279afbd in testsuite::interpreter::WastInterpreter::run::h8a5ce4cfe876b281 /home/han/Project/runtime/testsuite/src/interpreter.rs:288:25
    #12 0x55cd4273df30 in testsuite::run_test::h3db1a06805796486 /home/han/Project/runtime/testsuite/src/main.rs:10:45
    #13 0x55cd4273f756 in testsuite::main::hb560914b653c877e /home/han/Project/runtime/testsuite/src/main.rs:25:9
    #14 0x55cd4278b3ea in core::ops::function::FnOnce::call_once::hb8f59705c3e4236d /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:250:5
    #15 0x55cd42d88f36 in core::ops::function::impls::_$LT$impl$u20$core..ops..function..FnOnce$LT$A$GT$$u20$for$u20$$RF$F$GT$::call_once::h0c633869f535598f /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:284:13
    #16 0x55cd42d88f36 in std::panicking::try::do_call::h9b1eb85772834adc /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #17 0x55cd42d88f36 in std::panicking::try::he9aae974e8bbf2fa /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #18 0x55cd42d88f36 in std::panic::catch_unwind::h718ce26a1b296680 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #19 0x55cd42d88f36 in std::rt::lang_start_internal::_$u7b$$u7b$closure$u7d$$u7d$::h8749a3b3440528ab /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:141:48
    #20 0x55cd42d88f36 in std::panicking::try::do_call::h0ed8002c38a5a9f0 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #21 0x55cd42d88f36 in std::panicking::try::h25a0ea1f78153742 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #22 0x55cd42d88f36 in std::panic::catch_unwind::h30c14427b055df76 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #23 0x55cd42d88f36 in std::rt::lang_start_internal::h0520a7d82352a371 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:141:20
    #24 0x55cd42783958 in std::rt::lang_start::h7659ab62126dfe40 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:161:17
    #25 0x55cd4273fa2d in main (/var/tmp/rust/x86_64-unknown-linux-musl/debug/testsuite+0x3a2a2d)

SUMMARY: AddressSanitizer: heap-use-after-free /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/sync/atomic.rs:3314:24 in core::sync::atomic::atomic_load::hc1e88c63b280cbe6
Shadow bytes around the buggy address:
  0x506000001500: fa fa fa fa fd fd fd fd fd fd fd fd fa fa fa fa
  0x506000001580: fd fd fd fd fd fd fd fa fa fa fa fa fd fd fd fd
  0x506000001600: fd fd fd fa fa fa fa fa fd fd fd fd fd fd fd fa
  0x506000001680: fa fa fa fa fd fd fd fd fd fd fd fd fa fa fa fa
  0x506000001700: fd fd fd fd fd fd fd fd fa fa fa fa 00 00 00 00
=>0x506000001780: 00 00 00 00 fa fa fa fa fd fd[fd]fd fd fd fd fa
  0x506000001800: fa fa fa fa 00 00 00 00 00 00 00 00 fa fa fa fa
  0x506000001880: fd fd fd fd fd fd fd fd fa fa fa fa fd fd fd fd
  0x506000001900: fd fd fd fd fa fa fa fa fd fd fd fd fd fd fd fa
  0x506000001980: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
  0x506000001a00: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
Shadow byte legend (one shadow byte represents 8 application bytes):
  Addressable:           00
  Partially addressable: 01 02 03 04 05 06 07 
  Heap left redzone:       fa
  Freed heap region:       fd
  Stack left redzone:      f1
  Stack mid redzone:       f2
  Stack right redzone:     f3
  Stack after return:      f5
  Stack use after scope:   f8
  Global redzone:          f9
  Global init order:       f6
  Poisoned by user:        f7
  Container overflow:      fc
  Array cookie:            ac
  Intra object redzone:    bb
  ASan internal:           fe
  Left alloca redzone:     ca
  Right alloca redzone:    cb
==3236045==ABORTING
```

### imports.wast leak memory and memory maximum limit error

```
(module
  (import "spectest" "memory" (memory 0 3))  ;; actual has max size 2
  (func (export "grow") (param i32) (result i32) (memory.grow (local.get 0)))
)
(assert_return (invoke "grow" (i32.const 0)) (i32.const 1))
(assert_return (invoke "grow" (i32.const 1)) (i32.const 1))
(assert_return (invoke "grow" (i32.const 0)) (i32.const 2))
(assert_return (invoke "grow" (i32.const 1)) (i32.const -1))
(assert_return (invoke "grow" (i32.const 0)) (i32.const 2))

(module $Mgm
  (memory (export "memory") 1) ;; initial size is 1
  (func (export "grow") (result i32) (memory.grow (i32.const 1)))
)
(register "grown-memory" $Mgm)
(assert_return (invoke $Mgm "grow") (i32.const 1)) ;; now size is 2
(module $Mgim1
  ;; imported memory limits should match, because external memory size is 2 now
  (memory (export "memory") (import "grown-memory" "memory") 2) 
  (func (export "grow") (result i32) (memory.grow (i32.const 1)))
)
(register "grown-imported-memory" $Mgim1)
(assert_return (invoke $Mgim1 "grow") (i32.const 2)) ;; now size is 3
(module $Mgim2
  ;; imported memory limits should match, because external memory size is 3 now
  (import "grown-imported-memory" "memory" (memory 3))
  (func (export "size") (result i32) (memory.size))
)
(assert_return (invoke $Mgim2 "size") (i32.const 3))
```

     Running `/var/tmp/rust/x86_64-unknown-linux-musl/debug/testsuite tests/wasm-core/imports.wast`
imports.wast: 177/183 
```
assert_return failed in imports.wast 578:2

Caused by:
    expected value -1, found 2 (0xffffffff != 0x2)

Location:
    testsuite/src/interpreter.rs:476:17
```

```
assert_return failed in imports.wast 579:2

Caused by:
    expected value 2, found 3 (0x2 != 0x3)

Location:
    testsuite/src/interpreter.rs:476:17
```

```
instantiate module failed in imports.wast 587:2

Caused by:
    incompatible import type

Location:
    testsuite/src/interpreter.rs:47:24
```

```
assert_return failed in imports.wast 593:2

Caused by:
    no exported function Mgim1.grow

Location:
    testsuite/src/interpreter.rs:116:32
```

```
instantiate module failed in imports.wast 594:2

Caused by:
    unknown import

Location:
    testsuite/src/interpreter.rs:47:24
```

```
assert_return failed in imports.wast 599:2

Caused by:
    no exported function Mgim2.size

Location:
    testsuite/src/interpreter.rs:116:32
```

```
=================================================================
==3490501==ERROR: LeakSanitizer: detected memory leaks

Direct leak of 8 byte(s) in 2 object(s) allocated from:
    #0 0x55ef456c8f0f in malloc /checkout/src/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:68:3
    #1 0x55ef45c2370f in alloc::alloc::alloc::h388e4d09938039b6 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/alloc.rs:100:9
    #2 0x55ef45c239ee in alloc::alloc::Global::alloc_impl::ha3bd803313cabe4e /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/alloc.rs:183:73
    #3 0x55ef45c2354a in _$LT$alloc..alloc..Global$u20$as$u20$core..alloc..Allocator$GT$::allocate::hd460ec57c6864362 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/alloc.rs:243:9
    #4 0x55ef45c2354a in alloc::alloc::exchange_malloc::hc56a3120ae845657 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/alloc.rs:332:18
    #5 0x55ef45b7cdd3 in runtime::instance::inner::VMGlobalInstance::new::h9942fd7b72e2de92 /home/han/Project/runtime/runtime/src/instance/inner.rs:848:19
    #6 0x55ef45be3ef4 in runtime::instance::store::types::Instance::_get_export::hed66a75eeb91189e /home/han/Project/runtime/runtime/src/instance/store/types.rs:860:29
    #7 0x55ef45be2714 in runtime::instance::store::types::Instance::_exports::hfe9c2368b5147dc6 /home/han/Project/runtime/runtime/src/instance/store/types.rs:810:29
    #8 0x55ef45752d3d in runtime::instance::store::types::Instance::exports::hdc6f011cc715bdef /home/han/Project/runtime/runtime/src/instance/store/types.rs:798:9
    #9 0x55ef4570d1ca in testsuite::interpreter::WastInterpreter::register_handler::h04a99edb06ef94a1 /home/han/Project/runtime/testsuite/src/interpreter.rs:63:17
    #10 0x55ef4575a7cc in testsuite::interpreter::WastInterpreter::run::h8a5ce4cfe876b281 /home/han/Project/runtime/testsuite/src/interpreter.rs:298:31
    #11 0x55ef456fd8de in testsuite::run_test::h3db1a06805796486 /home/han/Project/runtime/testsuite/src/main.rs:10:45
    #12 0x55ef456ff1e6 in testsuite::main::hb560914b653c877e /home/han/Project/runtime/testsuite/src/main.rs:27:9
    #13 0x55ef4574a5ca in core::ops::function::FnOnce::call_once::hb8f59705c3e4236d /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:250:5
    #14 0x55ef45d450c6 in core::ops::function::impls::_$LT$impl$u20$core..ops..function..FnOnce$LT$A$GT$$u20$for$u20$$RF$F$GT$::call_once::h0c633869f535598f /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:284:13
    #15 0x55ef45d450c6 in std::panicking::try::do_call::h9b1eb85772834adc /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #16 0x55ef45d450c6 in std::panicking::try::he9aae974e8bbf2fa /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #17 0x55ef45d450c6 in std::panic::catch_unwind::h718ce26a1b296680 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #18 0x55ef45d450c6 in std::rt::lang_start_internal::_$u7b$$u7b$closure$u7d$$u7d$::h8749a3b3440528ab /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:141:48
    #19 0x55ef45d450c6 in std::panicking::try::do_call::h0ed8002c38a5a9f0 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #20 0x55ef45d450c6 in std::panicking::try::h25a0ea1f78153742 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #21 0x55ef45d450c6 in std::panic::catch_unwind::h30c14427b055df76 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #22 0x55ef45d450c6 in std::rt::lang_start_internal::h0520a7d82352a371 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:141:20
    #23 0x55ef45742b38 in std::rt::lang_start::h7659ab62126dfe40 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:161:17
    #24 0x55ef456ff4bd in main (/var/tmp/rust/x86_64-unknown-linux-musl/debug/testsuite+0x39f4bd)

SUMMARY: AddressSanitizer: 8 byte(s) leaked in 2 allocation(s).
```

### linking.wast use-after-free

     Running `/var/tmp/rust/x86_64-unknown-linux-musl/debug/testsuite tests/wasm-core/linking.wast`
```
> call call: []
call call: [] finished: [I32(2)]
> call Mf.call: []
call Mf.call: [] finished: [I32(2)]
> call call: []
call call: [] finished: [I32(3)]
> call call Mf.call: []
call call Mf.call: [] finished: [I32(2)]
> call get: []
call get: [] finished: [I32(42)]
> call Mg.get: []
call Mg.get: [] finished: [I32(42)]
> call get: []
call get: [] finished: [I32(43)]
> call get_mut: []
call get_mut: [] finished: [I32(142)]
> call Mg.get_mut: []
call Mg.get_mut: [] finished: [I32(142)]
> call set_mut: [I32(241)]
call set_mut: [I32(241)] finished: []
> call get_mut: []
call get_mut: [] finished: [I32(241)]
> call Mg.get_mut: []
call Mg.get_mut: [] finished: [I32(241)]
> call call: [I32(2)]
call call: [I32(2)] finished: [I32(4)]
> call Mt.call: [I32(2)]
call Mt.call: [I32(2)] finished: [I32(4)]
> call call: [I32(2)]
call call: [I32(2)] finished: [I32(5)]
> call call Mt.call: [I32(2)]
call call Mt.call: [I32(2)] finished: [I32(4)]
> call call: [I32(1)]
> call Mt.call: [I32(1)]
> call call: [I32(1)]
call call: [I32(1)] finished: [I32(5)]
> call call Mt.call: [I32(1)]
> call call: [I32(0)]
> call Mt.call: [I32(0)]
> call call: [I32(0)]
call call: [I32(0)] finished: [I32(5)]
> call call Mt.call: [I32(0)]
> call call: [I32(20)]
> call Mt.call: [I32(20)]
> call call: [I32(7)]
> call call Mt.call: [I32(20)]
> call call: [I32(3)]
call call: [I32(3)] finished: [I32(-4)]
> call call: [I32(4)]
> call call: [I32(3)]
call call: [I32(3)] finished: [I32(4)]
> call Mt.call: [I32(3)]
call Mt.call: [I32(3)] finished: [I32(4)]
> call call Mt.call: [I32(3)]
call call Mt.call: [I32(3)] finished: [I32(4)]
> call call: [I32(3)]
call call: [I32(3)] finished: [I32(4)]
> call call: [I32(2)]
call call: [I32(2)] finished: [I32(-4)]
> call Mt.call: [I32(2)]
call Mt.call: [I32(2)] finished: [I32(-4)]
> call call: [I32(2)]
call call: [I32(2)] finished: [I32(5)]
> call call Mt.call: [I32(2)]
call call Mt.call: [I32(2)] finished: [I32(-4)]
> call call: [I32(2)]
call call: [I32(2)] finished: [I32(-4)]
> call call: [I32(1)]
call call: [I32(1)] finished: [I32(6)]
> call Mt.call: [I32(1)]
call Mt.call: [I32(1)] finished: [I32(6)]
> call call: [I32(1)]
call call: [I32(1)] finished: [I32(5)]
> call call Mt.call: [I32(1)]
call call Mt.call: [I32(1)] finished: [I32(6)]
> call call: [I32(1)]
call call: [I32(1)] finished: [I32(6)]
> call call: [I32(0)]
> call Mt.call: [I32(0)]
> call call: [I32(0)]
call call: [I32(0)] finished: [I32(5)]
> call call Mt.call: [I32(0)]
> call call: [I32(0)]
> call call: [I32(20)]
> call call: [I32(7)]
> call call: [I32(7)]
=================================================================
==3579998==ERROR: AddressSanitizer: heap-use-after-free on address 0x50600000a2e0 at pc 0x55e466dca128 bp 0x7ffd5fd1ec60 sp 0x7ffd5fd1ec58
READ of size 8 at 0x50600000a2e0 thread T0
/usr/lib/llvm/18/bin/llvm-symbolizer: error: '/home/han/Project/runtime/.tmpoyyIBv/module.so': No such file or directory
    #0 0x55e466dca127 in core::ptr::non_null::NonNull$LT$T$GT$::as_ref::h599014e8295766e4 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ptr/non_null.rs:402:20
    #1 0x55e466dca127 in alloc::sync::Arc$LT$T$C$A$GT$::inner::hc00726a12989b6ac /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/sync.rs:1836:27
    #2 0x55e466dca127 in _$LT$alloc..sync..Arc$LT$T$C$A$GT$$u20$as$u20$core..ops..deref..Deref$GT$::deref::h03e4fc7fc1c91696 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/sync.rs:2146:15
    #3 0x55e466ddd84a in runtime::module::Module::metadata::ha988c4c5c131ef93 /home/han/Project/runtime/runtime/src/module/mod.rs:110:10
    #4 0x55e466d4f4ff in runtime::instance::inner::VMFuncRef::ty::_$u7b$$u7b$closure$u7d$$u7d$::h766d1b217b6501f7 /home/han/Project/runtime/runtime/src/instance/inner.rs:1365:18
    #5 0x55e466d4c02a in runtime::instance::inner::InstanceInner::from_vmctx::h666d5d45e876de8b /home/han/Project/runtime/runtime/src/instance/inner.rs:170:9
    #6 0x55e466d3f8ef in runtime::instance::inner::VMFuncRef::ty::h6cea1a45ff219af3 /home/han/Project/runtime/runtime/src/instance/inner.rs:1364:13
    #7 0x55e466dacc80 in runtime::builtin::wa2x_type_check::_$u7b$$u7b$closure$u7d$$u7d$::hdfce659cd4531222 /home/han/Project/runtime/runtime/src/builtin.rs:107:13
    #8 0x55e466d4b4ff in runtime::instance::inner::InstanceInner::from_vmctx::h0f20c96e48cc6b50 /home/han/Project/runtime/runtime/src/instance/inner.rs:170:9
    #9 0x55e466daa0a0 in wa2x_type_check /home/han/Project/runtime/runtime/src/builtin.rs:105:20
    #10 0x7fd4dec37553  (/home/han/Project/runtime/.tmpoyyIBv/module.so+0x1553)
    #11 0x7fd4dec375be  (/home/han/Project/runtime/.tmpoyyIBv/module.so+0x15be)
    #12 0x55e466d4f79e in runtime::instance::inner::VMFuncRef::call_unchecked::_$u7b$$u7b$closure$u7d$$u7d$::h14c2a2f4cf76173c /home/han/Project/runtime/runtime/src/instance/inner.rs:1458:48
    #13 0x55e466d57838 in core::ops::function::FnOnce::call_once::h8d2968578202a346 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:250:5
    #14 0x55e466dcafc6 in std::panicking::try::do_call::h64cb1e4a31aa83ac /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #15 0x55e466dcaeba in __rust_try bgozb31wcqu3vu3db46gwk409
    #16 0x55e466dcac23 in std::panicking::try::he7ad63b4019342f5 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #17 0x55e466dcac23 in std::panic::catch_unwind::h94011634e95c4d46 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #18 0x55e466dabac1 in runtime::unwind::catch_unwind::hb58b76a65b7b707c /home/han/Project/runtime/runtime/src/unwind.rs:85:5
    #19 0x55e466d40244 in runtime::instance::inner::VMFuncRef::call_unchecked::h69e14ca4c0706173 /home/han/Project/runtime/runtime/src/instance/inner.rs:1458:9
    #20 0x55e4668ef5ff in runtime::instance::store::func::Func::call::hcf8755f9e0812648 /home/han/Project/runtime/runtime/src/instance/store/func.rs:205:48
    #21 0x55e4668ccae5 in testsuite::interpreter::WastInterpreter::invoke_handler::hf25dcf6d1643a833 /home/han/Project/runtime/testsuite/src/interpreter.rs:159:9
    #22 0x55e4668ce8f4 in testsuite::interpreter::WastInterpreter::assert_return::h052a1195ce68869a /home/han/Project/runtime/testsuite/src/interpreter.rs:186:28
    #23 0x55e466917f14 in testsuite::interpreter::WastInterpreter::run::h8a5ce4cfe876b281 /home/han/Project/runtime/testsuite/src/interpreter.rs:350:21
    #24 0x55e4668babae in testsuite::run_test::h3db1a06805796486 /home/han/Project/runtime/testsuite/src/main.rs:10:45
    #25 0x55e4668bc4b6 in testsuite::main::hb560914b653c877e /home/han/Project/runtime/testsuite/src/main.rs:27:9
    #26 0x55e4669086fa in core::ops::function::FnOnce::call_once::hb8f59705c3e4236d /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:250:5
    #27 0x55e46691124d in std::sys::backtrace::__rust_begin_short_backtrace::h09124b72b5d9687c /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/sys/backtrace.rs:152:18
    #28 0x55e466900dc4 in std::rt::lang_start::_$u7b$$u7b$closure$u7d$$u7d$::hfdb8f78506049bb1 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:162:18
    #29 0x55e466f04ff6 in core::ops::function::impls::_$LT$impl$u20$core..ops..function..FnOnce$LT$A$GT$$u20$for$u20$$RF$F$GT$::call_once::h0c633869f535598f /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:284:13
    #30 0x55e466f04ff6 in std::panicking::try::do_call::h9b1eb85772834adc /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #31 0x55e466f04ff6 in std::panicking::try::he9aae974e8bbf2fa /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #32 0x55e466f04ff6 in std::panic::catch_unwind::h718ce26a1b296680 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #33 0x55e466f04ff6 in std::rt::lang_start_internal::_$u7b$$u7b$closure$u7d$$u7d$::h8749a3b3440528ab /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:141:48
    #34 0x55e466f04ff6 in std::panicking::try::do_call::h0ed8002c38a5a9f0 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #35 0x55e466f04ff6 in std::panicking::try::h25a0ea1f78153742 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #36 0x55e466f04ff6 in std::panic::catch_unwind::h30c14427b055df76 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #37 0x55e466f04ff6 in std::rt::lang_start_internal::h0520a7d82352a371 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:141:20
    #38 0x55e466900c68 in std::rt::lang_start::h7659ab62126dfe40 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:161:17
    #39 0x55e4668bc78d in main (/var/tmp/rust/x86_64-unknown-linux-musl/debug/testsuite+0x3a178d)

0x50600000a2e0 is located 0 bytes inside of 49-byte region [0x50600000a2e0,0x50600000a311)
freed by thread T0 here:
    #0 0x55e466885397 in free.part.0 /checkout/src/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:52:3
    #1 0x55e466de3594 in alloc::alloc::dealloc::hdbe9acbaa228ecde /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/alloc.rs:119:14
    #2 0x55e466d342d0 in runtime::instance::inner::InstanceInner::dealloc::h4c795df37d5af027 /home/han/Project/runtime/runtime/src/instance/inner.rs:124:9
    #3 0x55e466910a06 in runtime::instance::store::types::Instance::new::hb2b214bdcc77d4ff /home/han/Project/runtime/runtime/src/instance/store/types.rs:630:24
    #4 0x55e466930447 in runtime::instance::store::linker::Linker$LT$T$GT$::instantiate::hb45e9f07d20dc35c /home/han/Project/runtime/runtime/src/instance/store/linker.rs:228:9
    #5 0x55e4668c9c7c in testsuite::interpreter::WastInterpreter::module_handler::h0e180bcac18024a4 /home/han/Project/runtime/testsuite/src/interpreter.rs:47:24
    #6 0x55e4668cb1db in testsuite::interpreter::WastInterpreter::assert_trap::h2c55d95e8e1da169 /home/han/Project/runtime/testsuite/src/interpreter.rs:89:38
    #7 0x55e466917e9b in testsuite::interpreter::WastInterpreter::run::h8a5ce4cfe876b281 /home/han/Project/runtime/testsuite/src/interpreter.rs:337:21
    #8 0x55e4668babae in testsuite::run_test::h3db1a06805796486 /home/han/Project/runtime/testsuite/src/main.rs:10:45
    #9 0x55e4668bc4b6 in testsuite::main::hb560914b653c877e /home/han/Project/runtime/testsuite/src/main.rs:27:9
    #10 0x55e4669086fa in core::ops::function::FnOnce::call_once::hb8f59705c3e4236d /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:250:5
    #11 0x55e466f04ff6 in core::ops::function::impls::_$LT$impl$u20$core..ops..function..FnOnce$LT$A$GT$$u20$for$u20$$RF$F$GT$::call_once::h0c633869f535598f /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:284:13
    #12 0x55e466f04ff6 in std::panicking::try::do_call::h9b1eb85772834adc /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #13 0x55e466f04ff6 in std::panicking::try::he9aae974e8bbf2fa /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #14 0x55e466f04ff6 in std::panic::catch_unwind::h718ce26a1b296680 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #15 0x55e466f04ff6 in std::rt::lang_start_internal::_$u7b$$u7b$closure$u7d$$u7d$::h8749a3b3440528ab /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:141:48
    #16 0x55e466f04ff6 in std::panicking::try::do_call::h0ed8002c38a5a9f0 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #17 0x55e466f04ff6 in std::panicking::try::h25a0ea1f78153742 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #18 0x55e466f04ff6 in std::panic::catch_unwind::h30c14427b055df76 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #19 0x55e466f04ff6 in std::rt::lang_start_internal::h0520a7d82352a371 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:141:20
    #20 0x55e466900c68 in std::rt::lang_start::h7659ab62126dfe40 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:161:17
    #21 0x55e4668bc78d in main (/var/tmp/rust/x86_64-unknown-linux-musl/debug/testsuite+0x3a178d)

previously allocated by thread T0 here:
    #0 0x55e466886327 in calloc /checkout/src/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:75:3
    #1 0x55e466de2e15 in alloc::alloc::alloc_zeroed::he50fc2914f56d786 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/alloc/src/alloc.rs:172:14
    #2 0x55e466d3412c in runtime::instance::inner::InstanceInner::new::h343d92d79f6fa612 /home/han/Project/runtime/runtime/src/instance/inner.rs:108:23
    #3 0x55e466d9ed9b in runtime::instance::store::types::Instance::new_inner::ha3f38fbc8d6f6d1c /home/han/Project/runtime/runtime/src/instance/store/types.rs:641:32
    #4 0x55e466910a06 in runtime::instance::store::types::Instance::new::hb2b214bdcc77d4ff /home/han/Project/runtime/runtime/src/instance/store/types.rs:630:24
    #5 0x55e466930447 in runtime::instance::store::linker::Linker$LT$T$GT$::instantiate::hb45e9f07d20dc35c /home/han/Project/runtime/runtime/src/instance/store/linker.rs:228:9
    #6 0x55e4668c9c7c in testsuite::interpreter::WastInterpreter::module_handler::h0e180bcac18024a4 /home/han/Project/runtime/testsuite/src/interpreter.rs:47:24
    #7 0x55e4668cb1db in testsuite::interpreter::WastInterpreter::assert_trap::h2c55d95e8e1da169 /home/han/Project/runtime/testsuite/src/interpreter.rs:89:38
    #8 0x55e466917e9b in testsuite::interpreter::WastInterpreter::run::h8a5ce4cfe876b281 /home/han/Project/runtime/testsuite/src/interpreter.rs:337:21
    #9 0x55e4668babae in testsuite::run_test::h3db1a06805796486 /home/han/Project/runtime/testsuite/src/main.rs:10:45
    #10 0x55e4668bc4b6 in testsuite::main::hb560914b653c877e /home/han/Project/runtime/testsuite/src/main.rs:27:9
    #11 0x55e4669086fa in core::ops::function::FnOnce::call_once::hb8f59705c3e4236d /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:250:5
    #12 0x55e466f04ff6 in core::ops::function::impls::_$LT$impl$u20$core..ops..function..FnOnce$LT$A$GT$$u20$for$u20$$RF$F$GT$::call_once::h0c633869f535598f /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ops/function.rs:284:13
    #13 0x55e466f04ff6 in std::panicking::try::do_call::h9b1eb85772834adc /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #14 0x55e466f04ff6 in std::panicking::try::he9aae974e8bbf2fa /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #15 0x55e466f04ff6 in std::panic::catch_unwind::h718ce26a1b296680 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #16 0x55e466f04ff6 in std::rt::lang_start_internal::_$u7b$$u7b$closure$u7d$$u7d$::h8749a3b3440528ab /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:141:48
    #17 0x55e466f04ff6 in std::panicking::try::do_call::h0ed8002c38a5a9f0 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:557:40
    #18 0x55e466f04ff6 in std::panicking::try::h25a0ea1f78153742 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panicking.rs:521:19
    #19 0x55e466f04ff6 in std::panic::catch_unwind::h30c14427b055df76 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/panic.rs:350:14
    #20 0x55e466f04ff6 in std::rt::lang_start_internal::h0520a7d82352a371 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:141:20
    #21 0x55e466900c68 in std::rt::lang_start::h7659ab62126dfe40 /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/std/src/rt.rs:161:17
    #22 0x55e4668bc78d in main (/var/tmp/rust/x86_64-unknown-linux-musl/debug/testsuite+0x3a178d)

SUMMARY: AddressSanitizer: heap-use-after-free /rustc/cefe1dcef0e21f4d0c8ea856ad61c1936dfb7913/library/core/src/ptr/non_null.rs:402:20 in core::ptr::non_null::NonNull$LT$T$GT$::as_ref::h599014e8295766e4
Shadow bytes around the buggy address:
  0x50600000a000: fd fd fd fd fa fa fa fa fd fd fd fd fd fd fd fd
  0x50600000a080: fa fa fa fa fd fd fd fd fd fd fd fa fa fa fa fa
  0x50600000a100: fd fd fd fd fd fd fd fa fa fa fa fa fd fd fd fd
  0x50600000a180: fd fd fd fa fa fa fa fa fd fd fd fd fd fd fd fd
  0x50600000a200: fa fa fa fa fd fd fd fd fd fd fd fd fa fa fa fa
=>0x50600000a280: fd fd fd fd fd fd fd fd fa fa fa fa[fd]fd fd fd
  0x50600000a300: fd fd fd fa fa fa fa fa fd fd fd fd fd fd fd fd
  0x50600000a380: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
  0x50600000a400: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
  0x50600000a480: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
  0x50600000a500: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
Shadow byte legend (one shadow byte represents 8 application bytes):
  Addressable:           00
  Partially addressable: 01 02 03 04 05 06 07 
  Heap left redzone:       fa
  Freed heap region:       fd
  Stack left redzone:      f1
  Stack mid redzone:       f2
  Stack right redzone:     f3
  Stack after return:      f5
  Stack use after scope:   f8
  Global redzone:          f9
  Global init order:       f6
  Poisoned by user:        f7
  Container overflow:      fc
  Array cookie:            ac
  Intra object redzone:    bb
  ASan internal:           fe
  Left alloca redzone:     ca
  Right alloca redzone:    cb
==3579998==ABORTING
```

# wasm runtime

* implement ExternRef Table
  * Val::ExternRef implement
  * VMRawTableInstance::ExternRef(VMExternTableInstance) implement

* Fix import Table
  * type_index map and check

* fix SoftMMU
  * AOT
  * runtime

* implement param mode
  * AOT
  * runtime

* implement Func
  * Func.{new, new_unchecked, wrap, call, typed}
* implement TypedFunc
  * TypedFunc.{new_unchecked, func, call}
* implement Instance
  * Instance.{new, exports, get_export, get_func, get_typed_func}
* implement Linker
  * Linker.{define, func_new, func_new_unchecked, func_wrap, instance, module, alias, alias_module, instantiate, iter, get, get_by_import, get_default}
