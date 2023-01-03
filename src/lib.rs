#![cfg_attr(not(feature = "std"), no_std)]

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
