//! Caesar cipher and ROT13.

use super::support::shifted_letter;

/// Applies a Caesar cipher with an arbitrary number of positions.
///
/// Letters are shifted forward by `shift` positions (or backwards, if
/// negative) without leaving the alphabet; case and non-alphabetic characters
/// are preserved.
///
/// ```
/// use caduceo::crypto::ciphers::caesar_with_shift;
///
/// assert_eq!(caesar_with_shift("abc", 1), "bcd");
/// assert_eq!(caesar_with_shift("abc", -1), "zab");
/// ```
pub fn caesar_with_shift(text: &str, shift: i32) -> String {
    text.chars()
        .map(|character| shifted_letter(character, shift).unwrap_or(character))
        .collect()
}

/// Classic Caesar cipher (a shift of 3 positions).
///
/// See the [Caesar cipher](https://en.wikipedia.org/wiki/Caesar_cipher) for
/// more information.
///
/// ```
/// use caduceo::crypto::ciphers::caesar;
///
/// assert_eq!(caesar("ciao"), "fldr");
/// ```
pub fn caesar(text: &str) -> String {
    caesar_with_shift(text, 3)
}

/// Caesar cipher: historical alias of [`caesar`].
#[deprecated(since = "0.2.0", note = "use `caesar` instead")]
pub fn cesar(text: &str) -> String {
    caesar(text)
}

/// ROT13: shifts every letter by 13 positions.
///
/// Because 13 is half of 26, the same function both encrypts and decrypts.
/// See [ROT13](https://en.wikipedia.org/wiki/ROT13).
///
/// ```
/// use caduceo::crypto::ciphers::rot13;
///
/// assert_eq!(rot13("Hello, world!"), "Uryyb, jbeyq!");
/// assert_eq!(rot13("Uryyb, jbeyq!"), "Hello, world!");
/// ```
pub fn rot13(text: &str) -> String {
    caesar_with_shift(text, 13)
}
