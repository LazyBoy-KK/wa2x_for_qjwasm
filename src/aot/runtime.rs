use crate::alloc::borrow::ToOwned;
use alloc::format;
use core::mem::{align_of, size_of, MaybeUninit};
use core::num::NonZeroUsize;
use core::ops::Range;
use core::ptr::addr_of_mut;

use super::*;

#[repr(C)]
pub struct AOTInstance {
    pub module: AOTPointer<Arc<AOTModule>>,
    /// address to array of AOTMemoryInstance
    pub memories: AOTPointer<*const AOTPointer<*const AOTMemoryInstance>>,
    /// address to first global
    pub globals: AOTPointer<*const u8>,
    /// address to first AOTTableInstance
    pub tables: AOTPointer<*const AOTTableInstance>,
    __padding1: AOTPointer<usize>,

    // address to imported or defined function
    func_ptrs: AOTPointer<*const usize>,
    func_type_indexes: AOTPointer<*const u32>,

    __padding2: Vec<usize>,
    __padding3: Vec<usize>,

    cur_exception: [u8; 128],

    __padding4: Vec<usize>,
    __padding5: Vec<usize>,
    __padding6: Vec<usize>,
    __padding7: AOTPointer<usize>,
    __padding8: AOTPointer<usize>,
    /*
     * +------------------------------+ <-- memories.ptr
     * | #0 AOTMemoryInstance
     * +------------------------------+ <-- global_data.ptr
     * | global data
     * +------------------------------+ <-- tables.ptr
     * | AOTTableInstance[table_count]
     * +------------------------------+
     */
}

#[repr(C)]
pub struct AOTMemoryInstance {
    is_shared: bool,
    __padding1: u32,
    max_page_count: u32,
    cur_page_count: u32,
    __padding2: u32,
    cur_size: u32,
    pub map: MemMap,

    __padding3: u32,
    __padding4: u32,
    mem_bound_check_1byte: Range<u32>,
    mem_bound_check_2bytes: Range<u32>,
    mem_bound_check_4bytes: Range<u32>,
    mem_bound_check_8bytes: Range<u32>,
    mem_bound_check_16bytes: Range<u32>,
}

// data will place after this struct
#[repr(C)]
pub struct AOTTableInstance {
    current_size: u32,
    max_size: u32,
    /*
     * +------------------------------+  <--- data
     * | ref.func[] or ref.extern[]
     * +------------------------------+
     */
}

#[repr(align(8))]
#[derive(Debug, Clone, Copy)]
pub struct AOTPointer<T>(T);

impl<T> core::ops::Deref for AOTPointer<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> core::ops::DerefMut for AOTPointer<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[test]
fn test_offset_and_size() {
    use memoffset::offset_of;
    assert_eq!(size_of::<AOTPointer<Arc<AOTModule>>>(), 8);
    assert_eq!(offset_of!(AOTInstance, memories), 8);
    assert_eq!(offset_of!(AOTInstance, func_ptrs), 40);
    assert_eq!(offset_of!(AOTInstance, func_type_indexes), 48);
    assert_eq!(offset_of!(AOTInstance, cur_exception), 104);
    assert_eq!(size_of::<AOTInstance>(), 320);
    assert_eq!(size_of::<Range<u32>>(), 8);
    assert_eq!(size_of::<AOTMemoryInstance>(), 104);
    assert_eq!(offset_of!(AOTMemoryInstance, cur_page_count), 12);
    assert_eq!(offset_of!(AOTMemoryInstance, cur_size), 20); // memory_data_size
                                                             // memory_data
    assert_eq!(
        offset_of!(AOTMemoryInstance, map) + offset_of!(MemMap, addr),
        24
    );
    assert_eq!(offset_of!(AOTMemoryInstance, mem_bound_check_1byte), 64);
    assert_eq!(offset_of!(AOTMemoryInstance, mem_bound_check_2bytes), 72);
    assert_eq!(offset_of!(AOTMemoryInstance, mem_bound_check_4bytes), 80);
    assert_eq!(offset_of!(AOTMemoryInstance, mem_bound_check_8bytes), 88);
    assert_eq!(offset_of!(AOTMemoryInstance, mem_bound_check_16bytes), 96);
    assert_eq!(size_of::<AOTTableInstance>(), 8);
}

