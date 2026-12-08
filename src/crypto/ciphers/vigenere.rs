//! Vigenère cipher.

use super::support::{letter_index, letter_with_case};

/// Extracts the shifts (`0..26`) from the letters of the key.
///
/// Characters that are not ASCII letters are ignored.
fn key_shifts(key: &str) -> Vec<u32> {
    key.chars().filter_map(letter_index).collect()
}

/// Applies the Vigenère cipher with the given direction.
fn transform(text: &str, key: &str, decrypt: bool) -> String {
    let shifts = key_shifts(key);
    if shifts.is_empty() {
        return text.to_string();
    }

    let mut key_position = 0;
    text.chars()
        .map(|character| {
            let Some(index) = letter_index(character) else {
                return character;
            };

            let shift = shifts[key_position % shifts.len()] as i32;
            key_position += 1;

            let new_index = if decrypt {
                (index as i32 - shift).rem_euclid(26) as u32
            } else {
                (index as i32 + shift) as u32
            };

            letter_with_case(character, new_index)
        })
        .collect()
}

/// Encrypts `text` with the Vigenère cipher using `key`.
///
/// The key advances only on letters: spaces and punctuation do not consume
/// positions. If the key contains no letters, the text is returned unchanged.
///
/// See the [Vigenère cipher](https://en.wikipedia.org/wiki/Vigen%C3%A8re_cipher).
///
/// ```
/// use caduceo::crypto::ciphers::vigenere_crypt;
///
/// assert_eq!(vigenere_crypt("rapportoimmediato", "verme"), "megbsmxfuqhiuueos");
/// ```
pub fn vigenere_crypt(text: &str, key: &str) -> String {
    transform(text, key, false)
}

/// Decrypts `text` with the Vigenère cipher using `key`.
///
/// It is the inverse of [`vigenere_crypt`].
///
/// ```
/// use caduceo::crypto::ciphers::vigenere_decrypt;
///
/// assert_eq!(vigenere_decrypt("megbsmxfuqhiuueos", "verme"), "rapportoimmediato");
/// ```
pub fn vigenere_decrypt(text: &str, key: &str) -> String {
    transform(text, key, true)
}
