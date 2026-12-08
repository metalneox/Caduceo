use caduceo::math::number_theory::{collatz_steps, is_armstrong_number};

#[test]
fn collatz_counts_the_steps_to_reach_one() {
    assert_eq!(collatz_steps(0), None);
    assert_eq!(collatz_steps(1), Some(0));
    assert_eq!(collatz_steps(2), Some(1));
    assert_eq!(collatz_steps(6), Some(8));
    assert_eq!(collatz_steps(27), Some(111));
}

#[test]
fn collatz_returns_none_on_overflow() {
    assert_eq!(collatz_steps(u64::MAX), None);
}

#[test]
fn armstrong_numbers() {
    assert!(is_armstrong_number(0));
    assert!(is_armstrong_number(1));
    assert!(is_armstrong_number(153));
    assert!(is_armstrong_number(370));
    assert!(is_armstrong_number(371));
    assert!(is_armstrong_number(9474));
}

#[test]
fn non_armstrong_numbers() {
    assert!(!is_armstrong_number(10));
    assert!(!is_armstrong_number(100));
    assert!(!is_armstrong_number(154));
}
