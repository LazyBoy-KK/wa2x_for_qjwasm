# aot

## pass ratio of testsuite

total pass tatio: 54156/54238 = 99.8%

| item                                  | pass | total | status                    |
| ------------------------------------- | ---- | ----- | ------------------------- |
| address.wast                          | 232  | 260   | DCE?                      |
| align.wast                            | 162  | 162   | pass                      |
| atomic.wast                           | 314  | 314   | pass                      |
| atomic_wait_notify.wast               | 21   | 21    | pass                      |
| binary-leb128.wast                    | 91   | 91    | pass                      |
| binary.wast                           | 112  | 112   | pass                      |
| block.wast                            | 223  | 223   | pass                      |
| br.wast                               | 97   | 97    | pass                      |
| br_if.wast                            | 118  | 118   | pass                      |
| br_table.wast                         | 174  | 174   | pass                      |
| bulk.wast                             | 117  | 117   | pass                      |
| call.wast                             | 89   | 91    | todo: stackoverflow check |
| call_indirect.wast                    | 168  | 170   | todo: stackoverflow check |
| comments.wast                         | 8    | 8     | pass                      |
| const.wast                            | 778  | 778   | pass                      |
| conversions.wast                      | 619  | 619   | pass                      |
| custom.wast                           | 11   | 11    | pass                      |
| data.wast                             | 61   | 61    | pass                      |
| elem.wast                             | 95   | 98    | todo: ref                 |
| endianness.wast                       | 69   | 69    | pass                      |
| exports.wast                          | 96   | 96    | pass                      |
| f32.wast                              | 2514 | 2514  | pass                      |
| f32_bitwise.wast                      | 364  | 364   | pass                      |
| f32_cmp.wast                          | 2407 | 2407  | pass                      |
| f64.wast                              | 2514 | 2514  | pass                      |
| f64_bitwise.wast                      | 364  | 364   | pass                      |
| f64_cmp.wast                          | 2407 | 2407  | pass                      |
| fac.wast                              | 7    | 8     | todo: stackoverflow check |
| float_exprs.wast                      | 900  | 900   | pass                      |
| float_literals.wast                   | 179  | 179   | pass                      |
| float_memory.wast                     | 90   | 90    | pass                      |
| float_misc.wast                       | 441  | 441   | pass                      |
| forward.wast                          | 5    | 5     | pass                      |
| func.wast                             | 172  | 172   | pass                      |
| func_ptrs.wast                        | 36   | 36    | pass                      |
| global.wast                           | 108  | 108   | pass                      |
| i32.wast                              | 460  | 460   | pass                      |
| i64.wast                              | 416  | 416   | pass                      |
| if.wast                               | 241  | 241   | pass                      |
| imports.wast                          | 186  | 186   | pass                      |
| inline-module.wast                    | 1    | 1     | pass                      |
| int_exprs.wast                        | 108  | 108   | pass                      |
| int_literals.wast                     | 51   | 51    | pass                      |
| labels.wast                           | 29   | 29    | pass                      |
| left-to-right.wast                    | 96   | 96    | pass                      |
| linking.wast                          | 129  | 132   | crash  !!!                |
| load.wast                             | 97   | 97    | pass                      |
| local_get.wast                        | 36   | 36    | pass                      |
| local_set.wast                        | 53   | 53    | pass                      |
| local_tee.wast                        | 97   | 97    | pass                      |
| loop.wast                             | 120  | 120   | pass                      |
| memory.wast                           | 88   | 88    | pass                      |
| memory_copy.wast                      | 4450 | 4450  | pass                      |
| memory_fill.wast                      | 100  | 100   | pass                      |
| memory_grow.wast                      | 96   | 96    | pass                      |
| memory_init.wast                      | 240  | 240   | pass                      |
| memory_redundancy.wast                | 8    | 8     | pass                      |
| memory_size.wast                      | 42   | 42    | pass                      |
| memory_trap.wast                      | 182  | 182   | pass                      |
| names.wast                            | 486  | 486   | pass                      |
| nop.wast                              | 88   | 88    | pass                      |
| obsolete-keywords.wast                | 11   | 11    | pass                      |
| ref_func.wast                         | 5    | 17    | todo:ref                  |
| ref_is_null.wast                      | 16   | 16    | pass                      |
| ref_null.wast                         | 3    | 3     | pass                      |
| return.wast                           | 84   | 84    | pass                      |
| select.wast                           | 148  | 148   | pass                      |
| skip-stack-guard-page.wast            | 0    | 10    | todo: stackoverflow check |
| stack.wast                            | 7    | 7     | pass                      |
| start.wast                            | 20   | 20    | pass                      |
| store.wast                            | 68   | 68    | pass                      |
| switch.wast                           | 28   | 28    | pass                      |
| table-sub.wast                        | 2    | 2     | pass                      |
| table.wast                            | 19   | 19    | pass                      |
| table_copy.wast                       | 1728 | 1728  | pass                      |
| table_fill.wast                       | 45   | 45    | pass                      |
| table_get.wast                        | 16   | 16    | pass(buggy)               |
| table_grow.wast                       | 44   | 50    | todo:ref                  |
| table_init.wast                       | 780  | 780   | pass                      |
| table_set.wast                        | 26   | 26    | pass                      |
| table_size.wast                       | 39   | 39    | pass                      |
| token.wast                            | 58   | 58    | pass                      |
| traps.wast                            | 22   | 36    | DCE?                      |
| type.wast                             | 3    | 3     | pass                      |
| unreachable.wast                      | 64   | 64    | pass                      |
| unreached-invalid.wast                | 118  | 118   | pass                      |
| unreached-valid.wast                  | 7    | 7     | pass                      |
| unwind.wast                           | 50   | 50    | pass                      |
| utf8-custom-section-id.wast           | 176  | 176   | pass                      |
| utf8-import-field.wast                | 176  | 176   | pass                      |
| utf8-import-module.wast               | 176  | 176   | pass                      |
| utf8-invalid-encoding.wast            | 176  | 176   | pass                      |
| simd_address.wast                     | 48   | 49    | DCE?                      |
| simd_align.wast                       | 100  | 100   | pass                      |
| simd_bit_shift.wast                   | 252  | 252   | pass                      |
| simd_bitwise.wast                     | 169  | 169   | pass                      |
| simd_boolean.wast                     | 277  | 277   | pass                      |
| simd_const.wast                       | 757  | 757   | pass                      |
| simd_conversions.wast                 | 282  | 282   | pass                      |
| simd_f32x4_arith.wast                 | 1822 | 1822  | pass                      |
| simd_f32x4_cmp.wast                   | 2607 | 2607  | pass                      |
| simd_f32x4_pmin_pmax.wast             | 3887 | 3887  | pass                      |
| simd_f32x4_rounding.wast              | 201  | 201   | pass                      |
| simd_f32x4.wast                       | 790  | 790   | pass                      |
| simd_f64x2_arith.wast                 | 1825 | 1825  | pass                      |
| simd_f64x2_cmp.wast                   | 2685 | 2685  | pass                      |
| simd_f64x2_pmin_pmax.wast             | 3887 | 3887  | pass                      |
| simd_f64x2_rounding.wast              | 201  | 201   | pass                      |
| simd_f64x2.wast                       | 803  | 803   | pass                      |
| simd_i16x8_arith.wast                 | 194  | 194   | pass                      |
| simd_i16x8_arith2.wast                | 172  | 172   | pass                      |
| simd_i16x8_cmp.wast                   | 465  | 465   | pass                      |
| simd_i16x8_extadd_pairwise_i8x16.wast | 21   | 21    | pass                      |
| simd_i16x8_extmul_i8x16.wast          | 117  | 117   | pass                      |
| simd_i16x8_q15mulr_sat_s.wast         | 30   | 30    | pass                      |
| simd_i16x8_sat_arith.wast             | 222  | 222   | pass                      |
| simd_i32x4_arith.wast                 | 194  | 194   | pass                      |
| simd_i32x4_arith2.wast                | 149  | 149   | pass                      |
| simd_i32x4_cmp.wast                   | 475  | 475   | pass                      |
| simd_i32x4_dot_i16x8.wast             | 30   | 30    | pass                      |
| simd_i32x4_extadd_pairwise_i16x8.wast | 21   | 21    | pass                      |
| simd_i32x4_extmul_i16x8.wast          | 117  | 117   | pass                      |
| simd_i32x4_trunc_sat_f32x4.wast       | 107  | 107   | pass                      |
| simd_i32x4_trunc_sat_f64x2.wast       | 107  | 107   | pass                      |
| simd_i64x2_arith.wast                 | 200  | 200   | pass                      |
| simd_i64x2_arith2.wast                | 25   | 25    | pass                      |
| simd_i64x2_cmp.wast                   | 113  | 113   | pass                      |
| simd_i64x2_extmul_i32x4.wast          | 117  | 117   | pass                      |
| simd_i8x16_arith.wast                 | 131  | 131   | pass                      |
| simd_i8x16_arith2.wast                | 211  | 211   | pass                      |
| simd_i8x16_cmp.wast                   | 445  | 445   | pass                      |
| simd_i8x16_sat_arith.wast             | 214  | 214   | pass                      |
| simd_int_to_int_extend.wast           | 253  | 253   | pass                      |
| simd_lane.wast                        | 475  | 475   | pass                      |
| simd_linking.wast                     | 3    | 3     | pass                      |
| simd_load_extend.wast                 | 104  | 104   | pass                      |
| simd_load_splat.wast                  | 126  | 126   | pass                      |
| simd_load_zero.wast                   | 39   | 39    | pass                      |
| simd_load.wast                        | 39   | 39    | pass                      |
| simd_load8_lane.wast                  | 52   | 52    | pass                      |
| simd_load16_lane.wast                 | 36   | 36    | pass                      |
| simd_load32_lane.wast                 | 24   | 24    | pass                      |
| simd_load64_lane.wast                 | 16   | 16    | pass                      |
| simd_splat.wast                       | 185  | 185   | pass                      |
| simd_store.wast                       | 28   | 28    | pass                      |
| simd_store8_lane.wast                 | 52   | 52    | pass                      |
| simd_store16_lane.wast                | 36   | 36    | pass                      |
| simd_store32_lane.wast                | 24   | 24    | pass                      |
| simd_store64_lane.wast                | 16   | 16    | pass                      |

