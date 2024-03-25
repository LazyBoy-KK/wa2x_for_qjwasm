# WebAssembly core spec test report

## address.wast

**test pass: 232/260**

```
assert_trap failed in address.wast 201:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 202:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 203:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 204:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 205:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 207:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 208:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 209:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 210:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 211:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 496:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 497:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 498:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 499:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 500:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 501:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 502:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 504:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 505:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 506:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 507:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 508:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 509:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 510:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 559:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 560:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 609:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in address.wast 610:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```


## align.wast

**test pass: 156/156**


## binary-leb128.wast

**test pass: 91/91**


## binary.wast

**test pass: 112/112**


## block.wast

**test pass: 223/223**


## br.wast

**test pass: 97/97**


## br_if.wast

**test pass: 118/118**


## br_table.wast

**test pass: 171/174**

```
assert_return failed in br_table.wast 1188:2

Caused by:
    no exported function meet-externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in br_table.wast 1189:2

Caused by:
    no exported function meet-externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in br_table.wast 1190:2

Caused by:
    no exported function meet-externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```


## bulk.wast

**test pass: 49/117**

```
assert_return failed in bulk.wast 45:2

Caused by:
    expected value 0, found 1

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in bulk.wast 46:2

Caused by:
    expected value 0, found 1

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_trap failed in bulk.wast 52:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in bulk.wast 108:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in bulk.wast 110:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
instantiate module failed in bulk.wast 115:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in bulk.wast 129:2

Caused by:
    no exported function init in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 130:2

Caused by:
    expected value 187, found 170

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in bulk.wast 131:2

Caused by:
    expected value 204, found 187

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in bulk.wast 132:2

Caused by:
    expected value 0, found 204

Location:
    testsuite/src/interpreter.rs:470:17
```

```
invoke failed in bulk.wast 135:2

Caused by:
    no exported function init in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in bulk.wast 138:2

Caused by:
    expected error message containing "out of bounds memory access", found "no exported function init in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in bulk.wast 140:2

Caused by:
    expected value 204, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in bulk.wast 141:2

Caused by:
    expected value 221, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
invoke failed in bulk.wast 144:2

Caused by:
    no exported function init in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
invoke failed in bulk.wast 145:2

Caused by:
    no exported function init in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in bulk.wast 148:2

Caused by:
    expected error message containing "out of bounds memory access", found "no exported function init in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in bulk.wast 150:2

Caused by:
    expected error message containing "out of bounds memory access", found "no exported function init in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in bulk.wast 154:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4143[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in bulk.wast 168:2

Caused by:
    no exported function init_passive in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
invoke failed in bulk.wast 169:2

Caused by:
    no exported function drop_passive in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
invoke failed in bulk.wast 170:2

Caused by:
    no exported function drop_passive in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 171:2

Caused by:
    no exported function init_passive in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in bulk.wast 172:2

Caused by:
    expected error message containing "out of bounds memory access", found "no exported function init_passive in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
invoke failed in bulk.wast 173:2

Caused by:
    no exported function init_passive in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
invoke failed in bulk.wast 174:2

Caused by:
    no exported function drop_active in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 175:2

Caused by:
    no exported function init_active in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in bulk.wast 176:2

Caused by:
    expected error message containing "out of bounds memory access", found "no exported function init_active in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
invoke failed in bulk.wast 177:2

Caused by:
    no exported function init_active in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in bulk.wast 181:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4143[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
instantiate module failed in bulk.wast 196:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4143[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
instantiate module failed in bulk.wast 199:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in bulk.wast 219:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function init in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in bulk.wast 221:2

Caused by:
    expected error message containing "uninitialized element 2", found "no exported function call in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
invoke failed in bulk.wast 224:2

Caused by:
    no exported function init in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 225:2

Caused by:
    no exported function call in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 226:2

Caused by:
    no exported function call in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in bulk.wast 227:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function call in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
invoke failed in bulk.wast 230:2

Caused by:
    no exported function init in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
invoke failed in bulk.wast 233:2

Caused by:
    no exported function init in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
invoke failed in bulk.wast 234:2

Caused by:
    no exported function init in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in bulk.wast 237:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function init in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in bulk.wast 239:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function init in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in bulk.wast 244:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4243[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in bulk.wast 261:2

Caused by:
    no exported function init_passive in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
invoke failed in bulk.wast 262:2

Caused by:
    no exported function drop_passive in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
invoke failed in bulk.wast 263:2

Caused by:
    no exported function drop_passive in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 264:2

Caused by:
    no exported function init_passive in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in bulk.wast 265:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function init_passive in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
invoke failed in bulk.wast 266:2

Caused by:
    no exported function init_passive in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
invoke failed in bulk.wast 267:2

Caused by:
    no exported function drop_active in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 268:2

Caused by:
    no exported function init_active in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in bulk.wast 269:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function init_active in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
invoke failed in bulk.wast 270:2

Caused by:
    no exported function init_active in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in bulk.wast 274:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4243[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
instantiate module failed in bulk.wast 297:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4243[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
instantiate module failed in bulk.wast 300:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4248[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in bulk.wast 321:2

Caused by:
    no exported function call in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 322:2

Caused by:
    no exported function call in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 323:2

Caused by:
    no exported function call in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 328:2

Caused by:
    no exported function call in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 329:2

Caused by:
    no exported function call in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 330:2

Caused by:
    no exported function call in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 335:2

Caused by:
    no exported function call in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 336:2

Caused by:
    no exported function call in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in bulk.wast 337:2

Caused by:
    no exported function call in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in bulk.wast 348:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in bulk.wast 350:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```


## call.wast

**test pass: 89/91**

```
assert_exhaustion failed in call.wast 337:2

Caused by:
    expected error message containing "call stack exhausted", found "no exported function runaway in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_exhaustion failed in call.wast 338:2

Caused by:
    expected error message containing "call stack exhausted", found "no exported function mutual-runaway in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```


## call_indirect.wast

**test pass: 154/170**

```
assert_return failed in call_indirect.wast 497:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in call_indirect.wast 504:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in call_indirect.wast 505:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in call_indirect.wast 506:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in call_indirect.wast 511:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in call_indirect.wast 512:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in call_indirect.wast 513:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in call_indirect.wast 518:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in call_indirect.wast 519:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in call_indirect.wast 520:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in call_indirect.wast 525:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in call_indirect.wast 526:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in call_indirect.wast 527:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_exhaustion failed in call_indirect.wast 585:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_exhaustion failed in call_indirect.wast 586:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in call_indirect.wast 661:2

Caused by:
    expected error message containing "uninitialized element", found "trap with reason: indirect call type mismatch

    Location:
        testsuite/src/interpreter.rs:156:9"

Location:
    testsuite/src/interpreter.rs:96:13
```


## comments.wast

**test pass: 7/8**

```
assert_return failed in comments.wast 105:2

Caused by:
    expected value 2, found 1

Location:
    testsuite/src/interpreter.rs:470:17
```


## const.wast

**test pass: 778/778**


## conversions.wast

**test pass: 552/619**

```
assert_trap failed in conversions.wast 78:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 79:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 80:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 81:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 82:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 83:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 84:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 85:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 100:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 101:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 102:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 103:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 104:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 105:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 106:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 107:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 125:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 126:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 127:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 128:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 129:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 130:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 131:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 132:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 150:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 151:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 152:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 153:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 154:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 155:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 156:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 157:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 158:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 159:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 160:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 178:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 179:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 180:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 181:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 182:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 183:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 184:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 185:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 198:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 199:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 200:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 201:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 202:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 203:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 204:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 205:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 223:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 224:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 225:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 226:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 227:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 228:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 229:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 230:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 247:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 248:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 249:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 250:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 251:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 252:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 253:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in conversions.wast 254:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```


## custom.wast

**test pass: 11/11**


## data.wast

**test pass: 61/61**


## elem.wast

**test pass: 78/99**

```
instantiate module failed in elem.wast 4:2

Caused by:
    trap with reason: undefined element: out of bounds table access

Location:
    testsuite/src/interpreter.rs:44:24
```

```
instantiate module failed in elem.wast 80:2

Caused by:
    trap with reason: undefined element: out of bounds table access

Location:
    testsuite/src/interpreter.rs:44:24
```

```
instantiate module failed in elem.wast 153:2

Caused by:
    trap with reason: undefined element: out of bounds table access

Location:
    testsuite/src/interpreter.rs:44:24
```

```
instantiate module failed in elem.wast 342:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in elem.wast 350:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function init in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in elem.wast 352:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in elem.wast 360:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function init in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in elem.wast 593:2

Caused by:
    expected error message containing "uninitialized element", found "trap with reason: indirect call type mismatch

    Location:
        testsuite/src/interpreter.rs:156:9"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in elem.wast 654:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented: ref[0m
    Location: [35maot/src/wasm.rs[0m:[35m392[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in elem.wast 663:2

Caused by:
    no exported function m.get

Location:
    testsuite/src/interpreter.rs:112:32
```

