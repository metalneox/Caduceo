//! Classical ciphers.
//!
//! The collection includes Caesar, ROT13, Vigenère, Beaufort, Porta, Atbash,
//! Carbonaro, Polybius, Nihilist, Tap code, Morse, Affine and Playfair.
//!
//! Every cipher is implemented as a pure function that takes a string and
//! returns a new string. Uppercase letters are preserved and characters a
//! cipher does not handle (spaces, punctuation, digits, accented letters) are
//! left untouched, so the text stays readable.
//!
//! Operations that can fail return [`Result`] with a
//! [`CipherError`](crate::crypto::CipherError) instead of panicking.
//!
//! ```
//! use caduceo::crypto::ciphers::{caesar, vigenere_crypt, vigenere_decrypt};
//!
//! let encrypted = vigenere_crypt("Ciao Mondo!", "key").unwrap();
//! assert_eq!(encrypted, "Mmyy Qmxhm!");
//! assert_eq!(vigenere_decrypt(&encrypted, "key").unwrap(), "Ciao Mondo!");
//!
//! assert_eq!(caesar("abc"), "def");
//! ```

mod affine;
mod atbash;
mod beaufort;
mod morse;
mod playfair;
mod polybius;
mod porta;
mod shift;
mod support;
mod tapcode;
mod vigenere;

pub use affine::{affine_crypt, affine_decrypt, AffineKey};
pub use atbash::{atbash, carbonaro, carbonaro_decrypt};
pub use beaufort::beaufort;
pub use morse::{morse_decode, morse_decode_char, morse_encode, morse_encode_char};
pub use playfair::{playfair_crypt, playfair_decrypt, PlayfairKey};
pub use polybius::{
    nihilist_crypt, nihilist_decrypt, polybius_decode, polybius_encode, PolybiusSquare,
};
pub use porta::porta;
pub use shift::{caesar, caesar_with_shift, rot13};
pub use tapcode::{tap_code_decode, tap_code_encode};
pub use vigenere::{vigenere_crypt, vigenere_decrypt, VigenereKey};
