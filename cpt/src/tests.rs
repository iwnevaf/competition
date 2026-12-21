use super::size_warning;

#[test]
fn warns_only_above_limit() {
    assert!(size_warning(65535, 65535).is_none());
    assert!(size_warning(65536, 65535).is_some());
}
