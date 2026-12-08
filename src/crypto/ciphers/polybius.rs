//! Polybius square and Nihilist cipher.

use std::fmt::Write as _;
use std::sync::OnceLock;

use crate::crypto::CipherError;

/// Alphabet of the standard 5×5 Polybius square: `i` and `j` share a cell.
const POLYBIUS_ALPHABET: &str = "abcdefghiklmnopqrstuvwxyz";

/// Mixed alphabet used by the Nihilist cipher.
const NIHILIST_ALPHABET: &str = "zebrascdfghiklmnopqtuvwxy";

/// A Polybius square with coordinates expressed as two-digit numbers
/// (`11` = first row, first column).
///
/// The square is built once and can be reused for many messages. Lookups are
/// O(1): the constructor precomputes both directions of the mapping.
///
/// ```
/// use caduceo::crypto::ciphers::PolybiusSquare;
///
/// let square = PolybiusSquare::standard();
/// let encoded = square.encode("ciao");
///
/// assert_eq!(encoded, "13241134");
/// assert_eq!(square.decode(&encoded).unwrap(), "ciao");
/// ```
#[derive(Debug, Clone)]
pub struct PolybiusSquare {
    size: usize,
    /// Lowercase ASCII character -> two-digit code (0 = absent).
    codes: [u8; 128],
    /// Two-digit code -> lowercase character.
    chars: [Option<char>; 100],
}

impl PolybiusSquare {
    /// Builds the standard 5×5 square with `i` and `j` sharing a cell.
    pub fn standard() -> Self {
        Self::with_size(POLYBIUS_ALPHABET, 5).expect("the standard Polybius alphabet is valid")
    }

    /// Builds the mixed 5×5 square used by the Nihilist cipher.
    pub fn nihilist() -> Self {
        Self::with_size(NIHILIST_ALPHABET, 5).expect("the Nihilist alphabet is valid")
    }

    /// Builds a square from an alphabet.
    ///
    /// `alphabet` must contain exactly `size * size` unique ASCII characters;
    /// `size` must be between 1 and 9 because codes are two-digit numbers.
    ///
    /// # Errors
    ///
    /// Returns [`CipherError::InvalidAlphabet`] if the size or alphabet is not
    /// valid.
    pub fn with_size(alphabet: &str, size: usize) -> Result<Self, CipherError> {
        if !(1..=9).contains(&size) {
            return Err(CipherError::InvalidAlphabet);
        }

        let required = size * size;
        let alphabet: Vec<char> = alphabet.chars().collect();
        if alphabet.len() != required {
            return Err(CipherError::InvalidAlphabet);
        }

        let mut codes = [0u8; 128];
        let mut chars = [None; 100];

        for (index, character) in alphabet.into_iter().enumerate() {
            if !character.is_ascii() {
                return Err(CipherError::InvalidAlphabet);
            }

            let character = character.to_ascii_lowercase();
            let key = character as usize;
            if codes[key] != 0 {
                return Err(CipherError::InvalidAlphabet);
            }

            let row = index / size;
            let column = index % size;
            let code = (row + 1) * 10 + column + 1;

            codes[key] = code as u8;
            chars[code] = Some(character);
        }

        Ok(Self { size, codes, chars })
    }

    /// Returns the side length of the square.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Encodes `text` with this square.
    ///
    /// Every letter becomes a pair of digits (row and column). Characters that
    /// are not in the square are ignored and `j` is treated as `i` when the
    /// square has no dedicated `j` cell.
    pub fn encode(&self, text: &str) -> String {
        let mut result = String::with_capacity(text.len() * 2);

        for character in text.chars() {
            if let Some(code) = self.code_of(character) {
                result.push(char::from(b'0' + code / 10));
                result.push(char::from(b'0' + code % 10));
            }
        }

        result
    }

    /// Decodes a ciphertext produced with this square.
    ///
    /// Digits are read in pairs; whitespace is ignored. Any other non-digit
    /// character, an odd number of digits or an invalid code is an error.
    ///
    /// # Errors
    ///
    /// Returns [`CipherError::MalformedCiphertext`] if the input is not valid.
    pub fn decode(&self, text: &str) -> Result<String, CipherError> {
        let mut result = String::with_capacity(text.len() / 2);
        let mut high: Option<u8> = None;

        for character in text.chars() {
            if character.is_whitespace() {
                continue;
            }

            let digit = character
                .to_digit(10)
                .ok_or(CipherError::MalformedCiphertext)? as u8;

            match high.take() {
                Some(first) => {
                    let code = first * 10 + digit;
                    let decoded = self.char_at(code).ok_or(CipherError::MalformedCiphertext)?;
                    result.push(decoded);
                }
                None => high = Some(digit),
            }
        }

        if high.is_some() {
            return Err(CipherError::MalformedCiphertext);
        }

        Ok(result)
    }

