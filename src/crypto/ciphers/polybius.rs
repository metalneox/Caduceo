//! Polybius square and Nihilist cipher.

/// Alphabet of the 5×5 Polybius square: `i` and `j` share a cell.
const POLYBIUS_ALPHABET: &str = "abcdefghiklmnopqrstuvwxyz";

/// Mixed alphabet used by the Nihilist cipher.
const NIHILIST_ALPHABET: &str = "zebrascdfghiklmnopqtuvwxy";

/// A Polybius square with coordinates expressed as two-digit numbers
/// (`11` = first row, first column).
#[derive(Debug, Clone)]
struct PolybiusSquare {
    cells: Vec<char>,
    size: usize,
}

impl PolybiusSquare {
    /// Builds a `size × size` square with the first `size²` letters of the
    /// given alphabet.
    fn new(alphabet: &str, size: usize) -> Self {
        assert!(
            (1..=9).contains(&size),
            "square size must be between 1 and 9"
        );

        Self {
            cells: alphabet.chars().take(size * size).collect(),
            size,
        }
    }

    /// Normalizes a letter: case is ignored and `j` is mapped to `i` when the
    /// square has no dedicated `j` cell.
    fn normalize(&self, character: char) -> Option<char> {
        let character = character.to_ascii_lowercase();
        let candidate =
            if character == 'j' && !self.cells.contains(&'j') && self.cells.contains(&'i') {
                'i'
            } else {
                character
            };

        self.cells.contains(&candidate).then_some(candidate)
    }

    /// Returns the two-digit code of the letter, if present.
    fn code_of(&self, character: char) -> Option<usize> {
        let character = self.normalize(character)?;
        let index = self.cells.iter().position(|cell| *cell == character)?;
        let row = index / self.size;
        let column = index % self.size;
        Some((row + 1) * 10 + column + 1)
    }

    /// Returns the letter associated with a two-digit code, if valid.
    fn char_at(&self, code: usize) -> Option<char> {
        let row = code / 10;
        let column = code % 10;

        if row == 0 || column == 0 || column > self.size {
            return None;
        }

        self.cells.get((row - 1) * self.size + column - 1).copied()
    }
}

/// Encodes `text` with the Polybius square.
///
/// Every letter becomes a pair of digits (row and column). `size` is the side
/// of the square, typically 5. Letters that are not in the square are ignored
/// and `j` is treated as `i`.
///
/// See the [Polybius square](https://en.wikipedia.org/wiki/Polybius_square).
///
/// ```
/// use caduceo::crypto::ciphers::polybius_crypt;
///
/// assert_eq!(polybius_crypt("ciao", 5), "13241134");
/// ```
pub fn polybius_crypt(text: &str, size: usize) -> String {
    let square = PolybiusSquare::new(POLYBIUS_ALPHABET, size);
    text.chars()
        .filter_map(|character| square.code_of(character))
        .map(|code| code.to_string())
        .collect()
}

/// Decodes text encrypted with the Polybius square.
///
/// Digits are read in pairs; spaces and other separators are ignored.
///
/// ```
/// use caduceo::crypto::ciphers::polybius_decrypt;
///
/// assert_eq!(polybius_decrypt("13 24 11 34", 5), "ciao");
/// ```
pub fn polybius_decrypt(text: &str, size: usize) -> String {
    let square = PolybiusSquare::new(POLYBIUS_ALPHABET, size);
    let digits: Vec<usize> = text
        .chars()
        .filter_map(|character| character.to_digit(10).map(|digit| digit as usize))
        .collect();

    digits
        .chunks_exact(2)
        .filter_map(|pair| square.char_at(pair[0] * 10 + pair[1]))
        .collect()
}

/// Extracts the codes of the key letters for the Nihilist cipher.
fn key_codes(square: &PolybiusSquare, key: &str) -> Vec<usize> {
    key.chars()
        .filter_map(|character| square.code_of(character))
        .collect()
}

/// Encrypts `text` with the Nihilist cipher and the `key`.
///
/// Every letter of the text is added to the code of the corresponding key
/// letter, which repeats cyclically. The resulting values are separated by
/// spaces.
///
/// See the [Nihilist cipher](https://en.wikipedia.org/wiki/Nihilist_cipher).
///
/// ```
/// use caduceo::crypto::ciphers::nihilist_crypt;
///
/// assert_eq!(nihilist_crypt("prova", "ciao"), "65 46 57 94 37");
/// ```
pub fn nihilist_crypt(text: &str, key: &str) -> String {
    let square = PolybiusSquare::new(NIHILIST_ALPHABET, 5);
    let key_codes = key_codes(&square, key);

    if key_codes.is_empty() {
        return String::new();
    }

    text.chars()
        .filter_map(|character| square.code_of(character))
        .zip(key_codes.iter().cycle())
        .map(|(code, key_code)| (code + key_code).to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Decrypts `text` with the Nihilist cipher and the `key`.
///
/// It is the inverse of [`nihilist_crypt`].
///
/// ```
/// use caduceo::crypto::ciphers::nihilist_decrypt;
///
/// assert_eq!(nihilist_decrypt("65 46 57 94 37", "ciao"), "prova");
/// ```
pub fn nihilist_decrypt(text: &str, key: &str) -> String {
    let square = PolybiusSquare::new(NIHILIST_ALPHABET, 5);
    let key_codes = key_codes(&square, key);

    if key_codes.is_empty() {
        return String::new();
    }

    text.split_whitespace()
        .filter_map(|token| token.parse::<usize>().ok())
        .zip(key_codes.iter().cycle())
        .filter_map(|(value, key_code)| value.checked_sub(*key_code))
        .filter_map(|code| square.char_at(code))
        .collect()
}
