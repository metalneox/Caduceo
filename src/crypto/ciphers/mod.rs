//! Cifrari classici.
//!
//! Ogni cifrario è implementato come una funzione pura che riceve una stringa
//! e restituisce una nuova stringa. Le lettere maiuscole vengono preservate e i
//! caratteri non gestiti (spazi, punteggiatura, cifre, lettere accentate)
//! vengono lasciati invariati, così il testo resta leggibile.
//!
//! ```
//! use caduceo::crypto::ciphers::{caesar, vigenere_crypt, vigenere_decrypt};
//!
//! let encrypted = vigenere_crypt("Ciao Mondo!", "key");
//! assert_eq!(encrypted, "Mmyy Qmxhm!");
//! assert_eq!(vigenere_decrypt(&encrypted, "key"), "Ciao Mondo!");
//!
//! assert_eq!(caesar("abc"), "def");
//! ```

mod affine;
mod atbash;
mod morse;
mod polybius;
mod shift;
mod support;
mod vigenere;

pub use affine::{affine_crypt, affine_decrypt};
pub use atbash::{atbash, carbonaro};
pub use morse::{morse_coder, morse_decode, morse_decoder, morse_encode};
pub use polybius::{nihilist_crypt, nihilist_decrypt, polybius_crypt, polybius_decrypt};
#[allow(deprecated)]
pub use shift::cesar;
pub use shift::{caesar, caesar_with_shift, rot13};
pub use vigenere::{vigenere_crypt, vigenere_decrypt};
