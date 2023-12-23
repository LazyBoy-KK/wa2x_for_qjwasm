# aot

## pass ratio of testsuite

| item                        | pass  | total   | status        | error reason                 |
| --------------------------- | ----- | ------- | ------------- | ---------------------------- |
| address.wast                | 232   | 260     | aot issue     | aot bound check issue        |
| align.wast                  | 156   | 156     | pass          |                              |
| binary-leb128.wast          | 90    | 91      | aot panic     | mismatch frame type          |
| binary.wast                 | 112   | 112     | pass          |                              |
| block.wast                  | 170   | 223     | aot panic     | todo:multi-value             |
| br.wast                     | 20    | 97      | aot panic     | todo:multi-value             |
| br_if.wast                  | 118   | 118     | pass          |                              |
| br_table.wast               | 24    | 174     | aot panic     | todo:externref               |
| bulk.wast                   | 49    | 117     | aot panic     | todo:bulk-operations         |
| call.wast                   | 18    | 91      | aot panic     | todo:multi-value             |
| call_indirect.wast          | crash | unknown | runtime panic | !self.caller.is_null()       |
| comments.wast               | 4     | 4       | pass          |                              |
| const.wast                  | 778   | 778     | pass          |                              |
| conversions.wast            | 552   | 619     | aot issue     | should trap                  |
| custom.wast                 | 11    | 11      | pass          |                              |
| data.wast                   | crash | unknown | runtime panic | global_ty.indirect           |
| elem.wast                   | crash | unknown | runtime panic | index out of bounds          |
| endianness.wast             | 69    | 69      | pass          |                              |
| exports.wast                | 96    | 96      | pass          |                              |
| f32.wast                    | 2240  | 2514    | aot issue     | wrong result                 |
| f32_bitwise.wast            | 364   | 364     | pass          |                              |
| f32_cmp.wast                | 2407  | 2407    | pass          |                              |
| f64.wast                    | 2240  | 2514    | aot issue     | wrong result                 |
| f64_bitwise.wast            | 364   | 364     | pass          |                              |
| f64_cmp.wast                | 2407  | 2407    | pass          |                              |
| fac.wast                    | 0     | 8       | aot panic     | todo:multi-value             |
| float_exprs.wast            | 874   | 900     | aot issue     | wrong result                 |
| float_literals.wast         | 159   | 163     | aot issue     | wrong result                 |
| float_memory.wast           | 86    | 90      | aot issue     | wrong result                 |
| float_misc.wast             | 441   | 441     | pass          |                              |
| forward.wast                | 5     | 5       | pass          |                              |
| func.wast                   | 81    | 172     | aot panic     | todo:multi-value             |
| func_ptrs.wast              | crash | unknown | runtime crash | segmentation fault           |
| global.wast                 | 51    | 110     | aot panic     | todo:ref as value            |
| i32.wast                    | crash | unknown | runtime crash | floating point exception     |
| i64.wast                    | crash | unknown | runtime crash | floating point exception     |
| if.wast                     | 115   | 239     | aot panic     | todo:multi-value             |
| imports.wast                | crash | unknown | runtime panic | !self.caller.is_null()       |
| inline-module.wast          | 1     | 1       | pass          |                              |
| int_exprs.wast              | 94    | 108     | aot issue     | wrong result                 |
| int_literals.wast           | 51    | 51      | pass          |                              |
| labels.wast                 | 3     | 29      | aot panic     | frame is not balanced        |
| left-to-right.wast          | 96    | 96      | pass          |                              |
| linking.wast                | crash | unknown | runtime panic | !self.caller.is_null()       |
| load.wast                   | 96    | 97      | aot issue     | wrong result                 |
| local_get.wast              | 36    | 36      | pass          |                              |
| local_set.wast              | 53    | 53      | pass          |                              |
| local_tee.wast              | 96    | 97      | aot issue     | wrong result                 |
| loop.wast                   | 42    | 120     | aot panic     | todo:multi-value             |
| memory.wast                 | 79    | 79      | pass          |                              |
| memory_copy.wast            | crash | unknown | runtime crash | segmentation fault           |
| memory_fill.wast            | crash | unknown | runtime crash | segmentation fault           |
| memory_grow.wast            | crash | unknown | runtime panic | memory unwrap on None        |
| memory_init.wast            | 177   | 240     | aot panic     | todo:bulk-operations         |
| memory_redundancy.wast      | 8     | 8       | pass          |                              |
| memory_size.wast            | 42    | 42      | pass          |                              |
| memory_trap.wast            | 181   | 182     | aot issue     | wrong result                 |
| names.wast                  | 486   | 486     | pass          |                              |
| nop.wast                    | 84    | 88      | aot issue     | wrong result                 |
| ref_func.wast               | 5     | 17      | aot panic     | todo:ref                     |
| ref_is_null.wast            | 2     | 16      | aot panic     | todo:ref                     |
| ref_null.wast               | 0     | 3       | aot panic     | todo:ref                     |
| return.wast                 | 20    | 84      | aot panic     | mismatch frame type          |
| select.wast                 | 28    | 148     | aot panic     | todo:ref/mismatch frame type |
| skip-stack-guard-page.wast  | 0     | 10      | runtime hang  | stack overflow guard         |
| stack.wast                  | 7     | 7       | pass          |                              |
| start.wast                  | 20    | 20      | pass          |                              |
| store.wast                  | 68    | 68      | pass          |                              |
| switch.wast                 | 28    | 28      | pass          |                              |
| table-sub.wast              | 2     | 2       | pass          |                              |
| table.wast                  | 19    | 19      | pass          |                              |
| table_copy.wast             | crash | unknown | runtime crash | segmentation fault           |
| table_fill.wast             | 9     | 45      | aot panic     | todo:ref                     |
| table_get.wast              | 5     | 16      | aot panic     | todo:ref                     |
| table_grow.wast             | 7     | 50      | aot panic     | todo:ref                     |
| table_init.wast             | 69    | 780     | aot panic     | todo:ref                     |
| table_set.wast              | 7     | 26      | aot panic     | todo:ref                     |
| table_size.wast             | 2     | 39      | aot panic     | todo:ref                     |
| token.wast                  | 2     | 2       | pass          |                              |
| tokens.wast                 | 56    | 56      | pass          |                              |
| traps.wast                  | 4     | 36      | aot issue     | wrong result                 |
| type.wast                   | 2     | 3       | aot panic     | todo:multi-value             |
| unreachable.wast            | 0     | 64      | aot panic     | br to unreachable            |
| unreached-invalid.wast      | 118   | 118     | pass          |                              |
| unreached-valid.wast        | 0     | 7       | aot panic     | br to unreachable            |
| unwind.wast                 | 0     | 50      | aot panic     | mismatch frame type          |
| utf8-custom-section-id.wast | 176   | 176     | pass          |                              |
| utf8-import-field.wast      | 176   | 176     | pass          |                              |
| utf8-import-module.wast     | 176   | 176     | pass          |                              |
| utf8-invalid-encoding.wast  | 176   | 176     | pass          |                              |

