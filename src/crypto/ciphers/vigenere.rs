//! Cifrario di Vigenère.

use super::support::{letter_index, letter_with_case};

/// Estrae gli spostamenti (0..26) dalle lettere della chiave.
///
/// I caratteri che non sono lettere ASCII vengono ignorati.
fn key_shifts(key: &str) -> Vec<u32> {
    key.chars().filter_map(letter_index).collect()
}

/// Applica il cifrario di Vigenère con il segno indicato.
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

/// Cifra `text` con il cifrario di Vigenère usando `key`.
///
/// La chiave avanza solo sulle lettere del testo: spazi e punteggiatura non
/// consumano posizioni. Se la chiave non contiene lettere, il testo viene
/// restituito invariato.
///
/// Vedi [Vigenère cipher](https://it.wikipedia.org/wiki/Cifrario_di_Vigen%C3%A8re).
///
/// ```
/// use caduceo::crypto::ciphers::vigenere_crypt;
///
/// assert_eq!(vigenere_crypt("rapportoimmediato", "verme"), "megbsmxfuqhiuueos");
/// ```
pub fn vigenere_crypt(text: &str, key: &str) -> String {
    transform(text, key, false)
}

/// Decifra `text` con il cifrario di Vigenère usando `key`.
///
/// È l'inverso di [`vigenere_crypt`].
///
/// ```
/// use caduceo::crypto::ciphers::vigenere_decrypt;
///
/// assert_eq!(vigenere_decrypt("megbsmxfuqhiuueos", "verme"), "rapportoimmediato");
/// ```
pub fn vigenere_decrypt(text: &str, key: &str) -> String {
    transform(text, key, true)
}
