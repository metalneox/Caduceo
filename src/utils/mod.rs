//! Small string utilities.

pub mod string_manipulation;

#[deprecated(since = "0.2.0", note = "use `string_manipulation` instead")]
pub mod string_manipolation {
    //! Deprecated alias of [`super::string_manipulation`].

    pub use super::string_manipulation::*;
}
