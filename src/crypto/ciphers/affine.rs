//! Affine cipher.

use super::support::{letter_index, letter_with_case};
use crate::crypto::CipherError;

/// A validated affine cipher key.
///
/// The constructor normalizes `a` and `b` modulo 26 and precomputes the
/// modular inverse used for decryption, so invalid keys cannot reach the
/// encryption/decryption functions.
///
/// ```
/// use caduceo::crypto::ciphers::AffineKey;
///
/// let key = AffineKey::new(5, 8).unwrap();
/// let encrypted = key.encrypt("ciao");
///
/// assert_eq!(encrypted, "swia");
/// assert_eq!(key.decrypt(&encrypted), "ciao");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AffineKey {
    a: u8,
    b: u8,
    inverse: u8,
}

impl AffineKey {
    /// Builds and validates an affine key `(a, b)`.
    ///
    /// # Errors
    ///
    /// Returns [`CipherError::InvalidAffineKey`] if `a` is not coprime with 26.
    pub fn new(a: i32, b: i32) -> Result<Self, CipherError> {
        let a = a.rem_euclid(26) as u8;
        let b = b.rem_euclid(26) as u8;
        let inverse = modular_inverse(i32::from(a), 26).ok_or(CipherError::InvalidAffineKey)? as u8;

        Ok(Self { a, b, inverse })
    }

    /// Encrypts `text` with this key.
    ///
    /// The transformation is `E(x) = (a * x + b) mod 26`. Non-letter
    /// characters are preserved.
    pub fn encrypt(&self, text: &str) -> String {
        transform(text, |index| {
            (u32::from(self.a) * index + u32::from(self.b)) % 26
        })
    }

    /// Decrypts `text` with this key.
    ///
    /// Non-letter characters are preserved.
    pub fn decrypt(&self, text: &str) -> String {
        transform(text, |index| {
            (u32::from(self.inverse) * ((index + 26 - u32::from(self.b)) % 26)) % 26
        })
    }
}

/// Computes the multiplicative inverse of `value` modulo `modulus`.
fn modular_inverse(value: i32, modulus: i32) -> Option<i32> {
    let value = value.rem_euclid(modulus);
    (1..modulus).find(|candidate| (value * candidate).rem_euclid(modulus) == 1)
}

/// Applies an affine transformation to ASCII letters only.
fn transform(text: &str, mut map: impl FnMut(u32) -> u32) -> String {
    let mut result = String::with_capacity(text.len());

    for character in text.chars() {
        match letter_index(character) {
            Some(index) => result.push(letter_with_case(character, map(index))),
            None => result.push(character),
        }
    }

    result
}

/// Encrypts `text` with the affine cipher using the `(a, b)` key.
///
/// See the [Affine cipher](https://en.wikipedia.org/wiki/Affine_cipher) for
/// more information.
///
/// # Errors
///
/// Returns [`CipherError::InvalidAffineKey`] if `a` is not coprime with 26.
///
/// ```
/// use caduceo::crypto::ciphers::affine_crypt;
///
/// let encrypted = affine_crypt("ciao", (5, 8)).unwrap();
/// assert_eq!(encrypted, "swia");
/// ```
pub fn affine_crypt(text: &str, key: (i32, i32)) -> Result<String, CipherError> {
    Ok(AffineKey::new(key.0, key.1)?.encrypt(text))
}

/// Decrypts `text` with the affine cipher using the same `(a, b)` key that was
/// used to encrypt it.
///
/// # Errors
///
/// Returns [`CipherError::InvalidAffineKey`] if `a` is not coprime with 26.
///
/// ```
/// use caduceo::crypto::ciphers::affine_decrypt;
///
/// let plain = affine_decrypt("swia", (5, 8)).unwrap();
/// assert_eq!(plain, "ciao");
/// ```
pub fn affine_decrypt(text: &str, key: (i32, i32)) -> Result<String, CipherError> {
    Ok(AffineKey::new(key.0, key.1)?.decrypt(text))
}