```
assert_return failed in elem.wast 664:2

Caused by:
    no exported function m.get

Location:
    testsuite/src/interpreter.rs:112:32
```

```
assert_return failed in elem.wast 666:2

Caused by:
    no exported function m.set

Location:
    testsuite/src/interpreter.rs:112:32
```

```
assert_return failed in elem.wast 667:2

Caused by:
    no exported function m.set

Location:
    testsuite/src/interpreter.rs:112:32
```

```
assert_return failed in elem.wast 669:2

Caused by:
    no exported function m.get

Location:
    testsuite/src/interpreter.rs:112:32
```

```
assert_return failed in elem.wast 670:2

Caused by:
    no exported function m.get

Location:
    testsuite/src/interpreter.rs:112:32
```

```
instantiate module failed in elem.wast 672:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mcalled `Result::unwrap()` on an `Err` value: 
       0: [91monly funcref is supported[0m

    Location:
       [35maot/src/lib.rs[0m:[35m582[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.[0m
    Location: [35maot/src/main.rs[0m:[35m49[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in elem.wast 676:2

Caused by:
    no exported function m.get

Location:
    testsuite/src/interpreter.rs:112:32
```

```
assert_return failed in elem.wast 677:2

Caused by:
    no exported function m.get

Location:
    testsuite/src/interpreter.rs:112:32
```

```
instantiate module failed in elem.wast 681:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented: ref[0m
    Location: [35maot/src/lib.rs[0m:[35m563[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
instantiate module failed in elem.wast 690:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented: ref[0m
    Location: [35maot/src/wasm.rs[0m:[35m392[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in elem.wast 700:2

Caused by:
    no exported function call_imported_elem in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```


## endianness.wast

**test pass: 69/69**


## exports.wast

**test pass: 96/96**


## f32.wast

**test pass: 2240/2514**

```
assert_return failed in f32.wast 1621:2

Caused by:
    expected f32 value -0, found 0

Location:
    testsuite/src/interpreter.rs:559:17
```

```
assert_return failed in f32.wast 1651:2

Caused by:
    expected f32 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1652:2

Caused by:
    expected f32 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1653:2

Caused by:
    expected f32 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1654:2

Caused by:
    expected f32 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1655:2

Caused by:
    expected f32 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1656:2

Caused by:
    expected f32 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1657:2

Caused by:
    expected f32 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1658:2

Caused by:
    expected f32 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1691:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1692:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1693:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1694:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1695:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1696:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1697:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1698:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1731:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1732:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1733:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1734:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1735:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1736:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1737:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1738:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1771:2

Caused by:
    expected f32 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1772:2

Caused by:
    expected f32 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1773:2

Caused by:
    expected f32 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1774:2

Caused by:
    expected f32 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1775:2

Caused by:
    expected f32 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1776:2

Caused by:
    expected f32 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1777:2

Caused by:
    expected f32 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1778:2

Caused by:
    expected f32 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1811:2

Caused by:
    expected f32 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1812:2

Caused by:
    expected f32 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1813:2

Caused by:
    expected f32 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1814:2

Caused by:
    expected f32 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1815:2

Caused by:
    expected f32 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1816:2

Caused by:
    expected f32 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1817:2

Caused by:
    expected f32 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1818:2

Caused by:
    expected f32 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1851:2

Caused by:
    expected f32 canonical nan, found -6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1852:2

Caused by:
    expected f32 arithmetic nan, founc -6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1853:2

Caused by:
    expected f32 canonical nan, found -6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1854:2

Caused by:
    expected f32 arithmetic nan, founc -6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1855:2

Caused by:
    expected f32 canonical nan, found 6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1856:2

Caused by:
    expected f32 arithmetic nan, founc 6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1857:2

Caused by:
    expected f32 canonical nan, found 6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1858:2

Caused by:
    expected f32 arithmetic nan, founc 6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1891:2

Caused by:
    expected f32 canonical nan, found -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1892:2

Caused by:
    expected f32 arithmetic nan, founc -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1893:2

Caused by:
    expected f32 canonical nan, found -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1894:2

Caused by:
    expected f32 arithmetic nan, founc -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1895:2

Caused by:
    expected f32 canonical nan, found 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1896:2

Caused by:
    expected f32 arithmetic nan, founc 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1897:2

Caused by:
    expected f32 canonical nan, found 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1898:2

Caused by:
    expected f32 arithmetic nan, founc 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1931:2

Caused by:
    expected f32 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1932:2

Caused by:
    expected f32 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1933:2

Caused by:
    expected f32 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1934:2

Caused by:
    expected f32 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1935:2

Caused by:
    expected f32 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1936:2

Caused by:
    expected f32 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1937:2

Caused by:
    expected f32 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1938:2

Caused by:
    expected f32 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1939:2

Caused by:
    expected f32 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1940:2

Caused by:
    expected f32 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1941:2

Caused by:
    expected f32 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1942:2

Caused by:
    expected f32 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1943:2

Caused by:
    expected f32 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1944:2

Caused by:
    expected f32 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1945:2

Caused by:
    expected f32 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1946:2

Caused by:
    expected f32 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1947:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1948:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1949:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1950:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1951:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1952:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1953:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1954:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1955:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1956:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1957:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1958:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1959:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1960:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1961:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1962:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1963:2

Caused by:
    expected f32 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1964:2

Caused by:
    expected f32 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1965:2

Caused by:
    expected f32 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1966:2

Caused by:
    expected f32 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1967:2

Caused by:
    expected f32 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1968:2

Caused by:
    expected f32 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1969:2

Caused by:
    expected f32 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1970:2

Caused by:
    expected f32 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1971:2

Caused by:
    expected f32 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1972:2

Caused by:
    expected f32 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1973:2

Caused by:
    expected f32 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1974:2

Caused by:
    expected f32 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1975:2

Caused by:
    expected f32 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1976:2

Caused by:
    expected f32 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1977:2

Caused by:
    expected f32 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1978:2

Caused by:
    expected f32 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1979:2

Caused by:
    expected f32 canonical nan, found -6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1980:2

Caused by:
    expected f32 arithmetic nan, founc -6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1981:2

Caused by:
    expected f32 canonical nan, found 6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1982:2

Caused by:
    expected f32 arithmetic nan, founc 6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1983:2

Caused by:
    expected f32 canonical nan, found -6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1984:2

Caused by:
    expected f32 arithmetic nan, founc -6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1985:2

Caused by:
    expected f32 canonical nan, found 6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1986:2

Caused by:
    expected f32 arithmetic nan, founc 6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1987:2

Caused by:
    expected f32 canonical nan, found -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1988:2

Caused by:
    expected f32 arithmetic nan, founc -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1989:2

Caused by:
    expected f32 canonical nan, found 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1990:2

Caused by:
    expected f32 arithmetic nan, founc 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1991:2

Caused by:
    expected f32 canonical nan, found -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1992:2

Caused by:
    expected f32 arithmetic nan, founc -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1993:2

Caused by:
    expected f32 canonical nan, found 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1994:2

Caused by:
    expected f32 arithmetic nan, founc 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1995:2

Caused by:
    expected f32 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1996:2

Caused by:
    expected f32 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1997:2

Caused by:
    expected f32 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 1998:2

Caused by:
    expected f32 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 1999:2

Caused by:
    expected f32 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2000:2

Caused by:
    expected f32 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2001:2

Caused by:
    expected f32 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2002:2

Caused by:
    expected f32 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2005:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2006:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2009:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2010:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2013:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2014:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2017:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2018:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2020:2

Caused by:
    expected f32 value 0, found -0

Location:
    testsuite/src/interpreter.rs:559:17
```

