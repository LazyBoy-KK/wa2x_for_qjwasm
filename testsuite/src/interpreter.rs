use std::{fs, path::Path};

use color_eyre::{
    eyre::{anyhow, bail, Context},
    Result,
};
use runtime::{
    Config, Engine, ExternRef, FuncType, Global, GlobalType, Instance, Linker, Memory, MemoryType,
    Module, Mutability, RefType, Store, Table, TableType, Val, ValType, V128,
};
use wast::{
    core::{AbstractHeapType, HeapType, NanPattern, V128Pattern, WastArgCore, WastRetCore},
    token::{Id, Span, F32, F64},
    QuoteWat, Wast, WastArg, WastDirective, WastExecute, WastInvoke, WastRet, Wat,
};

pub struct WastInterpreter {
    current: Option<Instance>,
    linker: Linker<()>,
    store: Store<()>,
    engine: Engine,
}

impl WastInterpreter {
    pub fn new() -> Result<Self> {
        let mut config = Config::default();
        config.aot_compiler = std::path::PathBuf::from("wasm-llvm");
        config.aot_compiler_args = vec![
            "--enable-volatile-load".into(),
            "--disable-tail-call".into(),
            "--enable-funcref".into(),
            // "--mattr=-avx,-avx2".into(),
            "--mcpu=x86-64-v2".into(),
        ];
        config.force_linkage = Some(runtime::ImportFuncLinkage::FuncRef);
        let engine = Engine::new(config)?;
        let store = Store::new(&engine, ());
        let mut linker = Linker::new(&engine);
        linker.allow_shadowing(true);
        Ok(Self {
            current: Default::default(),
            linker,
            store,
            engine,
        })
    }

    fn module_handler(&mut self, id: Option<Id>, mut module: QuoteWat) -> Result<()> {
        let src = module.encode()?;
        std::fs::write("/tmp/test.wasm", &src)?;
        let core_module = Module::new(&self.engine, &src)?;
        // let core_module = Module::from_file(&self.engine, "/tmp/test.wasm")?;
        let instance = self.linker.instantiate(&mut self.store, &core_module)?;
        if let Some(id) = id {
            self.linker.instance(&mut self.store, id.name(), instance)?;
        }
        self.current = Some(instance);
        Ok(())
    }

    fn register_handler(&mut self, name: &str, module: Option<&str>) -> Result<()> {
        match module {
            Some(alias) => self.linker.alias_module(alias, name)?,
            None => {
                let instance = self
                    .current
                    .ok_or_else(|| anyhow!("no previous module"))?
                    .clone();
                self.linker
                    .instance(&mut self.store, name, instance)
                    .map(|_| {})?;
            }
        }
        Ok(())
    }

    fn assert_unlinkable(&mut self, module: Wat, expected: &str) -> Result<()> {
        let err = match self.module_handler(None, QuoteWat::Wat(module)) {
            Ok(_) => bail!("expected module to fail to link"),
            Err(e) => e,
        };
        let actual = format!("{err:?}");
        if !actual.contains(expected) {
            bail!("expected error message containing \"{expected}\", found \"{actual}\"");
        }
        Ok(())
    }

    fn assert_trap(&mut self, exec: WastExecute, expected: &str) -> Result<()> {
        let res = match exec {
            WastExecute::Invoke(invoke) => self.invoke_handler(invoke).map(|_| {}),
            WastExecute::Get { module, global, .. } => self
                .get_handler(module.map(|id| id.name()), global)
                .map(|_| {}),
            WastExecute::Wat(wat) => self.module_handler(None, QuoteWat::Wat(wat)),
        };
        // println!("{res:?}");
        let err = res
            .err()
            .ok_or_else(|| anyhow!("expected trap but run successfully"))?;
        let actual = format!("{err:?}");
        if !(actual.contains(expected)
            || (expected.contains("uninitialized element 2")
                && actual.contains("uninitialized element")))
        {
            bail!("expected error message containing \"{expected}\", found \"{actual}\"")
        }
        Ok(())
    }

