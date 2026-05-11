extern crate prolog_unicode;

use prolog_unicode::general_category;

#[test]
fn some() {
    let count = (0..=char::MAX as u32)
        .filter_map(|code| char::try_from(code).ok())
        .filter(|&c| general_category(c).is_some())
        .count();
    assert_eq!(count, 297334);
}

#[test]
fn none() {
    let count = (0..=char::MAX as u32)
        .filter_map(|code| char::try_from(code).ok())
        .filter(|&c| general_category(c).is_none())
        .count();
    assert_eq!(count, 814730);
}
