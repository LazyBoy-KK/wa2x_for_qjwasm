# aot

## pass ratio of testsuite

| item                        | pass | total | status                    |
| --------------------------- | ---- | ----- | ------------------------- |
| address.wast                | 232  | 260   | todo: trap check          |
| align.wast                  | 156  | 156   | pass                      |
| binary-leb128.wast          | 91   | 91    | pass                      |
| binary.wast                 | 112  | 112   | pass                      |
| block.wast                  | 223  | 223   | pass                      |
| br.wast                     | 97   | 97    | pass                      |
| br_if.wast                  | 118  | 118   | pass                      |
| br_table.wast               | 171  | 174   | todo: reference-types     |
| bulk.wast                   | 49   | 117   | todo: bulk-operations     |
| call.wast                   | 89   | 91    | todo: stackoverflow check |
| call_indirect.wast          | 154  | 170   | todo: stackoverflow check |
| comments.wast               | 7    | 8     | parser error              |
| const.wast                  | 778  | 778   | pass                      |
| conversions.wast            | 552  | 619   | todo: trap check          |
| custom.wast                 | 11   | 11    | pass                      |
| data.wast                   | 61   | 61    | pass                      |
| elem.wast                   | 78   | 99    | various issue             |
| endianness.wast             | 69   | 69    | pass                      |
| exports.wast                | 96   | 96    | pass                      |
| f32.wast                    | 2240 | 2514  | todo: nan canonical       |
| f32_bitwise.wast            | 364  | 364   | pass                      |
| f32_cmp.wast                | 2407 | 2407  | pass                      |
| f64.wast                    | 2240 | 2514  | todo: nan canonical       |
| f64_bitwise.wast            | 364  | 364   | pass                      |
| f64_cmp.wast                | 2407 | 2407  | pass                      |
| fac.wast                    | 7    | 8     | todo: stackoverflow check |
| float_exprs.wast            | 874  | 900   | aot issue                 |
| float_literals.wast         | 159  | 163   | aot issue                 |
| float_memory.wast           | 86   | 90    | aot issue                 |
| float_misc.wast             | 441  | 441   | pass                      |
| forward.wast                | 5    | 5     | pass                      |
| func.wast                   | 171  | 172   | type check issue          |
| func_ptrs.wast              | 29   | 36    | type check issue          |
| global.wast                 | 104  | 110   | todo:ref as value         |
| i32.wast                    | 450  | 460   | aot issue                 |
| i64.wast                    | 406  | 416   | aot issue                 |
| if.wast                     | 241  | 241   | pass                      |
| imports.wast                | 158  | 180   | runtime issue             |
| inline-module.wast          | 1    | 1     | pass                      |
| int_exprs.wast              | 96   | 108   | aot issue                 |
| int_literals.wast           | 51   | 51    | pass                      |
| labels.wast                 | 28   | 29    | aot issue                 |
| left-to-right.wast          | 96   | 96    | pass                      |
| linking.wast                | 79   | 121   | import memory             |
| load.wast                   | 97   | 97    | pass                      |
| local_get.wast              | 36   | 36    | pass                      |
| local_set.wast              | 53   | 53    | pass                      |
| local_tee.wast              | 96   | 97    | todo: nan canonical       |
| loop.wast                   | 120  | 120   | pass                      |
| memory.wast                 | 79   | 79    | pass                      |
| memory_copy.wast            | 4447 | 4450  | aot issue                 |
| memory_fill.wast            | 99   | 100   | aot issue                 |
| memory_grow.wast            | 96   | 96    | pass                      |
| memory_init.wast            | 177  | 240   | todo:bulk-operations      |
| memory_redundancy.wast      | 8    | 8     | pass                      |
| memory_size.wast            | 42   | 42    | pass                      |
| memory_trap.wast            | 182  | 182   | pass                      |
| names.wast                  | 486  | 486   | pass                      |
| nop.wast                    | 88   | 88    | pass                      |
| obsolete-keywords.wast      | 11   | 11    | pass                      |
| ref_func.wast               | 5    | 17    | todo:ref                  |
| ref_is_null.wast            | 2    | 16    | todo:ref                  |
| ref_null.wast               | 0    | 3     | todo:ref                  |
| return.wast                 | 84   | 84    | pass                      |
| select.wast                 | 144  | 148   | todo:ref                  |
| skip-stack-guard-page.wast  | 0    | 10    | todo: stackoverflow check |
| stack.wast                  | 7    | 7     | pass                      |
| start.wast                  | 20   | 20    | pass                      |
| store.wast                  | 68   | 68    | pass                      |
| switch.wast                 | 28   | 28    | pass                      |
| table-sub.wast              | 2    | 2     | pass                      |
| table.wast                  | 19   | 19    | pass                      |
| table_copy.wast             | 0    | 0     | todo:ref                  |
| table_fill.wast             | 9    | 45    | todo:ref                  |
| table_get.wast              | 5    | 16    | todo:ref                  |
| table_grow.wast             | 7    | 50    | todo:ref                  |
| table_init.wast             | 69   | 780   | todo:ref                  |
| table_set.wast              | 7    | 26    | todo:ref                  |
| table_size.wast             | 2    | 39    | todo:ref                  |
| token.wast                  | 58   | 58    | pass                      |
| traps.wast                  | 6    | 36    | aot issue                 |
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