## issue found by testsuite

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

* elem.wast
* ref_func.wast: not implement
* table_get.wast: need stable address 
* table_grow.wast: indirect table is broken after grow

### linking.wast use-after-free

UAF in wa2x_type_check

crash in linking.wast line 275, 276, 288

     Running `/var/tmp/rust/x86_64-unknown-linux-musl/debug/testsuite tests/wasm-core/linking.wast`
```
> call call Mt.call: [I32(0)]
> call call: [I32(0)]
> call call: [I32(20)]
> call call: [I32(7)]
> call call: [I32(7)]
=================================================================
==1107735==ERROR: AddressSanitizer: heap-use-after-free on address 0x507000002b70 at pc 0x555d794be638 bp 0x7fff97816cc0 sp 0x7fff97816cb8
READ of size 8 at 0x507000002b70 thread T0
/usr/lib/llvm/18/bin/llvm-symbolizer: error: '/home/han/Project/runtime/.tmpna9OqJ/module.so': No such file or directory
    #0 0x555d794be637 in core::ptr::non_null::NonNull$LT$T$GT$::as_ref::h955f52bbbe27d2ba /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/core/src/ptr/non_null.rs:402:20
    #1 0x555d794be637 in alloc::sync::Arc$LT$T$C$A$GT$::inner::h5b222af6b9e9efff /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/alloc/src/sync.rs:1833:27
    #2 0x555d794be637 in _$LT$alloc..sync..Arc$LT$T$C$A$GT$$u20$as$u20$core..ops..deref..Deref$GT$::deref::h091b1d4c778a0797 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/alloc/src/sync.rs:2143:15
    #3 0x555d794902ba in runtime::module::Module::metadata::hb1e20419ae194900 /home/han/Project/runtime/runtime/src/module/mod.rs:113:10
    #4 0x555d794c8a7f in runtime::instance::inner::VMFuncRef::ty::_$u7b$$u7b$closure$u7d$$u7d$::hb0efd68013c4ba90 /home/han/Project/runtime/runtime/src/instance/inner.rs:1385:18
    #5 0x555d794c4b0a in runtime::instance::inner::InstanceInner::from_vmctx::h91cbd45fcb65d377 /home/han/Project/runtime/runtime/src/instance/inner.rs:171:9
    #6 0x555d79515dbf in runtime::instance::inner::VMFuncRef::ty::hd31d66d7d233ad21 /home/han/Project/runtime/runtime/src/instance/inner.rs:1384:13
    #7 0x555d794a18f0 in runtime::builtin::wa2x_type_check::_$u7b$$u7b$closure$u7d$$u7d$::hed86773b9235df4f /home/han/Project/runtime/runtime/src/builtin.rs:108:13
    #8 0x555d794c440f in runtime::instance::inner::InstanceInner::from_vmctx::h63190c6f4058d80f /home/han/Project/runtime/runtime/src/instance/inner.rs:171:9
    #9 0x555d7949e740 in wa2x_type_check /home/han/Project/runtime/runtime/src/builtin.rs:106:20
    #10 0x7f74c93d75d2  (/home/han/Project/runtime/.tmpna9OqJ/module.so+0x15d2)
    #11 0x7f74c93d763e  (/home/han/Project/runtime/.tmpna9OqJ/module.so+0x163e)
    #12 0x555d794c8d1e in runtime::instance::inner::VMFuncRef::call_unchecked::_$u7b$$u7b$closure$u7d$$u7d$::hae411ddb021e3a15 /home/han/Project/runtime/runtime/src/instance/inner.rs:1471:48
    #13 0x555d794a8a58 in core::ops::function::FnOnce::call_once::hd802f099fc1ceabf /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/core/src/ops/function.rs:250:5
    #14 0x555d794e87b6 in std::panicking::try::do_call::h10e88e5253d2daa2 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panicking.rs:557:40
    #15 0x555d794e86aa in __rust_try 9wx8p16wk3siscm3zehl3xt4y
    #16 0x555d794e8413 in std::panicking::try::h3c9cd622d48f340e /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panicking.rs:521:19
    #17 0x555d794e8413 in std::panic::catch_unwind::h53855d508079d9a6 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panic.rs:350:14
    #18 0x555d794a3341 in runtime::unwind::catch_unwind::h5bbabc0f6a1b6909 /home/han/Project/runtime/runtime/src/unwind.rs:85:5
    #19 0x555d7951663d in runtime::instance::inner::VMFuncRef::call_unchecked::h0adb599f357bebc3 /home/han/Project/runtime/runtime/src/instance/inner.rs:1471:9
    #20 0x555d7903c28f in runtime::instance::store::func::Func::call::hdff47515d39d5d57 /home/han/Project/runtime/runtime/src/instance/store/func.rs:205:48
    #21 0x555d78ffb74a in testsuite::interpreter::WastInterpreter::invoke_handler::h9e158c07b982dc74 /home/han/Project/runtime/testsuite/src/interpreter.rs:165:9
    #22 0x555d78ffd674 in testsuite::interpreter::WastInterpreter::assert_return::he769d30c105eff90 /home/han/Project/runtime/testsuite/src/interpreter.rs:192:28
    #23 0x555d79044511 in testsuite::interpreter::WastInterpreter::run::hae51d36343e85ce5 /home/han/Project/runtime/testsuite/src/interpreter.rs:359:21
    #24 0x555d7903ce1e in testsuite::run_test::h9541f1626c89e1ea /home/han/Project/runtime/testsuite/src/main.rs:10:45
    #25 0x555d7903e726 in testsuite::main::h3e0d3d24146d852c /home/han/Project/runtime/testsuite/src/main.rs:27:9
    #26 0x555d7904b02a in core::ops::function::FnOnce::call_once::hfee0053a0c00828e /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/core/src/ops/function.rs:250:5
    #27 0x555d78fe583d in std::sys::backtrace::__rust_begin_short_backtrace::h69b0093027aef786 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/sys/backtrace.rs:156:18
    #28 0x555d78fe07e4 in std::rt::lang_start::_$u7b$$u7b$closure$u7d$$u7d$::he72c2722cf0b46ab /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/rt.rs:164:18
    #29 0x555d79665d26 in core::ops::function::impls::_$LT$impl$u20$core..ops..function..FnOnce$LT$A$GT$$u20$for$u20$$RF$F$GT$::call_once::hf819f44c0c57cd14 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/core/src/ops/function.rs:284:13
    #30 0x555d79665d26 in std::panicking::try::do_call::hf1ce852ee155a92f /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panicking.rs:557:40
    #31 0x555d79665d26 in std::panicking::try::h34b314c82ced4d0e /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panicking.rs:521:19
    #32 0x555d79665d26 in std::panic::catch_unwind::ha29717da35a0ffc2 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panic.rs:350:14
    #33 0x555d79665d26 in std::rt::lang_start_internal::_$u7b$$u7b$closure$u7d$$u7d$::h2cdcb90f75532067 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/rt.rs:143:48
    #34 0x555d79665d26 in std::panicking::try::do_call::h835ef5d79f0a2773 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panicking.rs:557:40
    #35 0x555d79665d26 in std::panicking::try::h72351f6174318a0d /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panicking.rs:521:19
    #36 0x555d79665d26 in std::panic::catch_unwind::hffd562b6e62bc4a8 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panic.rs:350:14
    #37 0x555d79665d26 in std::rt::lang_start_internal::h876f38d4bf658c62 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/rt.rs:143:20
    #38 0x555d78fe0688 in std::rt::lang_start::h7b335dca2f81f7ce /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/rt.rs:163:17
    #39 0x555d7903e9fd in main (/var/tmp/rust/x86_64-unknown-linux-musl/debug/testsuite+0x41a9fd)

0x507000002b70 is located 0 bytes inside of 65-byte region [0x507000002b70,0x507000002bb1)
freed by thread T0 here:
    #0 0x555d78fa2e77 in free.part.0 /checkout/src/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:52:3
    #1 0x555d794a68c4 in alloc::alloc::dealloc::hd93cf72fc2ccc381 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/alloc/src/alloc.rs:119:14
    #2 0x555d7950ab10 in runtime::instance::inner::InstanceInner::dealloc::hf96e58fc1e03c1e3 /home/han/Project/runtime/runtime/src/instance/inner.rs:125:9
    #3 0x555d79016f76 in runtime::instance::store::types::Instance::new::hfb395c5619010878 /home/han/Project/runtime/runtime/src/instance/store/types.rs:681:24
    #4 0x555d7900bb77 in runtime::instance::store::linker::Linker$LT$T$GT$::instantiate::hfe11e0699fa30426 /home/han/Project/runtime/runtime/src/instance/store/linker.rs:230:9
    #5 0x555d78ff88ac in testsuite::interpreter::WastInterpreter::module_handler::h6fe66f64323dbc00 /home/han/Project/runtime/testsuite/src/interpreter.rs:51:24
    #6 0x555d78ff9e0b in testsuite::interpreter::WastInterpreter::assert_trap::h41ee93b05c71ebd7 /home/han/Project/runtime/testsuite/src/interpreter.rs:93:38
    #7 0x555d7904449a in testsuite::interpreter::WastInterpreter::run::hae51d36343e85ce5 /home/han/Project/runtime/testsuite/src/interpreter.rs:346:21
    #8 0x555d7903ce1e in testsuite::run_test::h9541f1626c89e1ea /home/han/Project/runtime/testsuite/src/main.rs:10:45
    #9 0x555d7903e726 in testsuite::main::h3e0d3d24146d852c /home/han/Project/runtime/testsuite/src/main.rs:27:9
    #10 0x555d7904b02a in core::ops::function::FnOnce::call_once::hfee0053a0c00828e /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/core/src/ops/function.rs:250:5
    #11 0x555d79665d26 in core::ops::function::impls::_$LT$impl$u20$core..ops..function..FnOnce$LT$A$GT$$u20$for$u20$$RF$F$GT$::call_once::hf819f44c0c57cd14 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/core/src/ops/function.rs:284:13
    #12 0x555d79665d26 in std::panicking::try::do_call::hf1ce852ee155a92f /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panicking.rs:557:40
    #13 0x555d79665d26 in std::panicking::try::h34b314c82ced4d0e /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panicking.rs:521:19
    #14 0x555d79665d26 in std::panic::catch_unwind::ha29717da35a0ffc2 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panic.rs:350:14
    #15 0x555d79665d26 in std::rt::lang_start_internal::_$u7b$$u7b$closure$u7d$$u7d$::h2cdcb90f75532067 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/rt.rs:143:48
    #16 0x555d79665d26 in std::panicking::try::do_call::h835ef5d79f0a2773 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panicking.rs:557:40
    #17 0x555d79665d26 in std::panicking::try::h72351f6174318a0d /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panicking.rs:521:19
    #18 0x555d79665d26 in std::panic::catch_unwind::hffd562b6e62bc4a8 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panic.rs:350:14
    #19 0x555d79665d26 in std::rt::lang_start_internal::h876f38d4bf658c62 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/rt.rs:143:20
    #20 0x555d78fe0688 in std::rt::lang_start::h7b335dca2f81f7ce /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/rt.rs:163:17
    #21 0x555d7903e9fd in main (/var/tmp/rust/x86_64-unknown-linux-musl/debug/testsuite+0x41a9fd)

previously allocated by thread T0 here:
    #0 0x555d78fa3e07 in calloc /checkout/src/llvm-project/compiler-rt/lib/asan/asan_malloc_linux.cpp:75:3
    #1 0x555d794a6145 in alloc::alloc::alloc_zeroed::h20ea7bb6876fcff5 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/alloc/src/alloc.rs:172:14
    #2 0x555d7950a96c in runtime::instance::inner::InstanceInner::new::h511709152d31fd4e /home/han/Project/runtime/runtime/src/instance/inner.rs:109:23
    #3 0x555d794f980b in runtime::instance::store::types::Instance::new_inner::h4d7f7fa31431ce25 /home/han/Project/runtime/runtime/src/instance/store/types.rs:692:32
    #4 0x555d79016f76 in runtime::instance::store::types::Instance::new::hfb395c5619010878 /home/han/Project/runtime/runtime/src/instance/store/types.rs:681:24
    #5 0x555d7900bb77 in runtime::instance::store::linker::Linker$LT$T$GT$::instantiate::hfe11e0699fa30426 /home/han/Project/runtime/runtime/src/instance/store/linker.rs:230:9
    #6 0x555d78ff88ac in testsuite::interpreter::WastInterpreter::module_handler::h6fe66f64323dbc00 /home/han/Project/runtime/testsuite/src/interpreter.rs:51:24
    #7 0x555d78ff9e0b in testsuite::interpreter::WastInterpreter::assert_trap::h41ee93b05c71ebd7 /home/han/Project/runtime/testsuite/src/interpreter.rs:93:38
    #8 0x555d7904449a in testsuite::interpreter::WastInterpreter::run::hae51d36343e85ce5 /home/han/Project/runtime/testsuite/src/interpreter.rs:346:21
    #9 0x555d7903ce1e in testsuite::run_test::h9541f1626c89e1ea /home/han/Project/runtime/testsuite/src/main.rs:10:45
    #10 0x555d7903e726 in testsuite::main::h3e0d3d24146d852c /home/han/Project/runtime/testsuite/src/main.rs:27:9
    #11 0x555d7904b02a in core::ops::function::FnOnce::call_once::hfee0053a0c00828e /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/core/src/ops/function.rs:250:5
    #12 0x555d79665d26 in core::ops::function::impls::_$LT$impl$u20$core..ops..function..FnOnce$LT$A$GT$$u20$for$u20$$RF$F$GT$::call_once::hf819f44c0c57cd14 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/core/src/ops/function.rs:284:13
    #13 0x555d79665d26 in std::panicking::try::do_call::hf1ce852ee155a92f /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panicking.rs:557:40
    #14 0x555d79665d26 in std::panicking::try::h34b314c82ced4d0e /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panicking.rs:521:19
    #15 0x555d79665d26 in std::panic::catch_unwind::ha29717da35a0ffc2 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panic.rs:350:14
    #16 0x555d79665d26 in std::rt::lang_start_internal::_$u7b$$u7b$closure$u7d$$u7d$::h2cdcb90f75532067 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/rt.rs:143:48
    #17 0x555d79665d26 in std::panicking::try::do_call::h835ef5d79f0a2773 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panicking.rs:557:40
    #18 0x555d79665d26 in std::panicking::try::h72351f6174318a0d /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panicking.rs:521:19
    #19 0x555d79665d26 in std::panic::catch_unwind::hffd562b6e62bc4a8 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/panic.rs:350:14
    #20 0x555d79665d26 in std::rt::lang_start_internal::h876f38d4bf658c62 /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/rt.rs:143:20
    #21 0x555d78fe0688 in std::rt::lang_start::h7b335dca2f81f7ce /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/std/src/rt.rs:163:17
    #22 0x555d7903e9fd in main (/var/tmp/rust/x86_64-unknown-linux-musl/debug/testsuite+0x41a9fd)

SUMMARY: AddressSanitizer: heap-use-after-free /rustc/2cbbe8b8bb2be672b14cf741a2f0ec24a49f3f0b/library/core/src/ptr/non_null.rs:402:20 in core::ptr::non_null::NonNull$LT$T$GT$::as_ref::h955f52bbbe27d2ba
Shadow bytes around the buggy address:
  0x507000002880: fd fd fd fd fd fa fa fa fa fa fd fd fd fd fd fd
  0x507000002900: fd fd fd fd fa fa fa fa fd fd fd fd fd fd fd fd
  0x507000002980: fd fd fa fa fa fa fd fd fd fd fd fd fd fd fd fa
  0x507000002a00: fa fa fa fa fd fd fd fd fd fd fd fd fd fd fa fa
  0x507000002a80: fa fa fd fd fd fd fd fd fd fd fd fa fa fa fa fa
=>0x507000002b00: fd fd fd fd fd fd fd fd fd fd fa fa fa fa[fd]fd
  0x507000002b80: fd fd fd fd fd fd fd fa fa fa fa fa fa fa fa fa
  0x507000002c00: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
  0x507000002c80: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
  0x507000002d00: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
  0x507000002d80: fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa fa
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
==1107735==ABORTING
```

### rewrite init_vmctx

performance regression: 99e2755c1ace1ecd1edf6d2c36a9f8e52e2a1e39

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

m1 on 577f33d62c7c9823e82b08c7be902a2cf15a44e6

```
Total ticks      : 15022
Total time (secs): 15.022000
Iterations/Sec   : 26627.612835
Iterations       : 400000
```

### unwind is broken on aarch64-apple-darwin

fatal runtime error: failed to initiate panic, error 5

### sjlj is broken on aarch64-apple-darwin

__builtin_setjmp is not supported for the current target

# wasm runtime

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
