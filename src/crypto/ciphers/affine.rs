//! Cifrario affine.

use super::support::{letter_index, letter_with_case};

/// Calcola l'inverso moltiplicativo di `value` modulo `modulus`.
fn modular_inverse(value: i32, modulus: i32) -> Option<i32> {
    let value = value.rem_euclid(modulus);
    (1..modulus).find(|candidate| (value * candidate).rem_euclid(modulus) == 1)
}

/// Applica una trasformazione affine alle sole lettere ASCII.
fn transform(text: &str, mut map: impl FnMut(u32) -> u32) -> String {
    text.chars()
        .map(|character| match letter_index(character) {
            Some(index) => letter_with_case(character, map(index)),
            None => character,
        })
        .collect()
}

/// Cifra `text` con il cifrario affine usando la chiave `(a, b)`.
///
/// La trasformazione è `E(x) = (a * x + b) mod 26`, dove `x` è la posizione
/// della lettera nell'alfabeto. Per una cifratura reversibile `a` deve essere
/// coprimo con 26 (ad esempio 1, 3, 5, 7, 9, 11, 15, 17, 19, 21, 23, 25).
///
/// Vedi [Affine cipher](https://it.wikipedia.org/wiki/Cifrario_affine).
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

/// Decifra `text` con il cifrario affine usando la stessa chiave `(a, b)`
/// impiegata per cifrare.
///
/// # Panics
///
/// Va in panico se `a` non è coprimo con 26, perché in quel caso la chiave non
/// è invertibile e il testo non può essere decifrato.
///
/// ```
/// use caduceo::crypto::ciphers::affine_decrypt;
///
/// assert_eq!(affine_decrypt((5, 8), "swia"), "ciao");
/// assert_eq!(affine_decrypt((5, 8), "SWIA"), "CIAO");
/// ```
pub fn affine_decrypt((a, b): (i32, i32), text: &str) -> String {
    let inverse = modular_inverse(a, 26).expect("la chiave affine deve essere coprima con 26");
    transform(text, |index| {
        (i64::from(inverse) * (i64::from(index) - i64::from(b))).rem_euclid(26) as u32
    })
}