```
assert_return failed in f32.wast 2051:2

Caused by:
    expected f32 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2052:2

Caused by:
    expected f32 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2053:2

Caused by:
    expected f32 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2054:2

Caused by:
    expected f32 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2055:2

Caused by:
    expected f32 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2056:2

Caused by:
    expected f32 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2057:2

Caused by:
    expected f32 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2058:2

Caused by:
    expected f32 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2091:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2092:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2093:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2094:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2095:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2096:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2097:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2098:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2131:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2132:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2133:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2134:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2135:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2136:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2137:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2138:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2171:2

Caused by:
    expected f32 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2172:2

Caused by:
    expected f32 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2173:2

Caused by:
    expected f32 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2174:2

Caused by:
    expected f32 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2175:2

Caused by:
    expected f32 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2176:2

Caused by:
    expected f32 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2177:2

Caused by:
    expected f32 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2178:2

Caused by:
    expected f32 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2211:2

Caused by:
    expected f32 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2212:2

Caused by:
    expected f32 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2213:2

Caused by:
    expected f32 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2214:2

Caused by:
    expected f32 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2215:2

Caused by:
    expected f32 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2216:2

Caused by:
    expected f32 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2217:2

Caused by:
    expected f32 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2218:2

Caused by:
    expected f32 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2251:2

Caused by:
    expected f32 canonical nan, found -6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2252:2

Caused by:
    expected f32 arithmetic nan, founc -6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2253:2

Caused by:
    expected f32 canonical nan, found -6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2254:2

Caused by:
    expected f32 arithmetic nan, founc -6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2255:2

Caused by:
    expected f32 canonical nan, found 6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2256:2

Caused by:
    expected f32 arithmetic nan, founc 6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2257:2

Caused by:
    expected f32 canonical nan, found 6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2258:2

Caused by:
    expected f32 arithmetic nan, founc 6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2291:2

Caused by:
    expected f32 canonical nan, found -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2292:2

Caused by:
    expected f32 arithmetic nan, founc -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2293:2

Caused by:
    expected f32 canonical nan, found -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2294:2

Caused by:
    expected f32 arithmetic nan, founc -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2295:2

Caused by:
    expected f32 canonical nan, found 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2296:2

Caused by:
    expected f32 arithmetic nan, founc 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2297:2

Caused by:
    expected f32 canonical nan, found 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2298:2

Caused by:
    expected f32 arithmetic nan, founc 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2331:2

Caused by:
    expected f32 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2332:2

Caused by:
    expected f32 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2333:2

Caused by:
    expected f32 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2334:2

Caused by:
    expected f32 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2335:2

Caused by:
    expected f32 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2336:2

Caused by:
    expected f32 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2337:2

Caused by:
    expected f32 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2338:2

Caused by:
    expected f32 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2339:2

Caused by:
    expected f32 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2340:2

Caused by:
    expected f32 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2341:2

Caused by:
    expected f32 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2342:2

Caused by:
    expected f32 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2343:2

Caused by:
    expected f32 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2344:2

Caused by:
    expected f32 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2345:2

Caused by:
    expected f32 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2346:2

Caused by:
    expected f32 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2347:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2348:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2349:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2350:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2351:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2352:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2353:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2354:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000000000001

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2355:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2356:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2357:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2358:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2359:2

Caused by:
    expected f32 canonical nan, found -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2360:2

Caused by:
    expected f32 arithmetic nan, founc -0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2361:2

Caused by:
    expected f32 canonical nan, found 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2362:2

Caused by:
    expected f32 arithmetic nan, founc 0.000000000000000000000000000000000000011754944

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2363:2

Caused by:
    expected f32 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2364:2

Caused by:
    expected f32 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2365:2

Caused by:
    expected f32 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2366:2

Caused by:
    expected f32 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2367:2

Caused by:
    expected f32 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2368:2

Caused by:
    expected f32 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2369:2

Caused by:
    expected f32 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2370:2

Caused by:
    expected f32 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2371:2

Caused by:
    expected f32 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2372:2

Caused by:
    expected f32 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2373:2

Caused by:
    expected f32 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2374:2

Caused by:
    expected f32 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2375:2

Caused by:
    expected f32 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2376:2

Caused by:
    expected f32 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2377:2

Caused by:
    expected f32 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2378:2

Caused by:
    expected f32 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2379:2

Caused by:
    expected f32 canonical nan, found -6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2380:2

Caused by:
    expected f32 arithmetic nan, founc -6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2381:2

Caused by:
    expected f32 canonical nan, found 6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2382:2

Caused by:
    expected f32 arithmetic nan, founc 6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2383:2

Caused by:
    expected f32 canonical nan, found -6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2384:2

Caused by:
    expected f32 arithmetic nan, founc -6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2385:2

Caused by:
    expected f32 canonical nan, found 6.2831855

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2386:2

Caused by:
    expected f32 arithmetic nan, founc 6.2831855

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2387:2

Caused by:
    expected f32 canonical nan, found -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2388:2

Caused by:
    expected f32 arithmetic nan, founc -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2389:2

Caused by:
    expected f32 canonical nan, found 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2390:2

Caused by:
    expected f32 arithmetic nan, founc 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2391:2

Caused by:
    expected f32 canonical nan, found -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2392:2

Caused by:
    expected f32 arithmetic nan, founc -340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2393:2

Caused by:
    expected f32 canonical nan, found 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2394:2

Caused by:
    expected f32 arithmetic nan, founc 340282350000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2395:2

Caused by:
    expected f32 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2396:2

Caused by:
    expected f32 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2397:2

Caused by:
    expected f32 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2398:2

Caused by:
    expected f32 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2399:2

Caused by:
    expected f32 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2400:2

Caused by:
    expected f32 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2401:2

Caused by:
    expected f32 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:546:17
```

```
assert_return failed in f32.wast 2402:2

Caused by:
    expected f32 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2405:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2406:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2409:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2410:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2413:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2414:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2417:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in f32.wast 2418:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```


## f32_bitwise.wast

**test pass: 364/364**


## f32_cmp.wast

**test pass: 2407/2407**


## f64.wast

**test pass: 2240/2514**

```
assert_return failed in f64.wast 1621:2

Caused by:
    expected f64 value -0, found 0

Location:
    testsuite/src/interpreter.rs:594:17
```

```
assert_return failed in f64.wast 1651:2

Caused by:
    expected f64 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1652:2

Caused by:
    expected f64 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1653:2

Caused by:
    expected f64 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1654:2

Caused by:
    expected f64 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1655:2

Caused by:
    expected f64 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1656:2

Caused by:
    expected f64 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1657:2

Caused by:
    expected f64 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1658:2

Caused by:
    expected f64 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1691:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1692:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1693:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1694:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1695:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1696:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1697:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1698:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1731:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1732:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1733:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1734:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1735:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1736:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1737:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1738:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1771:2

Caused by:
    expected f64 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1772:2

Caused by:
    expected f64 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1773:2

Caused by:
    expected f64 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1774:2

Caused by:
    expected f64 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1775:2

Caused by:
    expected f64 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1776:2

Caused by:
    expected f64 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1777:2

Caused by:
    expected f64 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1778:2

Caused by:
    expected f64 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1811:2

Caused by:
    expected f64 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1812:2

Caused by:
    expected f64 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1813:2

Caused by:
    expected f64 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1814:2

Caused by:
    expected f64 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1815:2

Caused by:
    expected f64 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1816:2

Caused by:
    expected f64 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1817:2

Caused by:
    expected f64 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1818:2

Caused by:
    expected f64 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1851:2

Caused by:
    expected f64 canonical nan, found -6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1852:2

Caused by:
    expected f64 arithmetic nan, founc -6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1853:2

Caused by:
    expected f64 canonical nan, found -6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1854:2

Caused by:
    expected f64 arithmetic nan, founc -6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1855:2

Caused by:
    expected f64 canonical nan, found 6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1856:2

Caused by:
    expected f64 arithmetic nan, founc 6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1857:2

Caused by:
    expected f64 canonical nan, found 6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1858:2

Caused by:
    expected f64 arithmetic nan, founc 6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1891:2

Caused by:
    expected f64 canonical nan, found -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1892:2

Caused by:
    expected f64 arithmetic nan, founc -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1893:2

Caused by:
    expected f64 canonical nan, found -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1894:2

Caused by:
    expected f64 arithmetic nan, founc -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1895:2

Caused by:
    expected f64 canonical nan, found 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1896:2

Caused by:
    expected f64 arithmetic nan, founc 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1897:2

Caused by:
    expected f64 canonical nan, found 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1898:2

Caused by:
    expected f64 arithmetic nan, founc 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1931:2

Caused by:
    expected f64 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1932:2

Caused by:
    expected f64 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1933:2

Caused by:
    expected f64 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1934:2

Caused by:
    expected f64 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1935:2

Caused by:
    expected f64 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1936:2

Caused by:
    expected f64 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1937:2

Caused by:
    expected f64 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1938:2

Caused by:
    expected f64 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1939:2

Caused by:
    expected f64 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1940:2

Caused by:
    expected f64 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1941:2

Caused by:
    expected f64 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1942:2

Caused by:
    expected f64 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1943:2

Caused by:
    expected f64 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1944:2

Caused by:
    expected f64 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1945:2

Caused by:
    expected f64 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1946:2

Caused by:
    expected f64 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1947:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1948:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1949:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1950:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1951:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1952:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1953:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1954:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1955:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1956:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1957:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1958:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1959:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1960:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1961:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1962:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1963:2

Caused by:
    expected f64 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1964:2

Caused by:
    expected f64 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1965:2

Caused by:
    expected f64 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1966:2

Caused by:
    expected f64 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1967:2

Caused by:
    expected f64 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1968:2

Caused by:
    expected f64 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1969:2

Caused by:
    expected f64 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1970:2

Caused by:
    expected f64 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1971:2

Caused by:
    expected f64 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1972:2

Caused by:
    expected f64 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1973:2

Caused by:
    expected f64 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1974:2

Caused by:
    expected f64 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1975:2

Caused by:
    expected f64 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1976:2

Caused by:
    expected f64 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1977:2

Caused by:
    expected f64 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1978:2

Caused by:
    expected f64 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1979:2

Caused by:
    expected f64 canonical nan, found -6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1980:2

Caused by:
    expected f64 arithmetic nan, founc -6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1981:2

Caused by:
    expected f64 canonical nan, found 6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1982:2

Caused by:
    expected f64 arithmetic nan, founc 6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1983:2

Caused by:
    expected f64 canonical nan, found -6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1984:2

Caused by:
    expected f64 arithmetic nan, founc -6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1985:2

Caused by:
    expected f64 canonical nan, found 6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1986:2

Caused by:
    expected f64 arithmetic nan, founc 6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1987:2

Caused by:
    expected f64 canonical nan, found -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1988:2

Caused by:
    expected f64 arithmetic nan, founc -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1989:2

Caused by:
    expected f64 canonical nan, found 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1990:2

Caused by:
    expected f64 arithmetic nan, founc 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1991:2

Caused by:
    expected f64 canonical nan, found -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1992:2

Caused by:
    expected f64 arithmetic nan, founc -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1993:2

Caused by:
    expected f64 canonical nan, found 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1994:2

Caused by:
    expected f64 arithmetic nan, founc 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1995:2

Caused by:
    expected f64 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1996:2

Caused by:
    expected f64 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1997:2

Caused by:
    expected f64 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 1998:2

Caused by:
    expected f64 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 1999:2

Caused by:
    expected f64 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2000:2

Caused by:
    expected f64 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2001:2

Caused by:
    expected f64 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2002:2

Caused by:
    expected f64 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2005:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2006:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2009:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2010:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2013:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2014:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2017:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2018:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2020:2

Caused by:
    expected f64 value 0, found -0

Location:
    testsuite/src/interpreter.rs:594:17
```

