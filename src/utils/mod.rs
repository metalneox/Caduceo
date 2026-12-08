//! Piccole utilità per le stringhe.

pub mod string_manipulation;

#[deprecated(since = "0.2.0", note = "usa `string_manipulation` al suo posto")]
pub mod string_manipolation {
    //! Alias deprecato di [`super::string_manipulation`].

    pub use super::string_manipulation::*;
}
