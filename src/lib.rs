#![cfg_attr(not(feature = "std"), no_std)]
#![feature(const_option)]
#![feature(ptr_sub_ptr)]
#![feature(core_intrinsics)]
#![allow(dead_code)]
#![allow(unused_imports)]
#![allow(unreachable_patterns)]
#![allow(unused_assignments)]
#![allow(unused_mut)]
#![allow(unused_variables)]

extern crate alloc;

macro_rules! check {
    ($($code: tt)*) => {
        if cfg!(not(features = "no-check")) {
            snafu::ensure!($($code)*);
        }
    };
}

mod aot;

pub use aot::*;