impl AOTModule {
    /** wasm spec:
    Currently, constant expressions occurring as initializers of
    globals are further constrained in that contained global.get
    instructions are only allowed to refer to imported globals.
    And initializer expression cannot reference a mutable global.
    */
    fn check_global_init_expr(&self, index: usize) -> Result<()> {
        check!(
            index < self.import_globals.len() + self.globals.len(),
            InstanceSnafu {
                msg: format!("global index out of range: {}", index)
            }
        );
        check!(
            !(index < self.import_globals.len() && self.import_globals[index].is_mutable),
            InstanceSnafu {
                msg: format!(
                    "global can't initialize from global.get from mutable global {}",
                    index
                )
            }
        );
        Ok(())
    }
}

impl AOTInstance {
    /// wamr: aot_instantiate
    pub fn new(module: Arc<AOTModule>) -> Result<*mut AOTInstance> {
        let inst_struct_size = size_of::<AOTInstance>();
        let mem_inst_size = module.memory.len() * size_of::<AOTMemoryInstance>();
        let global_data_size = module.global_data_size;
        let import_table_data_size: usize = module
            .import_table
            .iter()
            .map(|t| size_of::<u32>() * t.table.max_size as usize + size_of::<AOTTableInstance>())
            .sum();
        let table_data_size: usize = module
            .table
            .iter()
            .map(|t| size_of::<u32>() * t.max_size as usize + size_of::<AOTTableInstance>())
            .sum();
        let total_size = inst_struct_size
            + mem_inst_size
            + global_data_size
            + import_table_data_size
            + table_data_size;

        let align = align_of::<AOTInstance>();
        let layout = alloc::alloc::Layout::from_size_align(total_size, align).unwrap();
        let inst = unsafe {
            let ptr = alloc::alloc::alloc(layout);
            let inst: &mut MaybeUninit<AOTInstance> = &mut *(ptr as *mut _);
            let ptr = inst.as_mut_ptr();
            addr_of_mut!((*ptr).module).write(AOTPointer(module.clone()));
            let memories = (ptr as *mut u8).offset(size_of::<AOTInstance>() as _);
            let mem_ptr = Self::init_memory(&module, memories)?;
            addr_of_mut!((*ptr).memories).write(mem_ptr);
            let globals = memories.offset(mem_inst_size as _);
            addr_of_mut!((*ptr).globals).write(AOTPointer(globals as _));
            Self::init_globals(&module, globals)?;
            let tables = globals.offset(global_data_size as _);
            addr_of_mut!((*ptr).tables).write(AOTPointer(tables as _));
            Self::init_tables(&module, tables)?;
            let func_ptrs = Self::init_funcs(&module)?;
            let func_type_indexes = Self::init_func_type_indexes(&module)?;
            addr_of_mut!((*ptr).func_ptrs).write(AOTPointer(func_ptrs));
            addr_of_mut!((*ptr).func_type_indexes).write(AOTPointer(func_type_indexes));

            addr_of_mut!((*ptr).cur_exception).write([0; 128]);
            addr_of_mut!((*ptr).__padding1).write(AOTPointer(0));
            addr_of_mut!((*ptr).__padding2).write(Vec::new());
            addr_of_mut!((*ptr).__padding3).write(Vec::new());
            addr_of_mut!((*ptr).__padding4).write(Vec::new());
            addr_of_mut!((*ptr).__padding5).write(Vec::new());
            addr_of_mut!((*ptr).__padding6).write(Vec::new());
            addr_of_mut!((*ptr).__padding7).write(AOTPointer(0));
            addr_of_mut!((*ptr).__padding8).write(AOTPointer(0));
            ptr as *mut AOTInstance
        };
        Ok(inst)
    }

