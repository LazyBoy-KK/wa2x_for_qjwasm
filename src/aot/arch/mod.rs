macro_rules! asm_bytes{
    ($name: ident, $num: ty, {$($asm: literal),*}, $($code: tt)*) => {
        ::core::arch::global_asm!(
            ".align 8",
            ::core::concat!("__asm_", ::core::stringify!($name), "_begin:"),
            $($asm),*,
            ::core::concat!("__asm_", ::core::stringify!($name), "_end:"),
            $($code)*
        );

        #[cfg(not(target_vendor = "apple"))]
        paste::paste! {pub fn [<get_ $name _slice>]() -> &'static [$num] {
            extern "C" {
                paste::paste! {fn [<__asm_ $name _begin >]();}
                paste::paste! {fn [<__asm_ $name _end >]();}
            }
            let begin = paste::paste! {[<__asm_ $name _begin >]} as *const $num;
            let end = paste::paste! {[<__asm_ $name _end >]} as *const $num;
            let len = (end as usize - begin as usize)/core::mem::size_of::<$num>();
            unsafe { ::core::slice::from_raw_parts(begin, len) }
        }}

        #[cfg(target_vendor = "apple")]
        paste::paste! {pub fn [<get_ $name _slice>]() -> &'static [$num] {
            extern "C" {
                paste::paste! {fn [<_asm_ $name _begin >]();}
                paste::paste! {fn [<_asm_ $name _end >]();}
            }
            let begin = paste::paste! {[<_asm_ $name _begin >]} as *const $num;
            let end = paste::paste! {[<_asm_ $name _end >]} as *const $num;
            let len = (end as usize - begin as usize)/core::mem::size_of::<$num>();
            unsafe { ::core::slice::from_raw_parts(begin, len) }
        }
    }}
}

#[cfg(target_arch = "x86_64")]
mod amd64;

#[cfg(target_arch = "riscv64")]
mod rv64;

#[cfg(target_arch = "riscv32")]
mod rv32;

#[cfg(any(target_arch = "riscv64", target_arch = "riscv32"))]
mod riscv;

#[cfg(target_arch = "x86_64")]
pub use amd64::Amd64Reloc as Reloc;

#[cfg(target_arch = "riscv64")]
pub use rv64::Riscv64Reloc as Reloc;

#[cfg(target_arch = "riscv32")]
pub use rv32::Riscv32Reloc as Reloc;