    fn invoke_handler(&mut self, invoke: WastInvoke) -> Result<Vec<Val>> {
        let module = invoke.module.map(|id| id.name());
        let name = invoke.name;
        let func = match module {
            Some(module) => self
                .linker
                .get(module, invoke.name)
                .map(|ext| {
                    ext.into_func()
                        .ok_or_else(|| anyhow!("no exported function {module}.{name}"))
                })
                .ok_or_else(|| anyhow!("no exported function {module}.{name}"))??,
            None => match self.current.as_ref() {
                Some(current) => current.get_func(&mut self.store, name).ok_or_else(|| {
                    anyhow!("no exported function {name} in previous defined module")
                })?,
                None => bail!("no previous defined module"),
            },
        };
        let func_ty = func.ty(&mut self.store);
        if func_ty.params().len() != invoke.args.len() {
            bail!(
                "expected {} arguments when invoking {name}, found {}",
                func_ty.params().len(),
                invoke.args.len()
            );
        }
        let mut params = Vec::new();
        for arg in invoke.args {
            match arg {
                WastArg::Core(arg) => {
                    params.push(map_wast_arg_core_to_runtime_val(arg, &mut self.store))
                }
                WastArg::Component(_) => todo!(),
            }
        }
        let mut results = Vec::new();
        for ty in func_ty.results() {
            match ty {
                ValType::I32 => results.push(Val::I32(Default::default())),
                ValType::I64 => results.push(Val::I64(Default::default())),
                ValType::F32 => results.push(Val::F32(Default::default())),
                ValType::F64 => results.push(Val::F64(Default::default())),
                ValType::Ref(refty) => {
                    if refty.is_func_ref() {
                        results.push(Val::FuncRef(None))
                    } else if refty.is_extern_ref() {
                        results.push(Val::ExternRef(None))
                    } else {
                        todo!("unsupported ref type: {:?}", refty)
                    }
                }
                ValType::V128 => results.push(Val::V128(Default::default())),
            }
        }
        // println!("> call {name}: {params:?}");
        func.call(&mut self.store, &params, &mut results)?;
        // println!("call {name}: {params:?} finished: {results:?}");
        Ok(results)
    }

    fn get_handler(&mut self, module: Option<&str>, global: &str) -> Result<Global> {
        let res = if let Some(name) = module {
            let data = self.linker.get(name, global);
            if let Some(data) = data {
                data.into_global()
                    .ok_or_else(|| anyhow!("global {name}.{global} not found"))?
            } else {
                bail!("global {name}.{global} not found");
            }
        } else if let Some(current) = self.current {
            current
                .get_global(&mut self.store, global)
                .ok_or_else(|| anyhow!("global {global} not found"))?
        } else {
            bail!("global {global} not found");
        };
        Ok(res)
    }

    fn assert_return(&mut self, exec: WastExecute, expected: Vec<WastRet>) -> Result<()> {
        match exec {
            WastExecute::Invoke(invoke) => {
                let rets = self.invoke_handler(invoke)?;
                if rets.len() != expected.len() {
                    bail!(
                        "expected result len {}, found len {}",
                        expected.len(),
                        rets.len()
                    );
                }
                for (result, ret) in expected.into_iter().zip(rets) {
                    match result {
                        WastRet::Core(res_core) => check_result(&self.store, &ret, &res_core)?,
                        WastRet::Component(_) => todo!(),
                    }
                }
            }
            WastExecute::Get { module, global, .. } => {
                let g = self.get_handler(module.map(|id| id.name()), global)?;
                assert!(expected.len() == 1);
                match &expected[0] {
                    WastRet::Core(answer) => {
                        let global = g.get(&mut self.store);
                        check_result(&self.store, &global, answer)?
                    }
                    WastRet::Component(_) => todo!(),
                }
            }
            WastExecute::Wat(_) => unreachable!(),
        }
        Ok(())
    }