## issue found by testsuite

### runtime panic

!self.caller.is_null():
* call_indirect.wast
* imports.wast
* linking.wast

* memory_grow.wast
* data.wast
* elem.wast

### runtime crash

FPE:

* i32.wast
* i64.wast

SEGV:

* func_ptrs.wast
* memory_copy.wast
* memory_fill.wast
* table_copy.wast

### bad codegen/runtime value error

#### should trap
* address.wast: https://github.com/bytecodealliance/wasm-micro-runtime/issues/2773
working with --bound-check=branch but --bound-check=hardware do not

* conversions.wast
* int_exprs.wast
* load.wast
* local_tee.wast
* memory_trap.wast
* nop.wast
* traps.wast

#### float wrong result

* f32.wast
* f64.wast
* float_exprs.wast
* float_literals.wast
* float_memory.wast

### mismatch frame type

* binary-leb128.wast:969

error: mismatch frame type
aot/src/function.rs:79

```wasm
(module
  (type (;0;) (func))
  (func (;0;) (type 0)
    unreachable
    i32.trunc_sat_f32_s
    unreachable
    i32.trunc_sat_f32_u
    unreachable
    i64.trunc_sat_f64_s
    unreachable
    i64.trunc_sat_f64_u
    unreachable
  )
)
```

* labels.wast
* return.wast
* select.wast
* unreachable.wast
* unreached-valid.wast
* unwind.wast

### multi value

* block.wast
* br.wast
* call.wast
* fac.wast
* func.wast
* if.wast
* loop.wast
* type.wast

### bulk-memory-operations

operation: memory.init data.drop table.init elem.drop table.copy

* bulk.wast:
* memory_init.wast

### reference-types

* br_table.wast
* global.wast
* ref_func.wast
* ref_is_null.wast
* ref_null.wast
* table_copy.wast
* table_fill.wast
* table_get.wast
* table_grow.wast
* table_init.wast
* table_set.wast
* table_size.wast

# wasm runtime

* implement ExternRef Table
  * Val::ExternRef implement
  * VMRawTableInstance::ExternRef(VMExternTableInstance) implement
    * always as indirect table

* Fix import Table
  * type_index map and check

* implement SoftMMU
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
