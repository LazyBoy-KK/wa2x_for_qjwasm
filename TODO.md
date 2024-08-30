# aot

## pass ratio of testsuite

total pass tatio: 54224/54260 = 99.93%

| item                                  | pass | total | status                    |
| ------------------------------------- | ---- | ----- | ------------------------- |
| address.wast                          | 260  | 260   | pass                      |
| align.wast                            | 162  | 162   | pass                      |
| atomic.wast                           | 314  | 314   | pass                      |
| atomic_wait_notify.wast               | 21   | 21    | pass                      |
| binary-leb128.wast                    | 91   | 91    | pass                      |
| binary.wast                           | 134  | 134   | pass                      |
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
| linking.wast                          | 132  | 132   | pass                      |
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
| traps.wast                            | 36   | 36    | pass                      |
| type.wast                             | 3    | 3     | pass                      |
| unreachable.wast                      | 64   | 64    | pass                      |
| unreached-invalid.wast                | 118  | 118   | pass                      |
| unreached-valid.wast                  | 7    | 7     | pass                      |
| unwind.wast                           | 50   | 50    | pass                      |
| utf8-custom-section-id.wast           | 176  | 176   | pass                      |
| utf8-import-field.wast                | 176  | 176   | pass                      |
| utf8-import-module.wast               | 176  | 176   | pass                      |
| utf8-invalid-encoding.wast            | 176  | 176   | pass                      |
| simd_address.wast                     | 49   | 49    | pass                      |
| simd_align.wast                       | 100  | 100   | pass                      |
| simd_bit_shift.wast                   | 252  | 252   | pass                      |
| simd_bitwise.wast                     | 169  | 169   | pass                      |
| simd_boolean.wast                     | 277  | 277   | pass                      |
| simd_const.wast                       | 757  | 757   | pass                      |
| simd_conversions.wast                 | 282  | 282   | pass                      |
| simd_f32x4.wast                       | 790  | 790   | pass                      |
| simd_f32x4_arith.wast                 | 1822 | 1822  | pass                      |
| simd_f32x4_cmp.wast                   | 2607 | 2607  | pass                      |
| simd_f32x4_pmin_pmax.wast             | 3887 | 3887  | pass                      |
| simd_f32x4_rounding.wast              | 201  | 201   | pass                      |
| simd_f64x2.wast                       | 803  | 803   | pass                      |
| simd_f64x2_arith.wast                 | 1825 | 1825  | pass                      |
| simd_f64x2_cmp.wast                   | 2685 | 2685  | pass                      |
| simd_f64x2_pmin_pmax.wast             | 3887 | 3887  | pass                      |
| simd_f64x2_rounding.wast              | 201  | 201   | pass                      |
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
| simd_load.wast                        | 39   | 39    | pass                      |
| simd_load16_lane.wast                 | 36   | 36    | pass                      |
| simd_load32_lane.wast                 | 24   | 24    | pass                      |
| simd_load64_lane.wast                 | 16   | 16    | pass                      |
| simd_load8_lane.wast                  | 52   | 52    | pass                      |
| simd_load_extend.wast                 | 104  | 104   | pass                      |
| simd_load_splat.wast                  | 126  | 126   | pass                      |
| simd_load_zero.wast                   | 39   | 39    | pass                      |
| simd_splat.wast                       | 185  | 185   | pass                      |
| simd_store.wast                       | 28   | 28    | pass                      |
| simd_store16_lane.wast                | 36   | 36    | pass                      |
| simd_store32_lane.wast                | 24   | 24    | pass                      |
| simd_store64_lane.wast                | 16   | 16    | pass                      |
| simd_store8_lane.wast                 | 52   | 52    | pass                      |

## issue found by testsuite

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

Need --enable-funcref to use Ref as value

new VMFuncRef layout:

```rust
pub struct VMFuncRef {
    /// wasm function: Pointer to native aot code
    /// native call host function: native function/trampoline
    /// array call host function: w2a trampoline
    pub native_call: *const c_void,
    /// Pointer to VMContext/VMArrayCallContext/VMNativeCallContext
    pub vmctx: *mut VMContext,
    /// type index for this function.
    /// use u32::MAX as invalid value
    /// index is from caller's module
    pub type_index: u32,
    /// Offset of stable address to vmctx?
    pub offset: u32
    /// Pointer to caller's VMContext
    pub caller: *mut VMContext,
}
```

* externref in global: full support without issue
  * import mutable -> u64
  * import immutable -> u64
  * mutable -> u64
  * immutable ref.null -> const 0
  * immutable global.get -> u64

* funcref in global
  * import mutable funcref -> pointer
  * import immutable funcref -> pointer
  * mutable funcref -> pointer
  * immutable ref.null -> const null
  * immutable ref.func -> pointer
  * immutable global.get -> pointer

* externref in elem: no support at all
  * ref.null -> null pointer
  * global.get -> immutable import externref

* funcref in elem
  * MVP: function index -> import function/defined function
  * ref.null -> null pointer
  * ref.func -> import function/defined function
  * global.get -> immutable import funcref

* pop funcref from stack
  * ~~ref.is_null~~
  * table.fill
  * table.set
  * table.grow
  * ref.as_non_null
  * br_on_null
  * br_on_non_null

* push funcref to stack
  * ~~ref.null~~
  * ref.func
  * table.get
  * ref.as_non_null

* elem.wast: 
* ref_func.wast: not implement
* table_get.wast: need stable address 
* table_grow.wast: indirect table is broken after grow

### stack limit check

* call.wast, call_indirect.wast

Those functions will stack overflow

```wasm
(module
(type $proc (func))
(table funcref (elem $runaway2 $mutual-runaway3 $mutual-runaway4))
(func $runaway1 (export "runaway1") (call $runaway1))
(func $mutual-runaway1 (export "mutual-runaway1") (call $mutual-runaway2))
(func $mutual-runaway2 (call $mutual-runaway1))
(func $runaway2 (export "runaway2") (call_indirect (type $proc) (i32.const 0)))
(func $mutual-runaway3 (export "mutual-runaway2") (call_indirect (type $proc) (i32.const 2)))
(func $mutual-runaway4 (call_indirect (type $proc) (i32.const 1)))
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

### unwind from signal frame is broken on x86_64-unknown-linux-musl with LLVM-libunwind if SA_ONSTACK is enabled

rsp register is not restored from ucontext

### unwind from signal frame is broken on aarch64-apple-darwin

the signal frame don't have eh_frame info

### sjlj is broken on aarch64-apple-darwin

__builtin_setjmp is not supported for the current target

# Standardized features in WASM 3.0 release

Those features are standardized in recent Wasm WG meeting (2024-07-10)

* tail call (not implemented)
* extended constant expressions (need test)
* typed function references (not implemented)
* GC (not implemented)
* multiple memories (not implemented)
* relaxed SIMD (not implemented)
* custom annotation (parser only?)
* branch hinting (not implemented)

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