    fn assert_malformed(&mut self, module: QuoteWat, _expected: &str) -> Result<()> {
        if let Ok(_) = self.module_handler(None, module) {
            bail!("expected malformed module to failed to instantiate");
        }
        // let err = match self.module_handler(None, module) {
        //     Ok(_) => bail!("expected mofulr to failed to build"),
        //     Err(e) => e,
        // };
        // let actual = format!("{err:?}");
        // if !actual.contains(expected) {
        //     bail!("expected error message containing \"{expected}\", found \"{actual}\"");
        // }
        Ok(())
    }

    fn assert_invalid(&mut self, module: QuoteWat, expected: &str) -> Result<()> {
        let err = match self.module_handler(None, module) {
            Ok(_) => bail!("expected module to failed to build"),
            Err(e) => e,
        };
        let actual = format!("{err:?}");
        if !(actual.contains(expected)
            || (expected.contains("unknown elem segment")
                && actual.contains("unknown element segment"))
            || (expected == "unknown global"
                && actual.contains("global.get of locally defined global"))
            || (expected == "immutable global"
                && actual.contains("global is immutable: cannot modify it with `global.set`")))
        {
            bail!("expected error message containing \"{expected}\", found \"{actual}\"");
        }
        Ok(())
    }

    fn assert_exhaustion(&mut self, call: WastInvoke, expected: &str) -> Result<()> {
        self.assert_trap(WastExecute::Invoke(call), expected)
    }

    fn assert_exception(&mut self, _exec: WastExecute) -> Result<()> {
        todo!()
    }

    pub fn run(&mut self, path: impl AsRef<Path>) -> Result<(String, String, usize, usize)> {
        let text = fs::read_to_string(&path)?;
        let filename = path
            .as_ref()
            .to_owned()
            .file_name()
            .unwrap()
            .to_os_string()
            .into_string()
            .unwrap();
        let mut lexer = wast::lexer::Lexer::new(&text);
        lexer.allow_confusing_unicode(filename == "names.wast");
        let parse_buffer = wast::parser::ParseBuffer::new_with_lexer(lexer)?;
        let parser = wast::parser::parse::<Wast>(&parse_buffer)?;
        init_spectest(&mut self.store, &mut self.linker)?;
        let mut err_info = String::new();
        let total = parser.directives.len();
        let mut pass = 0;
        for cmd in parser.directives {
            match cmd {
                WastDirective::Wat(quote_wat) => {
                    let (id, span) = match &quote_wat {
                        wast::QuoteWat::Wat(wat) => match wat {
                            Wat::Module(module) => (module.id, module.span),
                            Wat::Component(_) => todo!(),
                        },
                        wast::QuoteWat::QuoteModule(span, _) => (None, *span),
                        wast::QuoteWat::QuoteComponent(..) => todo!(),
                    };
                    record_err(
                        self.module_handler(id, quote_wat),
                        span,
                        "instantiate module",
                        &filename,
                        &text,
                        &mut err_info,
                        &mut pass,
                    )?;
                }
                WastDirective::Register { span, name, module } => {
                    let res = self.register_handler(name, module.map(|id| id.name()));
                    record_err(
                        res,
                        span,
                        "register",
                        &filename,
                        &text,
                        &mut err_info,
                        &mut pass,
                    )?;
                }
                WastDirective::Invoke(invoke) => {
                    let span = invoke.span;
                    record_err(
                        self.invoke_handler(invoke).map(|_| {}),
                        span,
                        "invoke",
                        &filename,
                        &text,
                        &mut err_info,
                        &mut pass,
                    )?;
                }
                WastDirective::AssertUnlinkable {
                    span,
                    module,
                    message,
                } => record_err(
                    self.assert_unlinkable(module, message),
                    span,
                    "assert_unlinkable",
                    &filename,
                    &text,
                    &mut err_info,
                    &mut pass,
                )?,
                WastDirective::AssertTrap {
                    span,
                    exec,
                    message,
                } => record_err(
                    self.assert_trap(exec, message),
                    span,
                    "assert_trap",
                    &filename,
                    &text,
                    &mut err_info,
                    &mut pass,
                )?,
                WastDirective::AssertReturn {
                    span,
                    exec,
                    results,
                } => record_err(
                    self.assert_return(exec, results),
                    span,
                    "assert_return",
                    &filename,
                    &text,
                    &mut err_info,
                    &mut pass,
                )?,
                WastDirective::AssertMalformed {
                    span,
                    module,
                    message,
                } => record_err(
                    self.assert_malformed(module, message),
                    span,
                    "assert_malformed",
                    &filename,
                    &text,
                    &mut err_info,
                    &mut pass,
                )?,
                WastDirective::AssertInvalid {
                    span,
                    module,
                    message,
                } => record_err(
                    self.assert_invalid(module, message),
                    span,
                    "assert_invalid",
                    &filename,
                    &text,
                    &mut err_info,
                    &mut pass,
                )?,
                WastDirective::AssertExhaustion {
                    span,
                    call,
                    message,
                } => record_err(
                    self.assert_exhaustion(call, message),
                    span,
                    "assert_exhaustion",
                    &filename,
                    &text,
                    &mut err_info,
                    &mut pass,
                )?,
                WastDirective::AssertException { span, exec } => record_err(
                    self.assert_exception(exec),
                    span,
                    "assert_exception",
                    &filename,
                    &text,
                    &mut err_info,
                    &mut pass,
                )?,
                WastDirective::Thread(..) => todo!("native thread spawn is WIP"),
                WastDirective::Wait { .. } => todo!("native thread spawn is WIP"),
            }
        }
        Ok((err_info, filename, pass, total))
    }
}

