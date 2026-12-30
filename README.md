[![Workflow Status](https://github.com/enarx/rcrt1/workflows/test/badge.svg)](https://github.com/enarx/rcrt1/actions?query=workflow%3A%22test%22)
[![Average time to resolve an issue](https://isitmaintained.com/badge/resolution/enarx/rcrt1.svg)](https://isitmaintained.com/project/enarx/rcrt1 "Average time to resolve an issue")
[![Percentage of issues still open](https://isitmaintained.com/badge/open/enarx/rcrt1.svg)](https://isitmaintained.com/project/enarx/rcrt1 "Percentage of issues still open")
![Maintenance](https://img.shields.io/badge/maintenance-activly--developed-brightgreen.svg)

# rcrt1

## Overview
rcrt1 is a Rust library developed by the Enarx project for relocating ELF dynamic symbols. It serves as a replacement for the traditional C runtime (crt1) and handles the crucial task of properly loading and relocating ELF binaries at runtime, specifically focusing on relocating dynamic symbols.

## Core Functionality
- **Dynamic Relocation**: Provides functionality to relocate ELF dynamic symbols in a static Position Independent Executable (PIE)
- **No Standard Library**: Operates as a `no_std` crate, making it suitable for system-level programming without relying on the Rust standard library
- **ELF Support**: Reads ELF64 headers and relocation records without external dependencies
- **x86_64 Focus**: Primarily targets x86_64 architecture, with specific handling for x86_64 relative relocations

## Key Components
1. **Dynamic Symbol Relocation**: The `dyn_reloc` function handles the relocation of dynamic symbols by applying base address offsets
2. **Runtime Initialization**: The `rcrt` function serves as a replacement for the traditional `crt1.o`, handling initial program setup from the stack pointer
3. **Startup Macro**: Provides a convenient `x86_64_linux_startup!` macro for defining the program entry point

## Technical Details
- Handles REL, RELA and packed RELR relative relocations for ELF64 binaries
- Works with Position Independent Executables (PIEs)
- Requires specific compiler optimizations in the binary's Cargo.toml for correct operation
- Manages program headers and the `_DYNAMIC` section to calculate load offsets
- Uses naked functions and assembly for low-level operations

## Usage Requirements
When using this crate, specific compiler optimizations must be set in the binary's Cargo.toml:
```toml
[profile.dev.package.rcrt1]
opt-level = 3
debug-assertions = false
overflow-checks = false
```

Startup runs before the global offset table is usable. Keep the relocation
code optimized so it can run without indirect calls through that table.
The startup macro requires a self-contained x86-64 Linux static PIE.
It traps on unsupported REL or RELA types and nonempty PLT relocation
tables. The lower-level `dyn_reloc` helper leaves other types to its caller.
Both interfaces assume a trusted, well-formed image.

## Testing

Run `cargo test` for the relocation tests. On x86-64 Linux, run the
standalone static PIE to check stack alignment and relocation of a static
pointer through the actual process entry point.

```sh
cargo run --manifest-path tests/pie/Cargo.toml --target-dir target/pie
cargo run --manifest-path tests/pie/Cargo.toml --target-dir target/pie --release
```

## Size and startup measurements

To optimize startup code for size, add this override to the consuming
workspace's root Cargo.toml. Cargo ignores profiles defined in dependencies.

```toml
[profile.release.package.rcrt1]
opt-level = "z"
```

With a compatible linker and a GCC-style driver, pass
`-C link-arg=-Wl,-z,pack-relative-relocs` when linking the static PIE
to pack relative relocations. Smaller relocation tables may leave the
file size unchanged or increase it due to section alignment and metadata.

The test binary uses the size override in release builds. Compare ordinary
and packed relocations with Python 3.8 or newer on x86-64 Linux.

```sh
cargo build --manifest-path tests/pie/Cargo.toml --release --target-dir target/pie
cargo build --manifest-path tests/pie/Cargo.toml --release --target-dir target/packed --features relr
python3 scripts/startup.py target/pie/release/startup-test target/packed/release/startup-test
```

The benchmark alternates binaries for 1,000 warm launches each. Times
include process creation, startup, the test body, exit and parent overhead.
Use the results for end-to-end comparisons only.
