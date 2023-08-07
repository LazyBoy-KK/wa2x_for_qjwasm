pub fn is_auipc(code: u32) -> bool {
    (code & 0b111111) == 0b0010111
}

pub fn set_auipc_imm_hi(code: u32, hi: u32) -> u32 {
    (code & 0xfff) | (hi << 12)
}

pub fn is_typei(code: u32, opcode: u32) -> bool {
    (code & 0x0000707f) == opcode
}

pub fn is_jalr(code: u32) -> bool {
    is_typei(code, 0x67)
}

pub fn is_addi(code: u32) -> bool {
    is_typei(code, 0x13)
}

pub fn set_typei_imm_lo(code: u32, lo: u32) -> u32 {
    (code & 0x000fffff) | (lo << 20)
}

pub fn split_hi_lo(val: u32) -> (u32, u32) {
    let lo = val & 0xfff;
    let mut hi = val >> 12;

    if lo & 0x800 != 0 {
        hi += 1;
    }
    (hi, lo)
}

#[test]
fn tests_hi_lo() {
    fn test_hi_lo(val: u32) {
        let (hi, lo) = split_hi_lo(val);
        let (hi, lo) = ((hi << 12) as i32, ((lo << 20) as i32) >> 20);
        assert_eq!(val as i32, hi + lo);
    }
    for i in [0, 1, 0x7ff, 0x800, 0x801, 0xfff, 0x1000, 0x1001, 0xffffffff] {
        test_hi_lo(i)
    }
}

pub const R_RISCV_CALL_PLT: u32 = 19;
pub const R_RISCV_PCREL_HI20: u32 = 23;
pub const R_RISCV_PCREL_LO12_I: u32 = 24;
pub const R_RISCV_ADD32: u32 = 35;
pub const R_RISCV_SUB32: u32 = 39;