fn wrap_err(res: Result<()>, span: Span, op: &str, filename: &str, text: &str) -> Result<()> {
    res.with_context(|| {
        let (line, col) = span.linecol_in(&text);
        format!("{op} failed in {filename} {}:{}", line + 1, col + 1)
    })
}

fn record_err(
    res: Result<()>,
    span: Span,
    op: &str,
    filename: &str,
    text: &str,
    err_info: &mut String,
    pass: &mut usize,
) -> Result<()> {
    use std::fmt::Write;
    let wrapper = wrap_err(res, span, op, filename, text);
    if let Err(e) = wrapper {
        writeln!(err_info, "```\n{e:?}\n```\n")?;
    } else {
        *pass += 1;
    }
    Ok(())
}

fn convert_heap_ty(ty: HeapType) -> Val {
    let ty = match ty {
        HeapType::Abstract { shared, ty } => {
            if shared {
                todo!("shared heap type")
            } else {
                ty
            }
        }
        HeapType::Concrete(_) => todo!("function-references/GC"),
    };
    match ty {
        AbstractHeapType::Extern => Val::ExternRef(None),
        AbstractHeapType::Func => Val::FuncRef(None),
        _ => unreachable!(),
    }
}

// map wast arg in core module to runtime value
fn map_wast_arg_core_to_runtime_val(arg: WastArgCore, store: &mut Store<()>) -> Val {
    match arg {
        WastArgCore::I32(x) => Val::I32(x),
        WastArgCore::I64(x) => Val::I64(x),
        WastArgCore::F32(x) => Val::F32(f32::from_bits(x.bits)),
        WastArgCore::F64(x) => Val::F64(f64::from_bits(x.bits)),
        WastArgCore::V128(x) => Val::V128(V128::from_le_bytes(x.to_le_bytes())),
        WastArgCore::RefNull(ty) => convert_heap_ty(ty),
        WastArgCore::RefExtern(x) => Val::ExternRef(Some(ExternRef::new(store, x))),
        WastArgCore::RefHost(_) => todo!("anyref is obsolete"),
    }
}