```
assert_return failed in f64.wast 2051:2

Caused by:
    expected f64 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2052:2

Caused by:
    expected f64 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2053:2

Caused by:
    expected f64 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2054:2

Caused by:
    expected f64 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2055:2

Caused by:
    expected f64 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2056:2

Caused by:
    expected f64 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2057:2

Caused by:
    expected f64 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2058:2

Caused by:
    expected f64 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2091:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2092:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2093:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2094:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2095:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2096:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2097:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2098:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2131:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2132:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2133:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2134:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2135:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2136:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2137:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2138:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2171:2

Caused by:
    expected f64 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2172:2

Caused by:
    expected f64 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2173:2

Caused by:
    expected f64 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2174:2

Caused by:
    expected f64 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2175:2

Caused by:
    expected f64 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2176:2

Caused by:
    expected f64 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2177:2

Caused by:
    expected f64 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2178:2

Caused by:
    expected f64 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2211:2

Caused by:
    expected f64 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2212:2

Caused by:
    expected f64 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2213:2

Caused by:
    expected f64 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2214:2

Caused by:
    expected f64 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2215:2

Caused by:
    expected f64 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2216:2

Caused by:
    expected f64 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2217:2

Caused by:
    expected f64 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2218:2

Caused by:
    expected f64 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2251:2

Caused by:
    expected f64 canonical nan, found -6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2252:2

Caused by:
    expected f64 arithmetic nan, founc -6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2253:2

Caused by:
    expected f64 canonical nan, found -6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2254:2

Caused by:
    expected f64 arithmetic nan, founc -6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2255:2

Caused by:
    expected f64 canonical nan, found 6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2256:2

Caused by:
    expected f64 arithmetic nan, founc 6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2257:2

Caused by:
    expected f64 canonical nan, found 6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2258:2

Caused by:
    expected f64 arithmetic nan, founc 6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2291:2

Caused by:
    expected f64 canonical nan, found -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2292:2

Caused by:
    expected f64 arithmetic nan, founc -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2293:2

Caused by:
    expected f64 canonical nan, found -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2294:2

Caused by:
    expected f64 arithmetic nan, founc -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2295:2

Caused by:
    expected f64 canonical nan, found 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2296:2

Caused by:
    expected f64 arithmetic nan, founc 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2297:2

Caused by:
    expected f64 canonical nan, found 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2298:2

Caused by:
    expected f64 arithmetic nan, founc 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2331:2

Caused by:
    expected f64 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2332:2

Caused by:
    expected f64 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2333:2

Caused by:
    expected f64 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2334:2

Caused by:
    expected f64 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2335:2

Caused by:
    expected f64 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2336:2

Caused by:
    expected f64 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2337:2

Caused by:
    expected f64 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2338:2

Caused by:
    expected f64 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2339:2

Caused by:
    expected f64 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2340:2

Caused by:
    expected f64 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2341:2

Caused by:
    expected f64 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2342:2

Caused by:
    expected f64 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2343:2

Caused by:
    expected f64 canonical nan, found -0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2344:2

Caused by:
    expected f64 arithmetic nan, founc -0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2345:2

Caused by:
    expected f64 canonical nan, found 0

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2346:2

Caused by:
    expected f64 arithmetic nan, founc 0

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2347:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2348:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2349:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2350:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2351:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2352:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2353:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2354:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000005

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2355:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2356:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2357:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2358:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2359:2

Caused by:
    expected f64 canonical nan, found -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2360:2

Caused by:
    expected f64 arithmetic nan, founc -0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2361:2

Caused by:
    expected f64 canonical nan, found 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2362:2

Caused by:
    expected f64 arithmetic nan, founc 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072014

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2363:2

Caused by:
    expected f64 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2364:2

Caused by:
    expected f64 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2365:2

Caused by:
    expected f64 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2366:2

Caused by:
    expected f64 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2367:2

Caused by:
    expected f64 canonical nan, found -0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2368:2

Caused by:
    expected f64 arithmetic nan, founc -0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2369:2

Caused by:
    expected f64 canonical nan, found 0.5

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2370:2

Caused by:
    expected f64 arithmetic nan, founc 0.5

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2371:2

Caused by:
    expected f64 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2372:2

Caused by:
    expected f64 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2373:2

Caused by:
    expected f64 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2374:2

Caused by:
    expected f64 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2375:2

Caused by:
    expected f64 canonical nan, found -1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2376:2

Caused by:
    expected f64 arithmetic nan, founc -1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2377:2

Caused by:
    expected f64 canonical nan, found 1

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2378:2

Caused by:
    expected f64 arithmetic nan, founc 1

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2379:2

Caused by:
    expected f64 canonical nan, found -6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2380:2

Caused by:
    expected f64 arithmetic nan, founc -6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2381:2

Caused by:
    expected f64 canonical nan, found 6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2382:2

Caused by:
    expected f64 arithmetic nan, founc 6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2383:2

Caused by:
    expected f64 canonical nan, found -6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2384:2

Caused by:
    expected f64 arithmetic nan, founc -6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2385:2

Caused by:
    expected f64 canonical nan, found 6.283185307179586

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2386:2

Caused by:
    expected f64 arithmetic nan, founc 6.283185307179586

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2387:2

Caused by:
    expected f64 canonical nan, found -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2388:2

Caused by:
    expected f64 arithmetic nan, founc -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2389:2

Caused by:
    expected f64 canonical nan, found 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2390:2

Caused by:
    expected f64 arithmetic nan, founc 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2391:2

Caused by:
    expected f64 canonical nan, found -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2392:2

Caused by:
    expected f64 arithmetic nan, founc -179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2393:2

Caused by:
    expected f64 canonical nan, found 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2394:2

Caused by:
    expected f64 arithmetic nan, founc 179769313486231570000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2395:2

Caused by:
    expected f64 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2396:2

Caused by:
    expected f64 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2397:2

Caused by:
    expected f64 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2398:2

Caused by:
    expected f64 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2399:2

Caused by:
    expected f64 canonical nan, found -inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2400:2

Caused by:
    expected f64 arithmetic nan, founc -inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2401:2

Caused by:
    expected f64 canonical nan, found inf

Location:
    testsuite/src/interpreter.rs:581:17
```

```
assert_return failed in f64.wast 2402:2

Caused by:
    expected f64 arithmetic nan, founc inf

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2405:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2406:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2409:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2410:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2413:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2414:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2417:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in f64.wast 2418:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```


## f64_bitwise.wast

**test pass: 364/364**


## f64_cmp.wast

**test pass: 2407/2407**


## fac.wast

**test pass: 7/8**

```
assert_exhaustion failed in fac.wast 109:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```


## float_exprs.wast

**test pass: 874/900**

```
assert_return failed in float_exprs.wast 75:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in float_exprs.wast 76:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in float_exprs.wast 106:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in float_exprs.wast 107:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in float_exprs.wast 136:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in float_exprs.wast 137:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in float_exprs.wast 148:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in float_exprs.wast 149:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in float_exprs.wast 160:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in float_exprs.wast 161:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in float_exprs.wast 172:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in float_exprs.wast 173:2

Caused by:
    expected f64 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:589:17
```

```
assert_return failed in float_exprs.wast 638:2

Caused by:
    expected f32 arithmetic nan, founc NaN

Location:
    testsuite/src/interpreter.rs:554:17
```

