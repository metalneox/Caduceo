//! Porta cipher.

use super::support::{letter_index, letter_with_case};
use super::vigenere::VigenereKey;
use crate::crypto::CipherError;

/// Applies the reciprocal Porta transformation.
fn transform(text: &str, key: &VigenereKey) -> String {
    let shifts = key.shifts();
    let mut key_position = 0;
    let mut result = String::with_capacity(text.len());

    for character in text.chars() {
        let Some(index) = letter_index(character) else {
            result.push(character);
            continue;
        };

        // Two consecutive key letters select the same table.
        let table = u32::from(shifts[key_position % shifts.len()]) / 2;
        key_position += 1;

        let new_index = if index < 13 {
            13 + (index + table) % 13
        } else {
            (index + 13 - table) % 13
        };

        result.push(letter_with_case(character, new_index));
    }

    result
}

/// Encrypts or decrypts `text` with the Porta cipher using `key`.
///
/// The cipher is reciprocal, so the same function both encrypts and decrypts.
/// Key letter pairs select the same table (`a`/`b`, `c`/`d`, ...). Case is
/// preserved and non-letter characters are left untouched; they do not advance
/// the key.
///
/// See the [Porta cipher](https://en.wikipedia.org/wiki/Porta_cipher).
///
/// # Errors
///
/// Returns [`CipherError::EmptyKey`] if `key` contains no ASCII letters.
///
/// ```
/// use caduceo::crypto::ciphers::porta;
///
/// let encrypted = porta("DEFENDTHEEASTWALLOFTHECASTLE", "FORTIFICATION").unwrap();
/// assert_eq!(encrypted, "SYNNJSCVRNRLAHUTUKUCVRYRLANY");
/// assert_eq!(
///     porta(&encrypted, "FORTIFICATION").unwrap(),
///     "DEFENDTHEEASTWALLOFTHECASTLE"
/// );
/// ```
pub fn porta(text: &str, key: &str) -> Result<String, CipherError> {
    Ok(transform(text, &VigenereKey::new(key)?))
}

impl VigenereKey {
    /// Encrypts or decrypts `text` with the Porta cipher.
    ///
    /// The cipher is reciprocal, so calling this method twice with the same key
    /// returns the original text.
    ///
    /// ```
    /// use caduceo::crypto::ciphers::VigenereKey;
    ///
    /// let key = VigenereKey::new("FORTIFICATION").unwrap();
    /// let encrypted = key.porta("DEFENDTHEEASTWALLOFTHECASTLE");
    ///
    /// assert_eq!(encrypted, "SYNNJSCVRNRLAHUTUKUCVRYRLANY");
    /// assert_eq!(key.porta(&encrypted), "DEFENDTHEEASTWALLOFTHECASTLE");
    /// ```
    pub fn porta(&self, text: &str) -> String {
        transform(text, self)
    }
}
