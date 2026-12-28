use base_encode::from_str;

#[test]
fn from_str_rejects_non_ascii_with_matching_low_byte() {
    // Regression test for https://github.com/janispritzkau/rust-base-encode/issues/3
    // U+0130 low byte 0x30 == '0', U+0131 low byte 0x31 == '1', U+0132 low byte 0x32 == '2'.
    let digits = b"0123456789";
    assert_eq!(from_str("İ", 10, digits), None);
    assert_eq!(from_str("ı", 10, digits), None);
    assert_eq!(from_str("Ĳ5", 10, digits), None);
    assert_eq!(from_str("x", 10, digits), None);
}

#[test]
fn from_str_accepts_ascii_digits() {
    let digits = b"0123456789";
    assert_eq!(from_str("255", 10, digits), Some(vec![0xff]));
    assert_eq!(from_str("0", 10, digits), Some(vec![0]));
}
