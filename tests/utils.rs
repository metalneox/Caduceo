use caduceo::utils::string_manipulation::{brackets_are_balanced, remove_whitespace};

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
