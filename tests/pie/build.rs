// SPDX-License-Identifier: Apache-2.0

fn main() {
    println!("cargo:rustc-link-arg=-nostartfiles");
    println!("cargo:rustc-link-arg=-static-pie");
    if cfg!(feature = "relr") {
        println!("cargo:rustc-link-arg=-Wl,-z,pack-relative-relocs");
    }
}
