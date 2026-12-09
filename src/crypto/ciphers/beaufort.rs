//! Beaufort cipher.

use super::support::{letter_index, letter_with_case};
use super::vigenere::VigenereKey;
use crate::crypto::CipherError;

/// Applies the reciprocal Beaufort transformation.
fn transform(text: &str, key: &VigenereKey) -> String {
    let shifts = key.shifts();
    let mut key_position = 0;
    let mut result = String::with_capacity(text.len());

    for character in text.chars() {
        let Some(index) = letter_index(character) else {
            result.push(character);
            continue;
        };

        let shift = u32::from(shifts[key_position % shifts.len()]);
        key_position += 1;

        // Beaufort: C = (K - P) mod 26, which is also its own inverse.
        let new_index = (shift + 26 - index) % 26;
        result.push(letter_with_case(character, new_index));
    }

    result
}

/// Encrypts or decrypts `text` with the Beaufort cipher using `key`.
///
/// The cipher is reciprocal, so the same function both encrypts and decrypts.
/// Case is preserved and non-letter characters are left untouched; they do not
/// advance the key.
///
/// See the [Beaufort cipher](https://en.wikipedia.org/wiki/Beaufort_cipher).
///
/// # Errors
///
/// Returns [`CipherError::EmptyKey`] if `key` contains no ASCII letters.
///
/// ```
/// use caduceo::crypto::ciphers::beaufort;
///
/// let encrypted = beaufort("DEFENDTHEEASTWALLOFTHECASTLE", "FORTIFICATION").unwrap();
/// assert_eq!(encrypted, "CKMPVCPVWPIWUJOGIUAPVWRIWUUK");
/// assert_eq!(
///     beaufort(&encrypted, "FORTIFICATION").unwrap(),
///     "DEFENDTHEEASTWALLOFTHECASTLE"
/// );
/// ```
pub fn beaufort(text: &str, key: &str) -> Result<String, CipherError> {
    Ok(transform(text, &VigenereKey::new(key)?))
}

impl VigenereKey {
    /// Encrypts or decrypts `text` with the Beaufort cipher.
    ///
    /// The cipher is reciprocal, so calling this method twice with the same key
    /// returns the original text.
    ///
    /// ```
    /// use caduceo::crypto::ciphers::VigenereKey;
    ///
    /// let key = VigenereKey::new("FORTIFICATION").unwrap();
    /// let encrypted = key.beaufort("DEFENDTHEEASTWALLOFTHECASTLE");
    ///
    /// assert_eq!(encrypted, "CKMPVCPVWPIWUJOGIUAPVWRIWUUK");
    /// assert_eq!(key.beaufort(&encrypted), "DEFENDTHEEASTWALLOFTHECASTLE");
    /// ```
    pub fn beaufort(&self, text: &str) -> String {
        transform(text, self)
    }
}