```
assert_return failed in float_exprs.wast 2349:2

Caused by:
    expected value 2143289344, found 2139095040

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in float_exprs.wast 2350:2

Caused by:
    expected value 2143289344, found 2139095040

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in float_exprs.wast 2351:2

Caused by:
    expected value 2143289344, found 2139095040

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in float_exprs.wast 2352:2

Caused by:
    expected value 2143289344, found 2139095040

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in float_exprs.wast 2353:2

Caused by:
    expected value 2143289344, found 2139095040

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in float_exprs.wast 2354:2

Caused by:
    expected value 2143289344, found 2139095040

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in float_exprs.wast 2355:2

Caused by:
    expected value 9221120237041090560, found 9218868437227405312

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in float_exprs.wast 2356:2

Caused by:
    expected value 9221120237041090560, found 9218868437227405312

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in float_exprs.wast 2357:2

Caused by:
    expected value 9221120237041090560, found 9218868437227405312

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in float_exprs.wast 2358:2

Caused by:
    expected value 9221120237041090560, found 9218868437227405312

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in float_exprs.wast 2359:2

Caused by:
    expected value 9221120237041090560, found 9218868437227405312

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in float_exprs.wast 2360:2

Caused by:
    expected value 9221120237041090560, found 9218868437227405312

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in float_exprs.wast 2361:2

Caused by:
    expected value 2143289344, found 2139095040

Location:
    testsuite/src/interpreter.rs:470:17
```


## float_literals.wast

**test pass: 159/163**

```
assert_return failed in float_literals.wast 109:2

Caused by:
    expected value 2141192192, found 2145386496

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in float_literals.wast 111:2

Caused by:
    expected value 2139169605, found 2143363909

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in float_literals.wast 112:2

Caused by:
    expected value 2142257232, found 2146451536

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in float_literals.wast 113:2

Caused by:
    expected value -5587746, found -1393442

Location:
    testsuite/src/interpreter.rs:470:17
```


## float_memory.wast

**test pass: 86/90**

```
assert_return failed in float_memory.wast 21:2

Caused by:
    expected value 2141192192, found 2145386496

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in float_memory.wast 22:2

Caused by:
    expected f32 value NaN, found NaN

Location:
    testsuite/src/interpreter.rs:559:17
```

```
assert_return failed in float_memory.wast 73:2

Caused by:
    expected value 2141192192, found 2145386496

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in float_memory.wast 74:2

Caused by:
    expected f32 value NaN, found NaN

Location:
    testsuite/src/interpreter.rs:559:17
```


## float_misc.wast

**test pass: 441/441**


## forward.wast

**test pass: 5/5**


## func.wast

**test pass: 171/172**

```
assert_return failed in func.wast 553:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```


i32:Some(83)
## func_ptrs.wast

**test pass: 29/36**

```
assert_return failed in func_ptrs.wast 74:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in func_ptrs.wast 75:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in func_ptrs.wast 82:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in func_ptrs.wast 83:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in func_ptrs.wast 84:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in func_ptrs.wast 87:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```

```
assert_return failed in func_ptrs.wast 88:2

Caused by:
    trap with reason: indirect call type mismatch

Location:
    testsuite/src/interpreter.rs:156:9
```


## global.wast

**test pass: 104/110**

```
assert_return failed in global.wast 198:2

Caused by:
    no exported function get-r in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in global.wast 199:2

Caused by:
    no exported function get-mr in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in global.wast 202:2

Caused by:
    no exported function get-z1 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in global.wast 203:2

Caused by:
    no exported function get-z2 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in global.wast 223:2

Caused by:
    no exported function set-mr in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in global.wast 229:2

Caused by:
    no exported function get-mr in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```


## i32.wast

**test pass: 450/460**

```
assert_return failed in i32.wast 231:2

Caused by:
    expected value -2147483648, found 2

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in i32.wast 235:2

Caused by:
    expected value 2139121152, found -33449983

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in i32.wast 236:2

Caused by:
    expected value 32768, found 8388608

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in i32.wast 237:2

Caused by:
    expected value 495324823, found 406477942

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in i32.wast 238:2

Caused by:
    expected value 1024, found 1048576

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in i32.wast 239:2

Caused by:
    expected value 495324823, found 406477942

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in i32.wast 240:2

Caused by:
    expected value -419711787, found 1469837011

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in i32.wast 241:2

Caused by:
    expected value -419711787, found 1469837011

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in i32.wast 242:2

Caused by:
    expected value 2, found -2147483648

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in i32.wast 243:2

Caused by:
    expected value 1, found 1073741824

Location:
    testsuite/src/interpreter.rs:470:17
```


## i64.wast

**test pass: 406/416**

```
assert_return failed in i64.wast 232:2

Caused by:
    expected value -9223372036854775808, found 2

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in i64.wast 236:2

Caused by:
    expected value 6189859291661550951, found 6312693092936652189

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in i64.wast 237:2

Caused by:
    expected value 1143914305582792704, found -2305842950157893617

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in i64.wast 238:2

Caused by:
    expected value 7534987797011123550, found 87109505680009935

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in i64.wast 239:2

Caused by:
    expected value 6314687271590101305, found 6190357836324913230

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in i64.wast 240:2

Caused by:
    expected value 7534987797011123550, found 87109505680009935

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in i64.wast 241:2

Caused by:
    expected value -7735078922541506965, found -3530481836149793302

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in i64.wast 242:2

Caused by:
    expected value 6314687271590101305, found 6190357836324913230

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in i64.wast 243:2

Caused by:
    expected value 2, found -9223372036854775808

Location:
    testsuite/src/interpreter.rs:483:17
```

```
assert_return failed in i64.wast 244:2

Caused by:
    expected value 1, found 4611686018427387904

Location:
    testsuite/src/interpreter.rs:483:17
```


## if.wast

**test pass: 241/241**


i32:Some(13)
i32:Some(14) f32:Some(42.0)
i32:Some(13)
i32:Some(13)
f32:Some(13.0)
i32:Some(13)
i64:Some(24)
f64:Some(25.0) f64:Some(53.0)
i64:Some(24)
f64:Some(24.0)
f64:Some(24.0)
f64:Some(24.0)
i32:Some(13)
## imports.wast

**test pass: 158/180**

```
assert_unlinkable failed in imports.wast 124:2

Caused by:
    expected error message containing "unknown import", found "incompatible import type

    Location:
        testsuite/src/interpreter.rs:44:24"

Location:
    testsuite/src/interpreter.rs:75:13
```

```
assert_unlinkable failed in imports.wast 128:2

Caused by:
    expected error message containing "unknown import", found "incompatible import type

    Location:
        testsuite/src/interpreter.rs:44:24"

Location:
    testsuite/src/interpreter.rs:75:13
```

```
assert_unlinkable failed in imports.wast 252:2

Caused by:
    expected error message containing "unknown import", found "incompatible import type

    Location:
        testsuite/src/interpreter.rs:44:24"

Location:
    testsuite/src/interpreter.rs:75:13
```

```
assert_unlinkable failed in imports.wast 256:2

Caused by:
    expected error message containing "unknown import", found "incompatible import type

    Location:
        testsuite/src/interpreter.rs:44:24"

Location:
    testsuite/src/interpreter.rs:75:13
```

```
assert_unlinkable failed in imports.wast 273:2

Caused by:
    expected module to fail to link

Location:
    testsuite/src/interpreter.rs:70:22
```

```
assert_unlinkable failed in imports.wast 289:2

Caused by:
    expected module to fail to link

Location:
    testsuite/src/interpreter.rs:70:22
```

```
assert_unlinkable failed in imports.wast 305:2

Caused by:
    expected module to fail to link

Location:
    testsuite/src/interpreter.rs:70:22
```

```
assert_trap failed in imports.wast 350:2

Caused by:
    expected error message containing "uninitialized element", found "trap with reason: indirect call type mismatch

    Location:
        testsuite/src/interpreter.rs:156:9"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in imports.wast 353:2

Caused by:
    expected error message containing "uninitialized element", found "trap with reason: indirect call type mismatch

    Location:
        testsuite/src/interpreter.rs:156:9"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in imports.wast 369:2

Caused by:
    expected error message containing "uninitialized element", found "trap with reason: indirect call type mismatch

    Location:
        testsuite/src/interpreter.rs:156:9"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in imports.wast 372:2

Caused by:
    expected error message containing "uninitialized element", found "trap with reason: indirect call type mismatch

    Location:
        testsuite/src/interpreter.rs:156:9"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_unlinkable failed in imports.wast 404:2

Caused by:
    expected error message containing "unknown import", found "incompatible import type

    Location:
        testsuite/src/interpreter.rs:44:24"

Location:
    testsuite/src/interpreter.rs:75:13
```

```
assert_unlinkable failed in imports.wast 408:2

Caused by:
    expected error message containing "unknown import", found "incompatible import type

    Location:
        testsuite/src/interpreter.rs:44:24"

Location:
    testsuite/src/interpreter.rs:75:13
```

```
assert_unlinkable failed in imports.wast 505:2

Caused by:
    expected error message containing "unknown import", found "incompatible import type

    Location:
        testsuite/src/interpreter.rs:44:24"

Location:
    testsuite/src/interpreter.rs:75:13
```

