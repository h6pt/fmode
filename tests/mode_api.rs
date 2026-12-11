use fmode::error::ModeError;
use fmode::mode::FileMode;

#[test]
fn umask_clears_group_and_other_write() {
    let mode = FileMode::parse("0666").expect("valid mode");
    assert_eq!(mode.masked(0o022).octal(), "644");
}

#[test]
fn special_bits_survive_masking() {
    let mode = FileMode::parse("4755").expect("valid mode");
    assert_eq!(mode.masked(0o022).octal(), "4755");
    assert_eq!(mode.special_flags(), "setuid");
}

#[test]
fn mismatched_check_is_visible_in_bits() {
    let expected = FileMode::parse("755").expect("valid mode");
    let actual = FileMode::parse("644").expect("valid mode");
    assert_ne!(expected.bits(), actual.bits());
    assert_eq!(actual.symbolic(), "rw-r--r--");
}

#[test]
fn invalid_digit_round_trips_through_the_error() {
    let error = FileMode::parse("75a").unwrap_err();
    assert_eq!(error, ModeError::InvalidDigit { ch: 'a', index: 2 });
    assert_eq!(error.to_string(), "invalid digit 'a' at position 2");
}