### traps in dead code removed by optimization

* address.wast: https://github.com/bytecodealliance/wasm-micro-runtime/issues/2773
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

### comments.wast

parser error: Newline recognition. need report to wasmparser? 

### conversions.wast

* `{i32, i64}.trunc_{f32, f64}_{s, u}`: missing nan/integer overflow check

see FIXME in `aot/src/lib.rs:3914-3964`

see also: wasm 2.0 nontrapping-float-to-int-conversions

### elem.wast

* todo:bulk-operations
* todo:reference-types

### f32.wast/f64.wast

nan canonical in {f32, f64}.{min ,max}

### float_exprs.wast

Test interesting floating-point "expressions". These tests contain code
patterns which tempt common value-changing optimizations.

* Test that x - 0.0 is not folded to x.
* Test that x*1.0 is not folded to x. See IEEE 754-2008 10.4 "Literal meaning and value-changing optimizations".
* Test that x/1.0 is not folded to x.
* Test that -0.0 - x is not folded to -x.
* Test that -1.0 * x is not folded to -x.
* Test that x/-1.0 is not folded to -x.
* Test that demote(promote(x)) is not folded to x, and aside from NaN is bit-preserving.

### float_literals.wast

```wasm
(module
  (func (export "f32.informally_known_as_plain_snan") (result i32) (i32.reinterpret_f32 (f32.const nan:0x200000)))
  (func (export "f32.misc_nan") (result i32) (i32.reinterpret_f32 (f32.const nan:0x012345)))
  (func (export "f32.misc_positive_nan") (result i32) (i32.reinterpret_f32 (f32.const +nan:0x304050)))
  (func (export "f32.misc_negative_nan") (result i32) (i32.reinterpret_f32 (f32.const -nan:0x2abcde)))
)
(assert_return (invoke "f32.informally_known_as_plain_snan") (i32.const 0x7fa00000))
(assert_return (invoke "f32.misc_nan") (i32.const 0x7f812345))
(assert_return (invoke "f32.misc_positive_nan") (i32.const 0x7fb04050))
(assert_return (invoke "f32.misc_negative_nan") (i32.const 0xffaabcde))
```

### float_memory.wast

```wasm
(module
  (memory (data "\00\00\a0\7f"))

  (func (export "f32.load") (result f32) (f32.load (i32.const 0)))
  (func (export "i32.load") (result i32) (i32.load (i32.const 0)))
  (func (export "f32.store") (f32.store (i32.const 0) (f32.const nan:0x200000)))
  (func (export "i32.store") (i32.store (i32.const 0) (i32.const 0x7fa00000)))
  (func (export "reset") (i32.store (i32.const 0) (i32.const 0)))
)

(invoke "f32.store")
(assert_return (invoke "i32.load") (i32.const 0x7fa00000))
(assert_return (invoke "f32.load") (f32.const nan:0x200000))

(module
  (memory (data "\00\00\00\a0\7f"))

  (func (export "f32.load") (result f32) (f32.load (i32.const 1)))
  (func (export "i32.load") (result i32) (i32.load (i32.const 1)))
  (func (export "f32.store") (f32.store (i32.const 1) (f32.const nan:0x200000)))
  (func (export "i32.store") (i32.store (i32.const 1) (i32.const 0x7fa00000)))
  (func (export "reset") (i32.store (i32.const 1) (i32.const 0)))
)

(invoke "f32.store")
(assert_return (invoke "i32.load") (i32.const 0x7fa00000))
(assert_return (invoke "f32.load") (f32.const nan:0x200000))
```

### func.wast

```wasm
(module
  (type $sig (func))

  (func $empty-sig-1)  ;; should be assigned type $sig
  (func $complex-sig-1 (param f64 i64 f64 i64 f64 i64 f32 i32))
  (func $empty-sig-2)  ;; should be assigned type $sig

  (type $empty-sig-duplicate (func))
  (table funcref
    (elem
      $complex-sig-1 $empty-sig-2 $empty-sig-1
    )
  )

  (func (export "signature-explicit-duplicate")
    (call_indirect (type $empty-sig-duplicate) (i32.const 1))
  )
)

(assert_return (invoke "signature-explicit-duplicate"))
```

### labels.wast

```wasm
(module
  (type (;0;) (func (result i32)))
  (func (;0;) (type 0) (result i32)
    block $l0 (result i32) ;; label = @1
      i32.const 1
      if ;; label = @2
        block $l1 (result i32) ;; label = @3
          i32.const 1
          br 0 (;@3;)
        end
        br 1 (;@1;)
      else
        block ;; label = @3
          block $l1 (result i32) ;; label = @4
            i32.const 1
            br 0 (;@4;)
          end
          drop
        end
      end
      i32.const 1
    end
  )
  (export "br" (func 0))
)
```

# wasm runtime

* implement ExternRef Table
  * Val::ExternRef implement
  * VMRawTableInstance::ExternRef(VMExternTableInstance) implement
    * always as indirect table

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

## thread

* runtime/src/instance/store/types.rs:
  * SharedMemory.atomic_notify, SharedMemory.atomic_wait32, SharedMemory.atomic_wait64
    * See the implement for wasmtime
    * Need userspace or kernel futex implement