    fn code_of(&self, character: char) -> Option<u8> {
        if !character.is_ascii() {
            return None;
        }

        let character = character.to_ascii_lowercase();
        let mut code = self.codes[character as usize];

        if code == 0 && character == 'j' {
            code = self.codes['i' as usize];
        }

        (code != 0).then_some(code)
    }

    fn char_at(&self, code: u8) -> Option<char> {
        self.chars.get(usize::from(code)).copied().flatten()
    }
}

/// Returns the standard square, built only once.
fn standard_square() -> &'static PolybiusSquare {
    static SQUARE: OnceLock<PolybiusSquare> = OnceLock::new();
    SQUARE.get_or_init(PolybiusSquare::standard)
}

/// Returns the Nihilist square, built only once.
fn nihilist_square() -> &'static PolybiusSquare {
    static SQUARE: OnceLock<PolybiusSquare> = OnceLock::new();
    SQUARE.get_or_init(PolybiusSquare::nihilist)
}

/// Encodes `text` with the standard Polybius square.
///
/// See the [Polybius square](https://en.wikipedia.org/wiki/Polybius_square).
///
/// ```
/// use caduceo::crypto::ciphers::polybius_encode;
///
/// assert_eq!(polybius_encode("ciao"), "13241134");
/// ```
pub fn polybius_encode(text: &str) -> String {
    standard_square().encode(text)
}

/// Decodes a ciphertext produced with the standard Polybius square.
///
/// # Errors
///
/// Returns [`CipherError::MalformedCiphertext`] if the input is not valid.
///
/// ```
/// use caduceo::crypto::ciphers::polybius_decode;
///
/// assert_eq!(polybius_decode("13 24 11 34").unwrap(), "ciao");
/// ```
pub fn polybius_decode(text: &str) -> Result<String, CipherError> {
    standard_square().decode(text)
}

/// Extracts the codes of the key letters for the Nihilist cipher.
fn key_codes(square: &PolybiusSquare, key: &str) -> Result<Vec<u8>, CipherError> {
    let codes: Vec<u8> = key
        .chars()
        .filter_map(|character| square.code_of(character))
        .collect();

    if codes.is_empty() {
        Err(CipherError::EmptyKey)
    } else {
        Ok(codes)
    }
}

/// Encrypts `text` with the Nihilist cipher and the `key`.
///
/// Every letter of the text is added to the code of the corresponding key
/// letter, which repeats cyclically. The resulting values are separated by
/// spaces.
///
/// See the [Nihilist cipher](https://en.wikipedia.org/wiki/Nihilist_cipher).
///
/// # Errors
///
/// Returns [`CipherError::EmptyKey`] if `key` contains no valid letters.
///
/// ```
/// use caduceo::crypto::ciphers::nihilist_crypt;
///
/// let encrypted = nihilist_crypt("prova", "ciao").unwrap();
/// assert_eq!(encrypted, "65 46 57 94 37");
/// ```
pub fn nihilist_crypt(text: &str, key: &str) -> Result<String, CipherError> {
    let square = nihilist_square();
    let key_codes = key_codes(square, key)?;

    let mut result = String::new();

    for (code, key_code) in text
        .chars()
        .filter_map(|character| square.code_of(character))
        .zip(key_codes.iter().cycle())
    {
        if !result.is_empty() {
            result.push(' ');
        }

        let value = u32::from(code) + u32::from(*key_code);
        write!(result, "{value}").expect("writing to a String cannot fail");
    }

    Ok(result)
}

/// Decrypts `text` with the Nihilist cipher and the `key`.
///
/// It is the inverse of [`nihilist_crypt`].
///
/// # Errors
///
/// Returns [`CipherError::EmptyKey`] if `key` contains no valid letters, or
/// [`CipherError::MalformedCiphertext`] if a value is malformed.
///
/// ```
/// use caduceo::crypto::ciphers::nihilist_decrypt;
///
/// let plain = nihilist_decrypt("65 46 57 94 37", "ciao").unwrap();
/// assert_eq!(plain, "prova");
/// ```
pub fn nihilist_decrypt(text: &str, key: &str) -> Result<String, CipherError> {
    let square = nihilist_square();
    let key_codes = key_codes(square, key)?;

    let mut result = String::with_capacity(text.len());

    for (token, key_code) in text.split_whitespace().zip(key_codes.iter().cycle()) {
        let value: u32 = token
            .parse()
            .map_err(|_| CipherError::MalformedCiphertext)?;
        let code = value
            .checked_sub(u32::from(*key_code))
            .ok_or(CipherError::MalformedCiphertext)?;
        let code = u8::try_from(code).map_err(|_| CipherError::MalformedCiphertext)?;
        let character = square
            .char_at(code)
            .ok_or(CipherError::MalformedCiphertext)?;

        result.push(character);
    }

    Ok(result)
}
