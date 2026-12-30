// SPDX-License-Identifier: Apache-2.0

//! ELF64 layouts and tags from the System V ABI and AMD64 supplement.

pub const PT_DYNAMIC: u32 = 2;
pub const DT_PLTRELSZ: u64 = 2;
pub const DT_RELA: u64 = 7;
pub const DT_RELASZ: u64 = 8;
pub const DT_REL: u64 = 17;
pub const DT_RELSZ: u64 = 18;
pub const DT_RELRSZ: u64 = 35;
pub const DT_RELR: u64 = 36;
pub const R_X86_64_NONE: u32 = 0;
pub const R_X86_64_RELATIVE: u32 = 8;

#[repr(C)]
pub struct Dyn {
    pub d_tag: u64,
    pub d_val: u64,
}

#[repr(C)]
pub struct Rel {
    pub r_offset: u64,
    pub r_info: u64,
}

#[repr(C)]
pub struct Rela {
    pub r_offset: u64,
    pub r_info: u64,
    pub r_addend: i64,
}

// AT_PHENT supplies the stride. Only the prefix through p_vaddr is read.
#[repr(C)]
pub struct ProgramHeaderPrefix {
    pub p_type: u32,
    _flags: u32,
    _offset: u64,
    pub p_vaddr: u64,
}

const _: () = {
    assert!(size_of::<Dyn>() == 16);
    assert!(size_of::<Rel>() == 16);
    assert!(size_of::<Rela>() == 24);
    assert!(core::mem::offset_of!(ProgramHeaderPrefix, p_vaddr) == 16);
};
