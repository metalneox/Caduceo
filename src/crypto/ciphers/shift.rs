//! Cifrario di Cesare e ROT13.

use super::support::shifted_letter;

/// Applica un cifrario di Cesare con un numero arbitrario di posizioni.
///
/// Le lettere vengono spostate in avanti di `shift` posizioni (o indietro, se
/// negativo) senza uscire dall'alfabeto; il caso e i caratteri non alfabetici
/// vengono preservati.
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

/// Cifrario di Cesare classico (spostamento di 3 posizioni).
///
/// Per maggiori informazioni vedi
/// [Caesar cipher](https://it.wikipedia.org/wiki/Cifrario_di_Cesare).
///
/// ```
/// use caduceo::crypto::ciphers::caesar;
///
/// assert_eq!(caesar("ciao"), "fldr");
/// ```
pub fn caesar(text: &str) -> String {
    caesar_with_shift(text, 3)
}

/// Cifrario di Cesare: alias storico di [`caesar`].
#[deprecated(since = "0.2.0", note = "usa `caesar` al suo posto")]
pub fn cesar(text: &str) -> String {
    caesar(text)
}

/// ROT13: sposta ogni lettera di 13 posizioni.
///
/// Poiché 13 è la metà di 26, la stessa funzione cifra e decifra.
/// Vedi [ROT13](https://it.wikipedia.org/wiki/ROT13).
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