```
assert_unlinkable failed in imports.wast 509:2

Caused by:
    expected error message containing "unknown import", found "incompatible import type

    Location:
        testsuite/src/interpreter.rs:44:24"

Location:
    testsuite/src/interpreter.rs:75:13
```

```
assert_return failed in imports.wast 572:2

Caused by:
    expected value -1, found 2

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in imports.wast 573:2

Caused by:
    expected value 2, found 3

Location:
    testsuite/src/interpreter.rs:470:17
```

```
instantiate module failed in imports.wast 581:2

Caused by:
    incompatible import type

Location:
    testsuite/src/interpreter.rs:44:24
```

```
assert_return failed in imports.wast 587:2

Caused by:
    no exported function Mgim1.grow

Location:
    testsuite/src/interpreter.rs:112:32
```

```
instantiate module failed in imports.wast 588:2

Caused by:
    incompatible import type

Location:
    testsuite/src/interpreter.rs:44:24
```

```
assert_return failed in imports.wast 593:2

Caused by:
    no exported function Mgim2.size

Location:
    testsuite/src/interpreter.rs:112:32
```

```
assert_unlinkable failed in imports.wast 671:2

Caused by:
    expected error message containing "unknown import", found "incompatible import type

    Location:
        testsuite/src/interpreter.rs:44:24"

Location:
    testsuite/src/interpreter.rs:75:13
```


## inline-module.wast

**test pass: 1/1**


## int_exprs.wast

**test pass: 96/108**

```
assert_trap failed in int_exprs.wast 113:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in int_exprs.wast 114:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in int_exprs.wast 115:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in int_exprs.wast 116:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in int_exprs.wast 132:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in int_exprs.wast 133:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in int_exprs.wast 134:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in int_exprs.wast 135:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in int_exprs.wast 196:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in int_exprs.wast 197:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in int_exprs.wast 198:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in int_exprs.wast 199:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```


## int_literals.wast

**test pass: 51/51**


## labels.wast

**test pass: 28/29**

```
assert_return failed in labels.wast 313:2

Caused by:
    no exported function br in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```


## left-to-right.wast

**test pass: 96/96**


## load.wast

**test pass: 97/97**


## local_get.wast

**test pass: 36/36**


## local_set.wast

**test pass: 53/53**


## local_tee.wast

**test pass: 96/97**

```
assert_return failed in local_tee.wast 338:2

Caused by:
    expected f32 value NaN, found NaN

Location:
    testsuite/src/interpreter.rs:559:17
```


## loop.wast

**test pass: 120/120**


## memory.wast

**test pass: 79/79**


## memory_copy.wast

**test pass: 4447/4450**

```
assert_trap failed in memory_copy.wast 4873:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in memory_copy.wast 4885:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in memory_copy.wast 4897:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```


## memory_fill.wast

**test pass: 99/100**

```
assert_trap failed in memory_fill.wast 118:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```


## memory_grow.wast

**test pass: 96/96**


## memory_init.wast

**test pass: 177/240**

```
instantiate module failed in memory_init.wast 50:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in memory_init.wast 70:2

Caused by:
    expected value 2, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 71:2

Caused by:
    expected value 7, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 72:2

Caused by:
    expected value 1, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 73:2

Caused by:
    expected value 8, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
instantiate module failed in memory_init.wast 94:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in memory_init.wast 122:2

Caused by:
    expected value 9, found 3

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 123:2

Caused by:
    expected value 2, found 6

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 124:2

Caused by:
    expected value 7, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
instantiate module failed in memory_init.wast 138:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in memory_init.wast 166:2

Caused by:
    expected value 2, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 167:2

Caused by:
    expected value 7, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 168:2

Caused by:
    expected value 1, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 169:2

Caused by:
    expected value 8, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 172:2

Caused by:
    expected value 0, found 5

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 173:2

Caused by:
    expected value 7, found 2

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 174:2

Caused by:
    expected value 5, found 3

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 175:2

Caused by:
    expected value 2, found 6

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 176:2

Caused by:
    expected value 7, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 178:2

Caused by:
    expected value 9, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 180:2

Caused by:
    expected value 7, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 182:2

Caused by:
    expected value 8, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
assert_return failed in memory_init.wast 183:2

Caused by:
    expected value 8, found 0

Location:
    testsuite/src/interpreter.rs:470:17
```

```
instantiate module failed in memory_init.wast 203:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4143[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
instantiate module failed in memory_init.wast 211:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4143[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in memory_init.wast 217:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
instantiate module failed in memory_init.wast 219:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in memory_init.wast 224:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
instantiate module failed in memory_init.wast 240:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
instantiate module failed in memory_init.wast 248:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in memory_init.wast 253:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
instantiate module failed in memory_init.wast 255:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in memory_init.wast 260:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
instantiate module failed in memory_init.wast 262:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in memory_init.wast 267:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
instantiate module failed in memory_init.wast 269:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in memory_init.wast 274:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
instantiate module failed in memory_init.wast 276:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
instantiate module failed in memory_init.wast 283:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in memory_init.wast 288:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
instantiate module failed in memory_init.wast 290:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
instantiate module failed in memory_init.wast 297:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
instantiate module failed in memory_init.wast 304:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in memory_init.wast 309:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
instantiate module failed in memory_init.wast 815:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in memory_init.wast 833:2

Caused by:
    expected error message containing "out of bounds memory access", found "no exported function run in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in memory_init.wast 836:2

Caused by:
    no exported function checkRange in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in memory_init.wast 838:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in memory_init.wast 856:2

Caused by:
    expected error message containing "out of bounds memory access", found "no exported function run in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in memory_init.wast 859:2

Caused by:
    no exported function checkRange in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in memory_init.wast 861:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in memory_init.wast 879:2

Caused by:
    expected error message containing "out of bounds memory access", found "no exported function run in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in memory_init.wast 882:2

Caused by:
    no exported function checkRange in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in memory_init.wast 884:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in memory_init.wast 902:2

Caused by:
    expected error message containing "out of bounds memory access", found "no exported function run in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in memory_init.wast 905:2

Caused by:
    no exported function checkRange in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in memory_init.wast 907:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in memory_init.wast 925:2

Caused by:
    expected error message containing "out of bounds memory access", found "no exported function run in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in memory_init.wast 928:2

Caused by:
    no exported function checkRange in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in memory_init.wast 930:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in memory_init.wast 948:2

Caused by:
    expected error message containing "out of bounds memory access", found "no exported function run in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in memory_init.wast 951:2

Caused by:
    no exported function checkRange in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in memory_init.wast 954:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4138[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```


## memory_redundancy.wast

**test pass: 8/8**


## memory_size.wast

**test pass: 42/42**


## memory_trap.wast

**test pass: 182/182**


i32:Some(42)
i32:Some(123)
## names.wast

**test pass: 486/486**


## nop.wast

**test pass: 88/88**


## obsolete-keywords.wast

**test pass: 11/11**


## ref_func.wast

**test pass: 5/17**

```
instantiate module failed in ref_func.wast 6:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented: ref[0m
    Location: [35maot/src/lib.rs[0m:[35m563[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in ref_func.wast 56:2

Caused by:
    no exported function is_null-f in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_func.wast 57:2

Caused by:
    no exported function is_null-g in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_func.wast 58:2

Caused by:
    no exported function is_null-v in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_func.wast 60:2

Caused by:
    no exported function call-f in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_func.wast 61:2

Caused by:
    no exported function call-g in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_func.wast 62:2

Caused by:
    no exported function call-v in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
invoke failed in ref_func.wast 63:2

Caused by:
    no exported function set-g in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_func.wast 64:2

Caused by:
    no exported function call-v in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
invoke failed in ref_func.wast 65:2

Caused by:
    no exported function set-f in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_func.wast 66:2

Caused by:
    no exported function call-v in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in ref_func.wast 80:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented: ref[0m
    Location: [35maot/src/lib.rs[0m:[35m563[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```


## ref_is_null.wast

**test pass: 2/16**

```
instantiate module failed in ref_is_null.wast 1:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented: ref[0m
    Location: [35maot/src/wasm.rs[0m:[35m392[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in ref_is_null.wast 30:2

Caused by:
    no exported function funcref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_is_null.wast 31:2

Caused by:
    no exported function externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_is_null.wast 33:2

Caused by:
    no exported function externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
invoke failed in ref_is_null.wast 35:2

Caused by:
    no exported function init in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_is_null.wast 37:2

Caused by:
    no exported function funcref-elem in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_is_null.wast 38:2

Caused by:
    no exported function externref-elem in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_is_null.wast 40:2

Caused by:
    no exported function funcref-elem in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_is_null.wast 41:2

Caused by:
    no exported function externref-elem in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
invoke failed in ref_is_null.wast 43:2

Caused by:
    no exported function deinit in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_is_null.wast 45:2

Caused by:
    no exported function funcref-elem in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_is_null.wast 46:2

Caused by:
    no exported function externref-elem in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_is_null.wast 48:2

Caused by:
    no exported function funcref-elem in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_is_null.wast 49:2

Caused by:
    no exported function externref-elem in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```


