//! # Caduceo
//!
//! Una piccola raccolta di **cifrari classici** e **utilità matematiche**
//! scritta in Rust per divertimento e per imparare la lingua.
//!
//! Il nome viene dal [caduceo](https://it.wikipedia.org/wiki/Caduceo), il
//! bastone alato con due serpenti intrecciati attribuito a Ermes/Mercurio.
//!
//! ## Cosa contiene
//!
//! - [`crypto::ciphers`] — cifrari classici come Cesare, ROT13, Vigenère,
//!   Atbash, Carbonaro, Polybius, Nihilist, Morse e Affine.
//! - [`math::number_theory`] — congettura di Collatz e numeri di Armstrong.
//! - [`utils::string_manipulation`] — piccoli aiuti per le stringhe.
//!
//! ## Esempio
//!
//! ```
//! use caduceo::crypto::ciphers::{caesar, rot13};
//!
//! assert_eq!(caesar("ciao"), "fldr");
//! assert_eq!(rot13("Hello, world!"), "Uryyb, jbeyq!");
//! ```
//!
//! Per una panoramica di tutte le funzioni esegui:
//!
//! ```text
//! cargo run --example tour
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod crypto;
pub mod math;
pub mod utils;