fn check_result(store: &Store<()>, result: &Val, answer: &WastRetCore) -> Result<()> {
    match answer {
        WastRetCore::I32(x) => {
            if result.ty() != ValType::I32 {
                bail!(
                    "expected value type {}, found {}",
                    ValType::I32,
                    result.ty()
                );
            }
            let res = result.i32().unwrap();
            if res != *x {
                bail!(
                    "expected value {}, found {} ({:#x} != {:#x})",
                    x,
                    res,
                    x,
                    res
                );
            }
        }
        WastRetCore::I64(x) => {
            if result.ty() != ValType::I64 {
                bail!(
                    "expected value type {}, found {}",
                    ValType::I64,
                    result.ty()
                );
            }
            let res = result.i64().unwrap();
            if res != *x {
                bail!(
                    "expected value {}, found {} ({:#x} != {:#x})",
                    x,
                    res,
                    x,
                    res
                );
            }
        }
        WastRetCore::F32(x) => check_f32(result, x)?,
        WastRetCore::F64(x) => check_f64(result, x)?,
        WastRetCore::V128(x) => {
            if result.ty() != ValType::V128 {
                bail!(
                    "expected value type {}, found {}",
                    ValType::V128,
                    result.ty()
                );
            }
            let mut res = result.v128().unwrap().u128();
            match x {
                V128Pattern::I8x16(arr) => {
                    for num in arr {
                        if (res as i8) != *num {
                            bail!("expected value {}, found {}", num, res as i8);
                        }
                        res >>= 8;
                    }
                }
                V128Pattern::I16x8(arr) => {
                    for num in arr {
                        if (res as i16) != *num {
                            bail!("expected value {}, found {}", num, res as i16);
                        }
                        res >>= 16;
                    }
                }
                V128Pattern::I32x4(arr) => {
                    for num in arr {
                        if (res as i32) != *num {
                            bail!("expected value {}, found {}", num, res as i32);
                        }
                        res >>= 32;
                    }
                }
                V128Pattern::I64x2(arr) => {
                    for num in arr {
                        if (res as i64) != *num {
                            bail!("expected value {}, found {}", num, res as i64);
                        }
                        res >>= 64;
                    }
                }
                V128Pattern::F32x4(arr) => {
                    for num in arr {
                        let float = f32::from_bits(res as u32);
                        check_f32(&runtime::Val::F32(float), num)?;
                        res >>= 32;
                    }
                }
                V128Pattern::F64x2(arr) => {
                    for num in arr {
                        let float = f64::from_bits(res as u64);
                        check_f64(&runtime::Val::F64(float), num)?;
                        res >>= 64;
                    }
                }
            }
        }
        WastRetCore::RefNull(heap_type) => match heap_type {
            Some(HeapType::Abstract { shared, ty }) => {
                if *shared {
                    todo!("shared heap type")
                }
                match *ty {
                    AbstractHeapType::Func => {
                        if result.ty() != ValType::Ref(RefType::FUNCREF) {
                            bail!("expected Funcref, found {}", result.ty());
                        }
                        let val = result.funcref().unwrap();
                        if val.is_some() {
                            bail!("expected null func reference");
                        }
                    }
                    AbstractHeapType::Extern => {
                        if result.ty() != ValType::Ref(RefType::EXTERNREF) {
                            bail!("expected ExternRef, found {}", result.ty());
                        }
                        let val = result.externref().unwrap();
                        if val.is_some() {
                            bail!("expected null extern reference, found: {:?}", val);
                        }
                    }
                    _ => todo!("GC"),
                }
            }
            _ => todo!("function-references/GC"),
        },
        WastRetCore::RefExtern(x) => {
            if result.ty() != ValType::Ref(RefType::EXTERNREF) {
                bail!("expected ExternRef, found {}", result.ty());
            }
            let externref: Option<ExternRef> = result.externref().unwrap();
            if let Some(val) = x {
                let externref = match externref {
                    Some(e) => e.data(store).downcast_ref::<u32>(),
                    None => bail!("expected non-null externref, found null reference"),
                };
                let inner = match externref {
                    Some(inner) => inner,
                    None => bail!("expected data type u32 in externref"),
                };
                if val != inner {
                    bail!("expected externref {:?}, found {:?}", val, inner);
                }
            } else {
                bail!("expected non-null externref, found null reference");
            }
        }
        WastRetCore::RefHost(_) => todo!("anyref is obsolete"),
        WastRetCore::RefFunc(_) => todo!("no test return funcref"),
        WastRetCore::RefAny
        | WastRetCore::RefEq
        | WastRetCore::RefArray
        | WastRetCore::RefStruct
        | WastRetCore::RefI31 => todo!("GC"),
        WastRetCore::Either(_) => todo!("relaxed SIMD"),
    }
    Ok(())
}

