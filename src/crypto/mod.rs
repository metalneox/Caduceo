//! Classical ciphers, encodings and cryptography tools.
//!
//! Every cipher in this module is **educational**: it does not use modern
//! secrets and must not be used to protect real data.

mod error;

pub mod ciphers;

pub use error::CipherError;
