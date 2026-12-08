//! Math functions and curiosities.

pub mod number_theory;

#[deprecated(since = "0.2.0", note = "use `number_theory` instead")]
pub mod fun {
    //! Deprecated alias of [`super::number_theory`].

    pub use super::number_theory::*;
}
