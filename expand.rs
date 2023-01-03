#![feature(prelude_import)]
#![feature(thread_local)]
#[prelude_import]
use std::prelude::rust_2021::*;
#[macro_use]
extern crate std;
extern crate alloc;
fn f1() {}
fn f2() {}
fn f3() {}
static SYMBOL_MAP: ::phf::OrderedSet<&'static str> = phf::OrderedSet {
    map: phf::OrderedMap {
        key: 12913932095322966823u64,
        disps: &[(0u32, 0u32)],
        idxs: &[1usize, 0usize],
        entries: &[("f1", ()), ("f2", ())],
    },
};
pub fn get_symbol_map() -> Vec<usize> {
    let mut arr = Vec::with_capacity(SYMBOL_MAP.len());
    arr.push(f1 as usize);
    arr.push(f2 as usize);
    arr
}
pub fn test1(s: &str) -> usize {
    let idx = SYMBOL_MAP.get_index(s).unwrap();
    let addr = get_symbol_map();
    addr[idx]
}
