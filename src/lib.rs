// SPDX-License-Identifier: Apache-2.0

#![doc = include_str!("../README.md")]
#![no_std]
#![deny(clippy::all)]
#![deny(missing_docs)]

// ELF64 packed relative relocation tags, absent from goblin 0.10.7.
const DT_RELRSZ: u64 = 35;
const DT_RELR: u64 = 36;

use goblin::elf::dynamic::dyn64::Dyn;
use goblin::elf::dynamic::{DT_PLTRELSZ, DT_REL, DT_RELA, DT_RELASZ, DT_RELSZ};
use goblin::elf::reloc::reloc64::Rel;
use goblin::elf::reloc::reloc64::Rela;
use goblin::elf::reloc::{R_X86_64_NONE, R_X86_64_RELATIVE};

/// Dynamic relocation for a static PIE
///
/// Applies x86-64 relative relocations in REL, RELA and RELR tables.
/// The caller handles any other relocation types before using the image.
///
/// # Safety
///
/// `base` must be the load bias of the mapped ELF64 image. `dynamic_section`
/// must point to a readable, aligned array of initialized dynamic entries
/// ending in DT_NULL. Each indicated relocation table must be well-formed,
/// aligned, initialized and readable within one allocation of at most
/// `isize::MAX` bytes. Its size must match its entries.
///
/// Each relative relocation must target eight writable bytes in the image.
/// REL and RELR targets must also be initialized and readable. Targets may
/// be unaligned, but must be exclusively accessible and disjoint from the
/// dynamic and relocation tables. Keep the mappings valid throughout the
/// call and apply the relocations only once.
#[inline(never)]
pub unsafe extern "C" fn dyn_reloc(dynamic_section: *const u64, base: u64) {
    inner_dyn_reloc::<false>(dynamic_section, base)
}

#[inline(always)]
unsafe fn relocate_implicit(base: u64, offset: u64) {
    let target = base.wrapping_add(offset) as *mut u64;
    target.write_unaligned(target.read_unaligned().wrapping_add(base));
}

// Avoid calling panic machinery through the unrelocated GOT.
#[inline(always)]
fn startup_failed() -> ! {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        core::arch::asm!("ud2", options(noreturn, nostack));
    }
    #[cfg(not(target_arch = "x86_64"))]
    loop {
        core::hint::spin_loop();
    }
}

#[inline(always)]
unsafe fn inner_dyn_reloc<const STARTUP: bool>(dynamic_section: *const u64, base: u64) {
    let mut dt_rel: Option<u64> = None;
    let mut dt_relsz: usize = 0;
    let mut dt_rela: Option<u64> = None;
    let mut dt_relasz: usize = 0;

    let mut dt_relr = None;
    let mut dt_relrsz = 0;
    let mut dynv = dynamic_section as *const Dyn;

    loop {
        match (*dynv).d_tag {
            0 => break,
            DT_REL => dt_rel = Some((*dynv).d_val),
            DT_RELSZ => dt_relsz = (*dynv).d_val as usize / core::mem::size_of::<Rel>(),
            DT_RELA => dt_rela = Some((*dynv).d_val),
            DT_RELASZ => dt_relasz = (*dynv).d_val as usize / core::mem::size_of::<Rela>(),
            DT_RELR => dt_relr = Some((*dynv).d_val),
            DT_RELRSZ => dt_relrsz = (*dynv).d_val as usize / 8,
            DT_PLTRELSZ if STARTUP && (*dynv).d_val != 0 => startup_failed(),
            _ => {}
        }
        dynv = dynv.add(1);
    }

    if let Some(offset) = dt_rel {
        let table = base.wrapping_add(offset) as *const Rel;
        for rel in core::slice::from_raw_parts(table, dt_relsz) {
            // ELF64_R_TYPE occupies all 32 low bits of r_info.
            match rel.r_info as u32 {
                R_X86_64_RELATIVE => relocate_implicit(base, rel.r_offset),
                R_X86_64_NONE => {}
                _ if STARTUP => startup_failed(),
                _ => {}
            }
        }
    }

    if let Some(offset) = dt_rela {
        let table = base.wrapping_add(offset) as *const Rela;
        for rela in core::slice::from_raw_parts(table, dt_relasz) {
            match rela.r_info as u32 {
                R_X86_64_RELATIVE => {
                    let target = base.wrapping_add(rela.r_offset) as *mut u64;
                    target.write_unaligned(base.wrapping_add_signed(rela.r_addend));
                }
                R_X86_64_NONE => {}
                _ if STARTUP => startup_failed(),
                _ => {}
            }
        }
    }

    if let Some(offset) = dt_relr {
        let table = base.wrapping_add(offset) as *const u64;
        let mut next = 0;
        for &entry in core::slice::from_raw_parts(table, dt_relrsz) {
            if entry & 1 == 0 {
                relocate_implicit(base, entry);
                next = entry.wrapping_add(8);
            } else {
                // A bitmap describes the next 63 words, including gaps.
                let mut bits = entry >> 1;
                while bits != 0 {
                    let delta = u64::from(bits.trailing_zeros()) * 8;
                    relocate_implicit(base, next.wrapping_add(delta));
                    bits &= bits - 1;
                }
                next = next.wrapping_add(63 * 8);
            }
        }
    }
}