    unsafe fn init_memory(
        module: &AOTModule,
        base: *mut u8,
    ) -> Result<AOTPointer<*const AOTPointer<*const AOTMemoryInstance>>> {
        let mem_insts = core::slice::from_raw_parts_mut(
            base as *mut MaybeUninit<AOTMemoryInstance>,
            module.memory.len(),
        );
        let layout = alloc::alloc::Layout::from_size_align(
            module.memory.len() * size_of::<AOTPointer<*const AOTMemoryInstance>>(),
            align_of::<AOTPointer<*const AOTMemoryInstance>>(),
        )
        .unwrap();
        let ptr_mem_inst = alloc::alloc::alloc(layout);
        let mem_inst_ptr_slice = core::slice::from_raw_parts_mut(
            ptr_mem_inst as *mut MaybeUninit<AOTPointer<*const AOTMemoryInstance>>,
            module.memory.len(),
        );

        for (i, mem) in module.memory.iter().enumerate() {
            let max_page_count = mem.mem_max_page_count as usize;
            let init_page_count = (mem.mem_init_page_count as usize).max(1);
            let init_size = WASM_PAGESIZE * init_page_count;
            let mem_mmap = MemMap::new_mem(NonZeroUsize::new(init_size).unwrap())?;

            let mem = &mut mem_insts[i];

            mem.write(AOTMemoryInstance {
                is_shared: false,
                cur_page_count: init_page_count as u32,
                max_page_count: max_page_count as u32,
                cur_size: init_size as u32,
                map: mem_mmap,
                mem_bound_check_1byte: 0..(init_size as u32 - 1),
                mem_bound_check_2bytes: 0..(init_size as u32 - 2),
                mem_bound_check_4bytes: 0..(init_size as u32 - 4),
                mem_bound_check_8bytes: 0..(init_size as u32 - 8),
                mem_bound_check_16bytes: 0..(init_size as u32 - 16),
                __padding1: 0,
                __padding2: 0,
                __padding3: 0,
                __padding4: 0,
            });

            mem_inst_ptr_slice[i]
                .write(AOTPointer(mem_insts[i].as_ptr() as *const AOTMemoryInstance));
        }

        // copy data section
        let mem_insts =
            core::slice::from_raw_parts_mut(base as *mut AOTMemoryInstance, module.memory.len());

        for d in &module.init_data {
            if d.is_passive {
                continue;
            }
            let index = d.memory_index as usize;
            // TODO: check overflow here!!!
            let offset = match &d.offset {
                AOTConstInstr::Const(c) => match c {
                    WasmValue::I32(i) => *i as usize,
                    _ => {
                        return Err(Error::InstanceError {
                            msg: format!("Can't init memory {index}, invalid offset type"),
                        })
                    }
                },
                AOTConstInstr::GlobalGet(g) => {
                    todo!("Don't support offset as global.get")
                }
            };
            let target_mem = &mut mem_insts[index].map;
            let len = d.data.len();
            if offset + len > target_mem.valid_size {
                return Err(Error::InstanceError {
                    msg: format!("Can't init memory {index}, offset overflow: offset: [{}..{}], max address:{}",  offset, offset + len, target_mem.valid_size),
                });
            }
            let target = &mut mem_insts[index].map[offset..offset + len];
            target.copy_from_slice(&d.data);
        }

        Ok(AOTPointer(
            ptr_mem_inst as *const AOTPointer<*const AOTMemoryInstance>,
        ))
    }

    unsafe fn init_globals(module: &AOTModule, base: *mut u8) -> Result<()> {
        for import_global in &module.import_globals {
            let addr = base.offset(import_global.data_offset as isize);
            // FIXME: import global
            todo!("import global is not implemented");
        }

        for global in &module.globals {
            let addr = base.offset(global.data_offset as isize);
            match &global.init_expr {
                AOTConstInstr::GlobalGet(i) => {
                    // FIXME: import global
                    todo!("import global is not implemented");
                }
                AOTConstInstr::Const(i) => i.write(addr),
            }
        }
        Ok(())
    }

