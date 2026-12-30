// SPDX-License-Identifier: Apache-2.0

#![cfg(all(target_arch = "x86_64", target_os = "linux"))]

// Compile the entry point without replacing the test harness's _start.
rcrt1::x86_64_linux_startup!(
    fn test_start() -> ! {
        loop {
            core::hint::spin_loop();
        }
    }
);
