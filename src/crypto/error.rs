use std::fmt;

/// Errors returned by fallible cipher operations.
///
/// The enum is `#[non_exhaustive]`, so new variants can be added without
/// breaking downstream code.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CipherError {
    /// The affine key `a` is not coprime with 26.
    InvalidAffineKey,
    /// The key does not contain any valid letter.
    EmptyKey,
    /// The alphabet cannot be used to build the requested Polybius square.
    InvalidAlphabet,
    /// The ciphertext is malformed or contains an invalid code.
    MalformedCiphertext,
}

impl fmt::Display for CipherError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAffineKey => write!(f, "affine key must be coprime with 26"),
            Self::EmptyKey => write!(f, "key must contain at least one letter"),
            Self::InvalidAlphabet => {
                write!(f, "alphabet must contain unique ASCII characters")
            }
            Self::MalformedCiphertext => write!(f, "malformed ciphertext"),
        }
    }
}

impl std::error::Error for CipherError {}
