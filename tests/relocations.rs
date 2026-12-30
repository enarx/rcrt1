// SPDX-License-Identifier: Apache-2.0

#![cfg(target_arch = "x86_64")]

// Independent ELF64 values for the test images.
const DT_RELA: u64 = 7;
const DT_RELASZ: u64 = 8;
const DT_REL: u64 = 17;
const DT_RELSZ: u64 = 18;
const R_X86_64_RELATIVE: u32 = 8;

#[test]
fn packed_targets_and_full_width_types() {
    let relative = u64::from(R_X86_64_RELATIVE);
    let other = relative | (1 << 31);
    // Two REL entries followed by two RELA entries and packed data.
    let mut image = [
        81,
        relative,
        104,
        other,
        89,
        relative,
        (-7i64) as u64,
        112,
        other,
        1,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        17,
        19,
    ];
    let dynamic = [DT_REL, 0, DT_RELSZ, 32, DT_RELA, 32, DT_RELASZ, 48, 0, 0];
    let base = image.as_mut_ptr() as u64;
    // SAFETY: All table and target offsets are within image and disjoint.
    unsafe { rcrt1::dyn_reloc(dynamic.as_ptr(), base) };
    let bytes = image[10..13]
        .iter()
        .flat_map(|v| v.to_ne_bytes())
        .collect::<Vec<_>>();
    assert_eq!(bytes[0], 255);
    assert_eq!(bytes[1..9], (base - 1).to_ne_bytes());
    assert_eq!(bytes[9..17], (base - 7).to_ne_bytes());
    assert_eq!(bytes[17..], [255; 7]);
    assert_eq!(image[13..], [17, 19]);
}

#[test]
fn relr_bitmaps_advance_over_gaps_and_reset() {
    let mut image = [1u64; 140];
    // Address, first and last bits, empty bitmap, first bit, new address.
    image[..5].copy_from_slice(&[40, (1 << 63) | 3, 1, 3, 139 * 8]);
    let dynamic = [36, 0, 35, 40, 0, 0];
    let base = image.as_mut_ptr() as u64;
    // SAFETY: The first five words describe targets in the remaining words.
    unsafe { rcrt1::dyn_reloc(dynamic.as_ptr(), base) };
    for (i, &word) in image.iter().enumerate().skip(5) {
        let relocated = matches!(i, 5 | 6 | 68 | 132 | 139);
        assert_eq!(word, if relocated { base + 1 } else { 1 }, "word {i}");
    }
}

#[test]
fn size_without_table_does_not_select_image_base() {
    // A plausible REL entry at offset zero would modify the last word.
    let mut image = [16u64, 8, 42];
    let dynamic = [DT_RELSZ, 16, 0, 0];
    unsafe { rcrt1::dyn_reloc(dynamic.as_ptr(), image.as_mut_ptr() as u64) };
    assert_eq!(image[2], 42);
}
