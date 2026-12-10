//! # Caduceo
//!
//! A small collection of **classical ciphers** and **math utilities** written
//! in Rust for fun and to learn the language.
//!
//! The name comes from the [caduceus](https://en.wikipedia.org/wiki/Caduceus),
//! the winged staff with two snakes coiled around it, attributed to
//! Hermes/Mercury.
//!
//! ## What's inside
//!
//! - [`crypto::ciphers`] — classical ciphers such as Caesar, ROT13, Vigenère,
//!   Beaufort, Porta, Atbash, Carbonaro, Polybius, Nihilist, Tap code, Morse,
//!   Affine and Playfair.
//! - [`math::number_theory`] — Collatz conjecture and Armstrong numbers.
//! - [`utils::string_manipulation`] — small string helpers.
//!
//! ## Example
//!
//! ```
//! use caduceo::crypto::ciphers::{caesar, rot13};
//!
//! assert_eq!(caesar("ciao"), "fldr");
//! assert_eq!(rot13("Hello, world!"), "Uryyb, jbeyq!");
//! ```
//!
//! For an overview of every function run:
//!
//! ```text
//! cargo run --example tour
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod crypto;
pub mod math;
pub mod utils;

/// Common imports for everyday use.
///
/// ```
/// use caduceo::prelude::*;
///
/// assert_eq!(caesar("abc"), "def");
/// assert_eq!(collatz_steps(6), Some(8));
/// assert!(brackets_are_balanced("({[]})"));
/// ```
pub mod prelude {
    pub use crate::crypto::ciphers::*;
    pub use crate::crypto::CipherError;
    pub use crate::math::number_theory::*;
    pub use crate::utils::string_manipulation::*;
}
