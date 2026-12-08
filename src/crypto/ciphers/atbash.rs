//! Atbash and Carbonaro ciphers, based on alphabet substitution.

use super::support::substitute;

/// The 21-letter Italian alphabet used by Atbash and Carbonaro.
const ALPHABET: &str = "abcdefghilmnopqrstuvz";

/// The cipher alphabet of the Carbonaro cipher.
const CARBONARO_ALPHABET: &str = "opgtivchernmabqlzdufs";

/// Atbash cipher: replaces every letter with the corresponding one in the
/// reversed alphabet.
///
/// See [Atbash](https://en.wikipedia.org/wiki/Atbash).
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

/// Carbonaro cipher, used by the Carbonari in the 19th century.
///
/// See [Carbonari](https://en.wikipedia.org/wiki/Carbonari).
///
/// ```
/// use caduceo::crypto::ciphers::carbonaro;
///
/// assert_eq!(carbonaro("ciao"), "geoa");
/// ```
pub fn carbonaro(text: &str) -> String {
    substitute(text, ALPHABET, CARBONARO_ALPHABET)
}
