/// `bytes` in decimal units, as the old `formatSize`: whole bytes under 1000, then KB, MB and GB to one decimal with a
/// trailing `.0` dropped. Decimal units agree with the host's 100,000,000-byte limit.
///
/// The tenths round half up on exact integers. The old code rounded the floating-point quotient with `toFixed`, which
/// can differ for a quotient that floating point stores just below a half (1,150 bytes read "1.1 KB" there and "1.2 KB"
/// here); every size its tests pinned reads the same.
pub(crate) fn format_size(bytes: u64) -> String {
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    let (unit, suffix) = if bytes < 1_000_000 {
        (1_000_u64, "KB")
    } else if bytes < 1_000_000_000 {
        (1_000_000, "MB")
    } else {
        (1_000_000_000, "GB")
    };
    let tenths = (u128::from(bytes) * 20 + u128::from(unit)) / (u128::from(unit) * 2);
    match tenths % 10 {
        0 => format!("{} {suffix}", tenths / 10),
        tenth => format!("{}.{tenth} {suffix}", tenths / 10),
    }
}

/// A file should read the same on hover and mid-transfer, including at a half-tenth and at each change of unit.
#[test]
fn decimal_sizes_round_half_up_and_omit_whole_tenths() {
    assert_eq!(format_size(0), "0 B");
    assert_eq!(format_size(999), "999 B");
    assert_eq!(format_size(1000), "1 KB");
    assert_eq!(format_size(1150), "1.2 KB");
    assert_eq!(format_size(1_000_000), "1 MB");
    assert_eq!(format_size(1_000_000_000), "1 GB");
}
