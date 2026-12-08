//! Affine cipher.

use super::support::{letter_index, letter_with_case};

/// Computes the multiplicative inverse of `value` modulo `modulus`.
fn modular_inverse(value: i32, modulus: i32) -> Option<i32> {
    let value = value.rem_euclid(modulus);
    (1..modulus).find(|candidate| (value * candidate).rem_euclid(modulus) == 1)
}

/// Applies an affine transformation to ASCII letters only.
fn transform(text: &str, mut map: impl FnMut(u32) -> u32) -> String {
    text.chars()
        .map(|character| match letter_index(character) {
            Some(index) => letter_with_case(character, map(index)),
            None => character,
        })
        .collect()
}

/// Encrypts `text` with the affine cipher using the `(a, b)` key.
///
/// The transformation is `E(x) = (a * x + b) mod 26`, where `x` is the
/// position of the letter in the alphabet. For a reversible cipher `a` must be
/// coprime with 26 (for example 1, 3, 5, 7, 9, 11, 15, 17, 19, 21, 23, 25).
///
/// See the [Affine cipher](https://en.wikipedia.org/wiki/Affine_cipher).
///
/// ```
/// use caduceo::crypto::ciphers::affine_crypt;
///
/// assert_eq!(affine_crypt((5, 8), "ciao"), "swia");
/// assert_eq!(affine_crypt((5, 8), "CIAO"), "SWIA");
/// ```
pub fn affine_crypt((a, b): (i32, i32), text: &str) -> String {
    transform(text, |index| {
        (i64::from(a) * i64::from(index) + i64::from(b)).rem_euclid(26) as u32
    })
}

/// Decrypts `text` with the affine cipher using the same `(a, b)` key that was
/// used to encrypt it.
///
/// # Panics
///
/// Panics if `a` is not coprime with 26, because in that case the key is not
/// invertible and the text cannot be decrypted.
///
/// ```
/// use caduceo::crypto::ciphers::affine_decrypt;
///
/// assert_eq!(affine_decrypt((5, 8), "swia"), "ciao");
/// assert_eq!(affine_decrypt((5, 8), "SWIA"), "CIAO");
/// ```
pub fn affine_decrypt((a, b): (i32, i32), text: &str) -> String {
    let inverse = modular_inverse(a, 26).expect("affine key must be coprime with 26");
    transform(text, |index| {
        (i64::from(inverse) * (i64::from(index) - i64::from(b))).rem_euclid(26) as u32
    })
}