    unsafe fn init_tables(module: &AOTModule, base: *mut u8) -> Result<()> {
        let mut addr = base;
        let mut tables: Vec<*const AOTTableInstance> =
            Vec::with_capacity(module.import_table.len() + module.table.len());
        for t in &module.import_table {
            let table_inst = addr as *mut AOTTableInstance;
            table_inst.write(AOTTableInstance {
                current_size: t.table.init_size,
                max_size: t.table.max_size,
            });
            tables.push(table_inst as *const _);
            let data_ptr = addr.offset(size_of::<AOTTableInstance>() as _);
            data_ptr.write_bytes(u8::MAX, t.table.max_size as _);
            addr = addr.offset(
                (size_of::<AOTTableInstance>() + size_of::<u32>() * t.table.max_size as usize) as _,
            );
            todo!("import table is not supported")
        }
        for t in &module.table {
            let table_inst = addr as *mut AOTTableInstance;
            table_inst.write(AOTTableInstance {
                current_size: t.init_size,
                max_size: t.max_size,
            });
            tables.push(table_inst as *const _);
            let data_ptr = addr.offset(size_of::<AOTTableInstance>() as _);
            data_ptr.write_bytes(u8::MAX, t.max_size as _);
            addr = addr.offset(
                (size_of::<AOTTableInstance>() + size_of::<u32>() * t.max_size as usize) as _,
            );
        }
        for ele in &module.table_init_data {
            if !ele.is_active() {
                continue;
            }
            let table = tables[ele.table_index as usize];
            let offset = match &ele.offset {
                AOTConstInstr::Const(i) => match i {
                    WasmValue::I32(i) => *i,
                    _ => unreachable!(),
                },
                AOTConstInstr::GlobalGet(i) => {
                    todo!("import global is not implemented")
                }
            };
            if offset < 0
                || offset as usize + ele.func_indexes.len() > (*table).current_size as usize
            {
                return Err(Error::InstanceError {
                    msg: "offset of element section out of range".to_owned(),
                });
            }
            let addr = (table as *mut u8).offset(
                size_of::<AOTTableInstance>() as isize
                    + offset as isize * size_of::<u32>() as isize,
            ) as *mut u32;
            let target = core::slice::from_raw_parts_mut(addr, ele.func_indexes.len());
            target.copy_from_slice(&ele.func_indexes);
        }
        Ok(())
    }

    unsafe fn init_funcs(module: &AOTModule) -> Result<*const usize> {
        let count = module.func_count as usize + module.import_funcs.len();
        let size = count * size_of::<*const u8>();
        let layout = alloc::alloc::Layout::from_size_align(size, align_of::<*const u8>()).unwrap();
        let ptr = alloc::alloc::alloc(layout) as *mut usize;
        let funcs = core::slice::from_raw_parts_mut(ptr, count);
        for i in 0..module.import_funcs.len() {
            funcs[i] = module.import_funcs[i].func_ptr_linked as usize;
        }
        for i in 0..module.funcs.offset.len() {
            let idx = i + module.import_funcs.len();
            funcs[idx] = module.text.code.addr as usize + module.funcs.offset[i];
        }
        Ok(ptr)
    }

    unsafe fn init_func_type_indexes(module: &AOTModule) -> Result<*const u32> {
        let count = module.func_count as usize + module.import_funcs.len();
        let size = count * size_of::<u32>();
        let layout = alloc::alloc::Layout::from_size_align(size, align_of::<u32>()).unwrap();
        let ptr = alloc::alloc::alloc(layout) as *mut u32;
        let indexes = core::slice::from_raw_parts_mut(ptr, count);
        for i in 0..module.import_funcs.len() {
            indexes[i] = module.import_funcs[i].func_type_index;
        }
        (&mut indexes[module.import_funcs.len()..]).copy_from_slice(&module.funcs.index);
        Ok(ptr)
    }
}
