//! Standard Bag list quantity column (BagListMenuItemPrintFunc).

/// Window left 11 tiles plus the original local x=0x6e.
pub(crate) const X: i32 = 11 * 8 + 0x6e;

/// ConvertIntToDecimalStringN(RIGHT_ALIGN, 3), prefixed by the native ×.
/// Imported u16 quantities above 999 keep the original '?' digit behavior.
pub(crate) fn text(count: u16) -> String {
    let mut out = String::with_capacity(5);
    out.push('×');
    let mut remaining = count;
    let mut writing = false;
    for power in [100, 10, 1] {
        let digit = remaining / power;
        remaining %= power;
        if writing || digit != 0 || power == 1 {
            writing = true;
            out.push(if digit <= 9 {
                char::from(b'0' + digit as u8)
            } else {
                '?'
            });
        } else {
            out.push(' ');
        }
    }
    out
}

pub(crate) fn visible(key_pocket: bool, importance: Option<u8>) -> bool {
    // Unknown imported names retain their old quantity display. All 375
    // native catalogue entries have independently verified importance.
    !key_pocket && importance.unwrap_or(0) == 0
}

#[cfg(test)]
#[path = "../../../../assets/recreation-mailbox/tests/bag_quantity_original.rs"]
mod original_tests;
