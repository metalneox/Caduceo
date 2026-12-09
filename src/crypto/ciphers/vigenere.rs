//! Vigenère cipher.

use super::support::{letter_index, letter_with_case};
use crate::crypto::CipherError;

/// A validated Vigenère key with precomputed letter shifts.
///
/// Reusing the same key for many messages avoids recomputing the shifts on
/// every call. The same key is also reused by the Beaufort and Porta ciphers
/// through the [`beaufort`](VigenereKey::beaufort) and
/// [`porta`](VigenereKey::porta) methods.
///
/// ```
/// use caduceo::crypto::ciphers::VigenereKey;
///
/// let key = VigenereKey::new("verme").unwrap();
/// let encrypted = key.encrypt("rapportoimmediato");
///
/// assert_eq!(encrypted, "megbsmxfuqhiuueos");
/// assert_eq!(key.decrypt(&encrypted), "rapportoimmediato");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VigenereKey {
    shifts: Vec<u8>,
}

impl VigenereKey {
    /// Builds a key from a word, keeping only its ASCII letters.
    ///
    /// # Errors
    ///
    /// Returns [`CipherError::EmptyKey`] if `key` contains no ASCII letters.
    pub fn new(key: &str) -> Result<Self, CipherError> {
        let shifts: Vec<u8> = key
            .chars()
            .filter_map(letter_index)
            .map(|index| index as u8)
            .collect();

        if shifts.is_empty() {
            Err(CipherError::EmptyKey)
        } else {
            Ok(Self { shifts })
        }
    }

    /// Encrypts `text` with this key.
    ///
    /// Non-letter characters are preserved and do not advance the key.
    pub fn encrypt(&self, text: &str) -> String {
        self.transform(text, false)
    }

    /// Decrypts `text` with this key.
    ///
    /// Non-letter characters are preserved and do not advance the key.
    pub fn decrypt(&self, text: &str) -> String {
        self.transform(text, true)
    }

    /// Returns the precomputed letter shifts.
    ///
    /// Other polyalphabetic ciphers (Beaufort and Porta) reuse the same key.
    pub(crate) fn shifts(&self) -> &[u8] {
        &self.shifts
    }

    fn transform(&self, text: &str, decrypt: bool) -> String {
        let mut key_position = 0;
        let mut result = String::with_capacity(text.len());

        for character in text.chars() {
            let Some(index) = letter_index(character) else {
                result.push(character);
                continue;
            };

            let shift = self.shifts[key_position % self.shifts.len()] as i32;
            key_position += 1;

            let new_index = if decrypt {
                (index as i32 - shift).rem_euclid(26) as u32
            } else {
                (index as i32 + shift).rem_euclid(26) as u32
            };

            result.push(letter_with_case(character, new_index));
        }

        result
    }
}

/// Encrypts `text` with the Vigenère cipher using `key`.
///
/// The key advances only on letters: spaces and punctuation do not consume
/// positions.
///
/// See the [Vigenère cipher](https://en.wikipedia.org/wiki/Vigen%C3%A8re_cipher).
///
/// # Errors
///
/// Returns [`CipherError::EmptyKey`] if `key` contains no ASCII letters.
///
/// ```
/// use caduceo::crypto::ciphers::vigenere_crypt;
///
/// let encrypted = vigenere_crypt("rapportoimmediato", "verme").unwrap();
/// assert_eq!(encrypted, "megbsmxfuqhiuueos");
/// ```
pub fn vigenere_crypt(text: &str, key: &str) -> Result<String, CipherError> {
    Ok(VigenereKey::new(key)?.encrypt(text))
}

/// Decrypts `text` with the Vigenère cipher using `key`.
///
/// It is the inverse of [`vigenere_crypt`].
///
/// # Errors
///
/// Returns [`CipherError::EmptyKey`] if `key` contains no ASCII letters.
///
/// ```
/// use caduceo::crypto::ciphers::vigenere_decrypt;
///
/// let plain = vigenere_decrypt("megbsmxfuqhiuueos", "verme").unwrap();
/// assert_eq!(plain, "rapportoimmediato");
/// ```
pub fn vigenere_decrypt(text: &str, key: &str) -> Result<String, CipherError> {
    Ok(VigenereKey::new(key)?.decrypt(text))
}