## ref_null.wast

**test pass: 0/3**

```
instantiate module failed in ref_null.wast 1:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented: ref[0m
    Location: [35maot/src/wasm.rs[0m:[35m392[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in ref_null.wast 9:2

Caused by:
    no exported function externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in ref_null.wast 10:2

Caused by:
    no exported function funcref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```


## return.wast

**test pass: 84/84**


## select.wast

**test pass: 144/148**

```
assert_return failed in select.wast 215:2

Caused by:
    no exported function select-funcref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in select.wast 216:2

Caused by:
    no exported function select-externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in select.wast 222:2

Caused by:
    no exported function select-externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in select.wast 223:2

Caused by:
    no exported function select-externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```


## stack.wast

**test pass: 7/7**


i32:Some(1)
i32:Some(2)
## start.wast

**test pass: 20/20**


## store.wast

**test pass: 68/68**


## switch.wast

**test pass: 28/28**


## table-sub.wast

**test pass: 2/2**


## table.wast

**test pass: 19/19**


## table_fill.wast

**test pass: 9/45**

```
instantiate module failed in table_fill.wast 1:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented: ref[0m
    Location: [35maot/src/wasm.rs[0m:[35m392[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in table_fill.wast 17:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 18:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 19:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 20:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 21:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 23:2

Caused by:
    no exported function fill in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 24:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 25:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 26:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 27:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 28:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 30:2

Caused by:
    no exported function fill in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 31:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 32:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 33:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 34:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 36:2

Caused by:
    no exported function fill in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 37:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 38:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 39:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 41:2

Caused by:
    no exported function fill in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 42:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 43:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 44:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 46:2

Caused by:
    no exported function fill-abbrev in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 47:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 48:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 50:2

Caused by:
    no exported function fill in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 51:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_fill.wast 53:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function fill in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_fill.wast 57:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 58:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_fill.wast 59:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_fill.wast 61:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function fill in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_fill.wast 66:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function fill in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```


## table_get.wast

**test pass: 5/16**

```
instantiate module failed in table_get.wast 1:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented: ref[0m
    Location: [35maot/src/wasm.rs[0m:[35m392[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_get.wast 24:2

Caused by:
    no exported function init in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_get.wast 26:2

Caused by:
    no exported function get-externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_get.wast 27:2

Caused by:
    no exported function get-externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_get.wast 29:2

Caused by:
    no exported function get-funcref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_get.wast 30:2

Caused by:
    no exported function is_null-funcref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_get.wast 31:2

Caused by:
    no exported function is_null-funcref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_get.wast 33:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function get-externref in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_get.wast 34:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function get-funcref in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_get.wast 35:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function get-externref in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_get.wast 36:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function get-funcref in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```


## table_grow.wast

**test pass: 7/50**

```
instantiate module failed in table_grow.wast 1:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented: ref[0m
    Location: [35maot/src/wasm.rs[0m:[35m392[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in table_grow.wast 16:2

Caused by:
    no exported function size in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_grow.wast 17:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function set in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_grow.wast 18:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function get in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_grow.wast 20:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 21:2

Caused by:
    no exported function size in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 22:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 23:2

Caused by:
    no exported function set in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 24:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_grow.wast 25:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function set in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_grow.wast 26:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function get in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_grow.wast 28:2

Caused by:
    no exported function grow-abbrev in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 29:2

Caused by:
    no exported function size in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 30:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 31:2

Caused by:
    no exported function set in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 32:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 33:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 34:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 35:2

Caused by:
    no exported function set in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 36:2

Caused by:
    no exported function get in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_grow.wast 37:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function set in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_grow.wast 38:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function get in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_grow.wast 42:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented: ref[0m
    Location: [35maot/src/lib.rs[0m:[35m2565[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in table_grow.wast 50:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in table_grow.wast 53:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mcalled `Result::unwrap()` on an `Err` value: 
       0: [91monly funcref is supported[0m

    Location:
       [35maot/src/lib.rs[0m:[35m600[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.[0m
    Location: [35maot/src/main.rs[0m:[35m49[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in table_grow.wast 60:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 61:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 62:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 63:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 64:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in table_grow.wast 67:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mcalled `Result::unwrap()` on an `Err` value: 
       0: [91monly funcref is supported[0m

    Location:
       [35maot/src/lib.rs[0m:[35m600[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.[0m
    Location: [35maot/src/main.rs[0m:[35m49[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in table_grow.wast 74:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 75:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 76:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 77:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 78:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 79:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 80:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 81:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in table_grow.wast 84:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented: ref[0m
    Location: [35maot/src/wasm.rs[0m:[35m392[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in table_grow.wast 106:2

Caused by:
    no exported function check-table-null in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 107:2

Caused by:
    no exported function grow in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_grow.wast 108:2

Caused by:
    no exported function check-table-null in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```


## table_init.wast

**test pass: 69/780**

```
instantiate module failed in table_init.wast 15:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 41:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 42:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 43:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 44:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 45:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 46:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 47:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 48:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 49:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 50:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 51:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 52:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 53:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 54:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 55:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 56:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 57:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 58:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 59:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 60:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 61:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 62:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 63:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 64:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 65:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 66:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 67:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 68:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 69:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 70:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 71:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 73:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 99:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 100:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 101:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 102:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 103:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 104:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 105:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 106:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 107:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 108:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 109:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 110:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 111:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 112:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 113:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 114:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 115:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 116:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 117:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 118:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 119:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 120:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 121:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 122:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 123:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 124:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 125:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 126:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 127:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 128:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 129:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 131:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 165:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 166:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 167:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 168:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 169:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 170:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 171:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 172:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 173:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 174:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 175:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 176:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 177:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 178:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 179:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 180:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 181:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 182:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 183:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 184:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 185:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 186:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 187:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 188:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 189:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 190:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 191:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 192:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 193:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 194:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 195:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 197:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 223:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 224:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 225:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 226:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 227:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 228:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 229:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 230:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 231:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 232:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 233:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 234:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 235:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 236:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 237:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 238:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 239:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 240:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 241:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 242:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 243:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 244:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 245:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 246:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 247:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 248:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 249:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 250:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 251:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 252:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 253:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 255:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 281:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 282:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 283:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 284:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 285:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 286:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 287:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 288:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 289:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 290:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 291:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 292:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 293:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 294:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 295:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 296:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 297:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 298:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 299:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 300:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 301:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 302:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 303:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 304:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 305:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 306:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 307:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 308:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 309:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 310:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 311:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 313:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 347:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 348:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 349:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 350:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 351:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 352:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 353:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 354:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 355:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 356:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 357:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 358:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 359:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 360:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 361:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 362:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 363:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 364:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 365:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 366:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 367:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 368:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 369:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 370:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_return failed in table_init.wast 371:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_init.wast 372:2

Caused by:
    no exported function check in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_init.wast 373:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 374:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 375:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 376:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 377:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function check in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 407:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4243[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 429:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in table_init.wast 431:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 453:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 455:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 477:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in table_init.wast 479:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4243[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 501:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in table_init.wast 503:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4243[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 525:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 527:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 549:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 551:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 573:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 575:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 597:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 599:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 621:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in table_init.wast 623:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 645:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 647:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 669:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in table_init.wast 671:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 693:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 695:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 717:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in table_init.wast 719:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 741:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 743:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 765:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 767:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 789:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in table_init.wast 791:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 813:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 815:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 837:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in table_init.wast 839:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 861:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 863:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
invoke failed in table_init.wast 885:2

Caused by:
    no exported function test in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
instantiate module failed in table_init.wast 887:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 909:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 1478:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 1506:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function run in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1507:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1508:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1509:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1510:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1511:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1512:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1513:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1514:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1515:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1516:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1517:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1518:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1519:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1520:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1521:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1522:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1523:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1524:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1525:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1526:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1527:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1528:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1529:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1530:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1531:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1532:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1533:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1534:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1535:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1536:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1537:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1538:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 1540:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 1568:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function run in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1569:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1570:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1571:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1572:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1573:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1574:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1575:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1576:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1577:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1578:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1579:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1580:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1581:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1582:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1583:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1584:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1585:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1586:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1587:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1588:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1589:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1590:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1591:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1592:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1593:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1594:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1595:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1596:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1597:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1598:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1599:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1600:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 1602:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 1630:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function run in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1631:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1632:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1633:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1634:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1635:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1636:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1637:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1638:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1639:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1640:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1641:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1642:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1643:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1644:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1645:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1646:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1647:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1648:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1649:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1650:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1651:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1652:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1653:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1654:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1655:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1656:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1657:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1658:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1659:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1660:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1661:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1662:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1663:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1664:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1665:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1666:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1667:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1668:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1669:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1670:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1671:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1672:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1673:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1674:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1675:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1676:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1677:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1678:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1679:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1680:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1681:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1682:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1683:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1684:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1685:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1686:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1687:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1688:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1689:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1690:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1691:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1692:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1693:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1694:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1695:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1696:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1697:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1698:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1699:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1700:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1701:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1702:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1703:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1704:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1705:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1706:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1707:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1708:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1709:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1710:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1711:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1712:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1713:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1714:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1715:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1716:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1717:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1718:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1719:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1720:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1721:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1722:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1723:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1724:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1725:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1726:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1727:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1728:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1729:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1730:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1731:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1732:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1733:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1734:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1735:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1736:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1737:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1738:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1739:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1740:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1741:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1742:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1743:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1744:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1745:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1746:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1747:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1748:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1749:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1750:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1751:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1752:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1753:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1754:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1755:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1756:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1757:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1758:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1759:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1760:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1761:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1762:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1763:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1764:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1765:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1766:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1767:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1768:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1769:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1770:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1771:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1772:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1773:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1774:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1775:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1776:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1777:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1778:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1779:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1780:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1781:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1782:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1783:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1784:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1785:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1786:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1787:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1788:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1789:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1790:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 1792:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 1820:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function run in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1821:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1822:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1823:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1824:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1825:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1826:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1827:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1828:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1829:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1830:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1831:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1832:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1833:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1834:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1835:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1836:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1837:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1838:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1839:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1840:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1841:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1842:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1843:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1844:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1845:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1846:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1847:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1848:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1849:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1850:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1851:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1852:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1853:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1854:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1855:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1856:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1857:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1858:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1859:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1860:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1861:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1862:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1863:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1864:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1865:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1866:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1867:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1868:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1869:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1870:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1871:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1872:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1873:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1874:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1875:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1876:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1877:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1878:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1879:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1880:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1881:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1882:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1883:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1884:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1885:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1886:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1887:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1888:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1889:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1890:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1891:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1892:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1893:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1894:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1895:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1896:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1897:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1898:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1899:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1900:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1901:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1902:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1903:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1904:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1905:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1906:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1907:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1908:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1909:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1910:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1911:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1912:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1913:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1914:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1915:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1916:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1917:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1918:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1919:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1920:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1921:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1922:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1923:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1924:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1925:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1926:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1927:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1928:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1929:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1930:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1931:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1932:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1933:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1934:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1935:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1936:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1937:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1938:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1939:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1940:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1941:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1942:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1943:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1944:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1945:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1946:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1947:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1948:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1949:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1950:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1951:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1952:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1953:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1954:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1955:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1956:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1957:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1958:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1959:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1960:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1961:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1962:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1963:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1964:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1965:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1966:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1967:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1968:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1969:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1970:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1971:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1972:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1973:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1974:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1975:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1976:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1977:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1978:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1979:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 1980:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 1982:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 2010:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function run in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2011:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2012:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2013:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2014:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2015:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2016:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2017:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2018:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2019:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2020:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2021:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2022:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2023:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2024:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2025:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2026:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2027:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2028:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2029:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2030:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2031:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2032:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2033:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2034:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2035:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2036:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2037:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2038:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2039:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2040:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2041:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2042:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2043:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2044:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2045:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2046:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2047:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2048:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2049:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2050:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2051:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2052:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2053:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2054:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2055:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2056:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2057:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2058:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2059:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2060:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2061:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2062:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2063:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2064:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2065:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2066:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2067:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2068:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2069:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2070:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2071:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2072:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2073:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2074:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 2076:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_trap failed in table_init.wast 2104:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function run in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2105:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2106:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2107:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2108:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2109:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2110:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2111:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2112:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2113:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2114:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2115:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2116:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2117:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2118:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2119:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_init.wast 2120:2

Caused by:
    expected error message containing "uninitialized element", found "no exported function test in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
instantiate module failed in table_init.wast 2122:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented[0m
    Location: [35maot/src/lib.rs[0m:[35m4238[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```


