//! Funzioni e curiosità matematiche.

pub mod number_theory;

#[deprecated(since = "0.2.0", note = "usa `number_theory` al suo posto")]
pub mod fun {
    //! Alias deprecato di [`super::number_theory`].

    pub use super::number_theory::*;
}
