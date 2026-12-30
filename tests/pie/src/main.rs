// SPDX-License-Identifier: Apache-2.0

#![no_std]
#![no_main]

static VALUE: u8 = 42;
static POINTER: &u8 = &VALUE;

rcrt1::x86_64_linux_startup!(
    fn _start() -> ! {
        let buf = [0u128];
        if core::hint::black_box(buf.as_ptr()) as usize % 16 != 0 {
            exit(1);
        }
        let ptr = *core::hint::black_box(&POINTER);
        if !core::ptr::eq(ptr, &VALUE) {
            exit(2);
        }
        exit(0)
    }
);

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    exit(3)
}

fn exit(code: i32) -> ! {
    unsafe {
        core::arch::asm!("syscall", in("rax") 60, in("edi") code, options(noreturn));
    }
}