fn check_f32(val: &Val, answer: &NanPattern<F32>) -> Result<()> {
    if val.ty() != ValType::F32 {
        bail!("expected value type {}, found {}", ValType::F32, val.ty());
    }
    let val = val.f32().unwrap().to_bits();
    match answer {
        NanPattern::CanonicalNan => {
            // 0111 1111 1100 0000 ...
            let canonical: u32 = 0x7fc00000;
            let mask: u32 = (!0u32) >> 1;
            if (val & mask) != canonical {
                bail!(
                    "expected f32 canonical nan ({:#010x}), found {} ({:#010x})",
                    canonical,
                    f32::from_bits(val),
                    val
                );
            }
        }
        NanPattern::ArithmeticNan => {
            // 0111 1111 1100 0000 ...
            // exp = ~0 && payload >= canonical_payload
            let canonical: u32 = 0x7fc00000;
            let msb: u32 = 0x0040_0000;
            let nan: u32 = 0x7f80_0000;
            if (val & canonical) != canonical {
                if ((val & nan) == nan) && (val & msb) == 0 {
                    bail!(
                        "expected f32 arithmetic nan ({:>10}), founc {} ({:010x}), not quite NAN",
                        "0x7fc*****",
                        f32::from_bits(val),
                        val
                    );
                } else {
                    bail!(
                        "expected f32 arithmetic nan ({:>10}), founc {} ({:010x})",
                        "0x7fc*****",
                        f32::from_bits(val),
                        val
                    );
                }
            }
        }
        NanPattern::Value(x) => {
            if val != x.bits {
                bail!(
                    "expected f32 value {} ({:#010x}), found {} ({:#010x})",
                    f32::from_bits(x.bits),
                    x.bits,
                    f32::from_bits(val),
                    val
                );
            }
        }
    }
    Ok(())
}

fn check_f64(val: &Val, answer: &NanPattern<F64>) -> Result<()> {
    if val.ty() != ValType::F64 {
        bail!("expected value type {}, found {}", ValType::F64, val.ty());
    }
    let val = val.f64().unwrap().to_bits();
    match answer {
        NanPattern::CanonicalNan => {
            // 0111 1111 1111 1000 ...
            let canonical: u64 = 0x7ff8_0000_0000_0000;
            let mask: u64 = (!0u64) >> 1;
            if (val & mask) != canonical {
                bail!(
                    "expected f64 canonical nan ({:#018x}), found {} ({:#018x})",
                    canonical,
                    f64::from_bits(val),
                    val
                );
            }
        }
        NanPattern::ArithmeticNan => {
            // 0111 1111 1111 1000 ...
            // exp = ~0 && payload >= canonical_payload
            let canonical: u64 = 0x7ff8_0000_0000_0000;
            let nan: u64 = 0x7ff0_0000_0000_0000;
            let msb: u64 = 0x0008_0000_0000_0000;
            if (val & canonical) != canonical {
                if ((val & nan) == nan) && (val & msb) == 0 {
                    bail!(
                        "expected f32 arithmetic nan ({:>10}), founc {} ({:010x}), not quite NAN",
                        "0x7fc*****",
                        f64::from_bits(val),
                        val
                    );
                } else {
                    bail!(
                        "expected f64 arithmetic nan ({:>10}), founc {} ({:010x})",
                        "0x7ff8************",
                        f64::from_bits(val),
                        val
                    );
                }
            }
        }
        NanPattern::Value(x) => {
            if val != x.bits {
                bail!(
                    "expected f64 value {} ({:010x}), found {} ({:010x})",
                    f64::from_bits(x.bits),
                    x.bits,
                    f64::from_bits(val),
                    val
                );
            }
        }
    }
    Ok(())
}