## table_set.wast

**test pass: 7/26**

```
instantiate module failed in table_set.wast 1:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mnot yet implemented: ref[0m
    Location: [35maot/src/wasm.rs[0m:[35m392[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in table_set.wast 29:2

Caused by:
    no exported function get-externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_set.wast 30:2

Caused by:
    no exported function set-externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_set.wast 31:2

Caused by:
    no exported function get-externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_set.wast 32:2

Caused by:
    no exported function set-externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_set.wast 33:2

Caused by:
    no exported function get-externref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_set.wast 35:2

Caused by:
    no exported function get-funcref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_set.wast 36:2

Caused by:
    no exported function set-funcref-from in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_set.wast 37:2

Caused by:
    no exported function is_null-funcref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_set.wast 38:2

Caused by:
    no exported function set-funcref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_set.wast 39:2

Caused by:
    no exported function get-funcref in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_trap failed in table_set.wast 41:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function set-externref in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_set.wast 42:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function set-funcref in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_set.wast 43:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function set-externref in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_set.wast 44:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function set-funcref in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_set.wast 46:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function set-externref in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_set.wast 47:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function set-funcref-from in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_set.wast 48:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function set-externref in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```

```
assert_trap failed in table_set.wast 49:2

Caused by:
    expected error message containing "out of bounds table access", found "no exported function set-funcref-from in previous defined module

    Location:
        testsuite/src/interpreter.rs:115:21"

Location:
    testsuite/src/interpreter.rs:96:13
```


## table_size.wast

**test pass: 2/39**

```
instantiate module failed in table_size.wast 1:2

Caused by:
    Compile using external aot compiler failed: [31mThe application panicked (crashed).[0m
    Message:  [36mcalled `Result::unwrap()` on an `Err` value: 
       0: [91monly funcref is supported[0m

    Location:
       [35maot/src/lib.rs[0m:[35m600[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.[0m
    Location: [35maot/src/main.rs[0m:[35m49[0m

    Backtrace omitted. Run with RUST_BACKTRACE=1 environment variable to display it.
    Run with RUST_BACKTRACE=full to include source snippets.


Location:
    testsuite/src/interpreter.rs:43:27
```

```
assert_return failed in table_size.wast 26:2

Caused by:
    no exported function size-t0 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 27:2

Caused by:
    no exported function grow-t0 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 28:2

Caused by:
    no exported function size-t0 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 29:2

Caused by:
    no exported function grow-t0 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 30:2

Caused by:
    no exported function size-t0 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 31:2

Caused by:
    no exported function grow-t0 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 32:2

Caused by:
    no exported function size-t0 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 34:2

Caused by:
    no exported function size-t1 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 35:2

Caused by:
    no exported function grow-t1 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 36:2

Caused by:
    no exported function size-t1 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 37:2

Caused by:
    no exported function grow-t1 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 38:2

Caused by:
    no exported function size-t1 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 39:2

Caused by:
    no exported function grow-t1 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 40:2

Caused by:
    no exported function size-t1 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 42:2

Caused by:
    no exported function size-t2 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 43:2

Caused by:
    no exported function grow-t2 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 44:2

Caused by:
    no exported function size-t2 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 45:2

Caused by:
    no exported function grow-t2 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 46:2

Caused by:
    no exported function size-t2 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 47:2

Caused by:
    no exported function grow-t2 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 48:2

Caused by:
    no exported function size-t2 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 49:2

Caused by:
    no exported function grow-t2 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 50:2

Caused by:
    no exported function size-t2 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 51:2

Caused by:
    no exported function grow-t2 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 52:2

Caused by:
    no exported function size-t2 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 54:2

Caused by:
    no exported function size-t3 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 55:2

Caused by:
    no exported function grow-t3 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 56:2

Caused by:
    no exported function size-t3 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 57:2

Caused by:
    no exported function grow-t3 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 58:2

Caused by:
    no exported function size-t3 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 59:2

Caused by:
    no exported function grow-t3 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 60:2

Caused by:
    no exported function size-t3 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 61:2

Caused by:
    no exported function grow-t3 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 62:2

Caused by:
    no exported function size-t3 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 63:2

Caused by:
    no exported function grow-t3 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```

```
assert_return failed in table_size.wast 64:2

Caused by:
    no exported function size-t3 in previous defined module

Location:
    testsuite/src/interpreter.rs:115:21
```


## token.wast

**test pass: 58/58**


## traps.wast

**test pass: 6/36**

```
assert_trap failed in traps.wast 16:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 17:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 18:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 19:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 34:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 35:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 36:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 37:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 50:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 51:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 52:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 53:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 54:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 55:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 56:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 57:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 78:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 79:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 80:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 81:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 82:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 83:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 84:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 85:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 86:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 87:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 88:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 89:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 90:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```

```
assert_trap failed in traps.wast 91:2

Caused by:
    expected trap but run successfully

Location:
    testsuite/src/interpreter.rs:90:28
```


## type.wast

**test pass: 3/3**


## unreachable.wast

**test pass: 64/64**


## unreached-invalid.wast

**test pass: 118/118**


## unreached-valid.wast

**test pass: 7/7**


## unwind.wast

**test pass: 50/50**


## utf8-custom-section-id.wast

**test pass: 176/176**


## utf8-import-field.wast

**test pass: 176/176**


## utf8-import-module.wast

**test pass: 176/176**


## utf8-invalid-encoding.wast

**test pass: 176/176**


