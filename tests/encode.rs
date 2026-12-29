use base_encode::{decode, encode, from_str, to_string};

#[test]
fn empty_input() {
    assert_eq!(encode(&[], 10), []);
    assert_eq!(decode(&[], 10), Some(vec![]));
    assert_eq!(to_string(&[], 10, b"0123456789"), Some(String::new()));
    assert_eq!(from_str("", 10, b"0123456789"), Some(vec![]));
}

#[test]
fn only_zeros() {
    // More than 4 bytes need more than one internal digit.
    for len in 1..=12 {
        let zeros = vec![0; len];
        assert_eq!(encode(&zeros, 10), zeros);
        assert_eq!(decode(&zeros, 10), Some(zeros));
    }
}

#[test]
fn round_trip_with_leading_zeros() {
    for zeros in 0..=9 {
        for base in 2..=255 {
            let mut data = vec![0; zeros];
            data.extend_from_slice(&[1, 0, 0, 255, 0, 128, 0]);
            assert_eq!(decode(&encode(&data, base), base), Some(data));
        }
    }
}