// When running scripts, the interpreter predefines a simple host module
// named `"spectest"` that has the following module type:
//
// (module
//   (global (export "global_i32") i32) ;; 666
//   (global (export "global_i64") i64) ;; 666
//   (global (export "global_f32") f32) ;; 666.6
//   (global (export "global_f64") f64) ;; 666.6
//
//   (table (export "table") 10 20 funcref)
//
//   (memory (export "memory") 1 2)
//
//   (func (export "print"))
//   (func (export "print_i32") (param i32))
//   (func (export "print_i64") (param i64))
//   (func (export "print_f32") (param f32))
//   (func (export "print_f64") (param f64))
//   (func (export "print_i32_f32") (param i32 f32))
//   (func (export "print_f64_f64") (param f64 f64))
// )
//
// The `print` functions are assumed to print their respective argument values to
// stdout (followed by a newline) and can be used to produce observable output.
pub fn init_spectest(mut store: &mut Store<()>, linker: &mut Linker<()>) -> Result<()> {
    // define global
    let global_ty = GlobalType::new(ValType::I32, Mutability::Const);
    let global = Global::new(&mut store, global_ty, Val::I32(666))?;
    linker.define("spectest", "global_i32", global)?;

    let global_ty = GlobalType::new(ValType::I64, Mutability::Const);
    let global = Global::new(&mut store, global_ty, Val::I64(666))?;
    linker.define("spectest", "global_i64", global)?;

    let global_ty = GlobalType::new(ValType::F32, Mutability::Const);
    let global = Global::new(&mut store, global_ty, Val::F32(666.6))?;
    linker.define("spectest", "global_f32", global)?;

    let global_ty = GlobalType::new(ValType::F64, Mutability::Const);
    let global = Global::new(&mut store, global_ty, Val::F64(666.6))?;
    linker.define("spectest", "global_f64", global)?;

    // define table
    let table_ty = TableType::new(RefType::FUNCREF, 10, Some(20));
    let table = Table::new(&mut store, table_ty, Val::FuncRef(None))?;
    linker.define("spectest", "table", table)?;

    // define memory
    let memory_ty = MemoryType::new(1, Some(2));
    let memory = Memory::new(&mut store, memory_ty)?;
    linker.define("spectest", "memory", memory)?;

    // define func
    linker.func_new(
        &mut store,
        "spectest",
        "print",
        FuncType::new([], []),
        |_, _, _| Ok(()),
    )?;
    linker.func_new(
        &mut store,
        "spectest",
        "print_i32",
        FuncType::new([ValType::I32], []),
        |caller, params, results| {
            // println!("i32:{:?}", params[0].i32());
            Ok(())
        },
    )?;
    linker.func_new(
        &mut store,
        "spectest",
        "print_i64",
        FuncType::new([ValType::I64], []),
        |caller, params, results| {
            // println!("i64:{:?}", params[0].i64());
            Ok(())
        },
    )?;
    linker.func_new(
        &mut store,
        "spectest",
        "print_f32",
        FuncType::new([ValType::F32], []),
        |caller, params, results| {
            // println!("f32:{:?}", params[0].f32());
            Ok(())
        },
    )?;
    linker.func_new(
        &mut store,
        "spectest",
        "print_f64",
        FuncType::new([ValType::F64], []),
        |caller, params, results| {
            // println!("f64:{:?}", params[0].f64());
            Ok(())
        },
    )?;
    linker.func_new(
        &mut store,
        "spectest",
        "print_i32_f32",
        FuncType::new([ValType::I32, ValType::F32], []),
        |caller, params, results| {
            // println!("i32:{:?} f32:{:?}", params[0].i32(), params[1].f32());
            Ok(())
        },
    )?;
    linker.func_new(
        &mut store,
        "spectest",
        "print_f64_f64",
        FuncType::new([ValType::F64, ValType::F64], []),
        |caller, params, results| {
            // println!("f64:{:?} f64:{:?}", params[0].f64(), params[1].f64());
            Ok(())
        },
    )?;
    Ok(())
}