/// rcrt1.o replacement
///
/// This function searches the AUX entries in the initial stack `sp`, which are after
/// the argc/argv entries. It uses the AUX entries `AT_PHDR`, `AT_PHENT` and `AT_PHNUM`
/// to search its own elf headers for the `_DYNAMIC` header. With the address of the
/// `_DYNAMIC` header and the value of the `_DYNAMIC` symbol in `dynv` the offset can be
/// calculated from the elf sections to the real address the elf binary was loaded to and
/// `rcrt1::dyn_reloc()` can be called to correct the global offset tables.
///
/// Before relocation, generated code must avoid calls through the GOT.
/// On x86-64, a missing dynamic header, unsupported REL/RELA type or
/// nonempty PLT relocation table triggers an invalid-instruction trap.
///
/// # Safety
///
/// `sp` must point to the aligned, readable Linux initial stack, including
/// argc, argv, terminated environment and terminated auxiliary vector in
/// one allocation. AT_PHDR, AT_PHENT and AT_PHNUM must describe the mapped,
/// readable, aligned ELF64 program header array. `dynv` must be the runtime
/// address of its PT_DYNAMIC segment. The image must satisfy [`dyn_reloc`]'s
/// requirements and need only relative relocations. `pre_main` must be a
/// valid entry point once relocation completes.
#[inline(never)]
pub unsafe extern "C" fn rcrt(
    dynv: *const u64,
    sp: *const usize,
    pre_main: extern "C" fn() -> !,
) -> ! {
    use goblin::elf64::program_header::{ProgramHeader, PT_DYNAMIC};
    const AT_PHDR: usize = 3;
    const AT_PHENT: usize = 4;
    const AT_PHNUM: usize = 5;

    // skip the argc/argv entries on the stack
    let argc: usize = *sp;
    let argv = sp.add(1);
    let mut i = argc + 1;
    while *argv.add(i) != 0 {
        i += 1;
    }
    let auxv_ptr = argv.add(i + 1);

    // search the AUX entries
    let mut phnum: usize = 0;
    let mut phentsize: usize = 0;
    let mut ph: usize = 0;

    let mut i = 0;
    while *auxv_ptr.add(i) != 0 {
        match *auxv_ptr.add(i) {
            AT_PHDR => ph = *auxv_ptr.add(i + 1),
            AT_PHENT => phentsize = *auxv_ptr.add(i + 1),
            AT_PHNUM => phnum = *auxv_ptr.add(i + 1),
            _ => {}
        }
        if ph != 0 && phentsize != 0 && phnum != 0 {
            // found all we need
            break;
        }
        i += 2;
    }

    let mut ph = ph as *const ProgramHeader;
    let mut i = phnum;

    while i != 0 {
        // Search all ELF program headers for the `_DYNAMIC` section
        if (*ph).p_type == PT_DYNAMIC {
            // calculate the offset, where the elf binary got loaded
            let base = (dynv as u64).wrapping_sub((*ph).p_vaddr);

            inner_dyn_reloc::<true>(dynv, base);

            // Now call the `pre_main()` function and never return
            pre_main()
        }
        ph = (ph as usize + phentsize) as *const ProgramHeader;
        i -= 1;
    }

    startup_failed()
}

/// Macro for the _start entry point
///
/// # Examples
///
/// ```rust,ignore
/// #![no_std]
/// #![no_main]
///
/// use x86_64_linux_nolibc as std;
///
/// use std::println;
/// use std::process::{exit, Termination};
///
/// rcrt1::x86_64_linux_startup!(
///     fn _start() -> ! {
///         exit(main().report().to_i32())
///     }
/// );
///
/// #[panic_handler]
/// fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
///     exit(255)
/// }
///
/// fn main() -> Result<(), i32> {
///     println!("Hello World!");
///     Ok(())
/// }
/// ```
#[macro_export]
macro_rules! x86_64_linux_startup {
    (fn $name:ident() -> ! $code:block ) => {
        #[unsafe(no_mangle)]
        #[unsafe(naked)]
        pub unsafe extern "sysv64" fn $name() -> ! {
            extern "C" fn inner() -> ! {
                $code
            }

            // Call `rcrt1::rcrt` with the absolute address of the `_DYNAMIC` section
            // and the stack pointer and our `pre_main` function
            ::core::arch::naked_asm!(
                "lea    rdi, [rip + _DYNAMIC]",
                "mov    rsi, rsp",
                "lea    rdx, [rip + {INNER}]",
                // Linux provides 16-byte alignment. Push the return address
                // required by the SysV function ABI after saving the original rsp.
                "call   {RCRT}",

                RCRT = sym $crate::rcrt,
                INNER = sym inner,
            )
        }
    };
}
