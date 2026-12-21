use caduceo::utils::string_manipulation::{brackets_are_balanced, remove_whitespace, roman_to_int};

#[test]
fn balanced_brackets() {
    assert!(brackets_are_balanced(""));
    assert!(brackets_are_balanced("ciao"));
    assert!(brackets_are_balanced("({[]})"));
    assert!(brackets_are_balanced("(a[b]{c})"));
}

#[test]
fn unbalanced_brackets() {
    assert!(!brackets_are_balanced("("));
    assert!(!brackets_are_balanced(")"));
    assert!(!brackets_are_balanced("([)]"));
    assert!(!brackets_are_balanced("((("));
    assert!(!brackets_are_balanced("(()"));
}

#[test]
fn remove_whitespace_removes_every_kind_of_space() {
    assert_eq!(remove_whitespace(" c i a o \n\t"), "ciao");
    assert_eq!(remove_whitespace("già   fatto"), "giàfatto");
}

#[test]
fn roman_to_int_single_symbols() {
    assert_eq!(roman_to_int("I".to_string()), 1);
    assert_eq!(roman_to_int("V".to_string()), 5);
    assert_eq!(roman_to_int("X".to_string()), 10);
    assert_eq!(roman_to_int("L".to_string()), 50);
    assert_eq!(roman_to_int("C".to_string()), 100);
    assert_eq!(roman_to_int("D".to_string()), 500);
    assert_eq!(roman_to_int("M".to_string()), 1000);
}

#[test]
fn roman_to_int_additive_notation() {
    assert_eq!(roman_to_int("III".to_string()), 3);
    assert_eq!(roman_to_int("VII".to_string()), 7);
    assert_eq!(roman_to_int("XXVII".to_string()), 27);
    assert_eq!(roman_to_int("LVIII".to_string()), 58);
    assert_eq!(roman_to_int("DCCC".to_string()), 800);
}

#[test]
fn roman_to_int_subtractive_notation() {
    assert_eq!(roman_to_int("IV".to_string()), 4);
    assert_eq!(roman_to_int("IX".to_string()), 9);
    assert_eq!(roman_to_int("XL".to_string()), 40);
    assert_eq!(roman_to_int("XC".to_string()), 90);
    assert_eq!(roman_to_int("CD".to_string()), 400);
    assert_eq!(roman_to_int("CM".to_string()), 900);
}

#[test]
fn roman_to_int_compound_numbers() {
    assert_eq!(roman_to_int("XIV".to_string()), 14);
    assert_eq!(roman_to_int("XLII".to_string()), 42);
    assert_eq!(roman_to_int("CDXLIV".to_string()), 444);
    assert_eq!(roman_to_int("MCMXCIV".to_string()), 1994);
    assert_eq!(roman_to_int("MMXXIV".to_string()), 2024);
    assert_eq!(roman_to_int("MMMCMXCIX".to_string()), 3999);
}

#[test]
fn roman_to_int_empty_string_is_zero() {
    assert_eq!(roman_to_int(String::new()), 0);
}

#[test]
#[should_panic(expected = "carattere romano non valido")]
fn roman_to_int_panics_on_invalid_letter() {
    roman_to_int("XYZ".to_string());
}

#[test]
#[should_panic(expected = "carattere romano non valido")]
fn roman_to_int_panics_on_lowercase_letters() {
    roman_to_int("xiv".to_string());
}

#[test]
#[should_panic(expected = "carattere romano non valido")]
fn roman_to_int_panics_on_digits_and_spaces() {
    roman_to_int("X IV".to_string());
}
