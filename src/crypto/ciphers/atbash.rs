//! Cifrari Atbash e Carbonaro, basati sulla sostituzione dell'alfabeto.

use super::support::substitute;

/// Alfabeto italiano di 21 lettere usato da Atbash e Carbonaro.
const ALPHABET: &str = "abcdefghilmnopqrstuvz";

/// Alfabeto cifrato del cifrario Carbonaro.
const CARBONARO_ALPHABET: &str = "opgtivchernmabqlzdufs";

/// Cifrario Atbash: sostituisce ogni lettera con la corrispondente
/// nell'alfabeto invertito.
///
/// Vedi [Atbash](https://it.wikipedia.org/wiki/Atbash).
///
/// ```
/// use caduceo::crypto::ciphers::atbash;
///
/// assert_eq!(atbash("ciao"), "uozi");
/// ```
pub fn atbash(text: &str) -> String {
    let reversed: String = ALPHABET.chars().rev().collect();
    substitute(text, ALPHABET, &reversed)
}

/// Cifrario Carbonaro, usato dai Carbonari nell'Ottocento.
///
/// Vedi [Carbonari](https://it.wikipedia.org/wiki/Carbonari).
///
/// ```
/// use caduceo::crypto::ciphers::carbonaro;
///
/// assert_eq!(carbonaro("ciao"), "geoa");
/// ```
pub fn carbonaro(text: &str) -> String {
    substitute(text, ALPHABET, CARBONARO_ALPHABET)
}
