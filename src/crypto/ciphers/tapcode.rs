//! Tap code (knock code).
//!
//! The tap code is a variant of the Polybius square used by prisoners to
//! communicate by knocking. Each letter is represented by two groups of taps:
//! the first is the row of the letter in the square, the second its column.
//! In the standard square `c` and `k` share a cell.
//!
//! The standard square is:
//!
//! ```text
//!    1   2   3   4   5
//! 1  A   B  C/K  D   E
//! 2  F   G   H   I   J
//! 3  L   M   N   O   P
//! 4  Q   R   S   T   U
//! 5  V   W   X   Y   Z
//! ```
//!
//! The row is the first group of taps and the column the second: for example
//! `C` (row 1, column 3) is `. ...`, while `S` (row 4, column 3) is
//! `.... ...`.
//!
//! This implementation writes every tap as a dot (`.`), separates the two
//! groups of a letter with a space, letters with `/` and words with `//`:
//!
//! ```text
//! a = ". ."        b = ". .."       c = ". ..."
//! d = ". ...."     e = ". ....."
//! ```

use crate::crypto::CipherError;

/// Side length of the tap-code square.
const SIDE: u8 = 5;

/// Alphabet of the standard tap-code square: `c` and `k` share a cell.
const ALPHABET: &[u8; 25] = b"abcdefghijlmnopqrstuvwxyz";

/// Returns the row and column (`1..=5`) of a letter in the square.
///
/// Case is ignored and `k` is mapped to `c`.
fn coordinates(character: char) -> Option<(u8, u8)> {
    if !character.is_ascii_alphabetic() {
        return None;
    }

    let character = character.to_ascii_lowercase();
    let character = if character == 'k' { 'c' } else { character };

    // The square has no `k`, so letters after it move back by one position.
    let mut index = character as u8 - b'a';
    if character > 'k' {
        index -= 1;
    }

    Some((index / SIDE + 1, index % SIDE + 1))
}

/// Returns the letter stored in a cell of the square.
fn letter_at(row: u8, column: u8) -> Option<char> {
    if !(1..=SIDE).contains(&row) || !(1..=SIDE).contains(&column) {
        return None;
    }

    let index = usize::from((row - 1) * SIDE + (column - 1));
    ALPHABET.get(index).copied().map(char::from)
}

/// Encodes a single letter as its two groups of taps.
fn encode_letter(character: char) -> Option<String> {
    let (row, column) = coordinates(character)?;
    Some(format!(
        "{} {}",
        ".".repeat(usize::from(row)),
        ".".repeat(usize::from(column))
    ))
}

/// Reads one group of taps and returns how many there are.
fn tap_count(group: Option<&str>) -> Result<u8, CipherError> {
    let group = group.ok_or(CipherError::MalformedCiphertext)?;

    if group.is_empty() || group.len() > usize::from(SIDE) || !group.chars().all(|tap| tap == '.') {
        return Err(CipherError::MalformedCiphertext);
    }

    Ok(group.len() as u8)
}

/// Encodes `text` with the tap code.
///
/// Only ASCII letters are encoded; `c` and `k` share the same code. Case is
/// ignored and unsupported characters are discarded, while words are kept and
/// separated by `//`.
///
/// See the [tap code](https://en.wikipedia.org/wiki/Tap_code).
///
/// ```
/// use caduceo::crypto::ciphers::tap_code_encode;
///
/// assert_eq!(tap_code_encode("ciao"), ". ... / .. .... / . . / ... ....");
/// assert_eq!(tap_code_encode("sos"), ".... ... / ... .... / .... ...");
/// ```
pub fn tap_code_encode(text: &str) -> String {
    text.split_whitespace()
        .map(|word| {
            word.chars()
                .filter_map(encode_letter)
                .collect::<Vec<_>>()
                .join(" / ")
        })
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" // ")
}

/// Decodes a ciphertext produced with [`tap_code_encode`].
///
/// The result is lowercase. The two tap groups of a letter may be separated by
/// any whitespace, and spaces around separators are ignored.
///
/// # Errors
///
/// Returns [`CipherError::MalformedCiphertext`] if a letter does not have
/// exactly two groups of one to five dots.
///
/// ```
/// use caduceo::crypto::ciphers::tap_code_decode;
///
/// let encoded = ". ... / .. .... / . . / ... ....";
/// assert_eq!(tap_code_decode(encoded).unwrap(), "ciao");
/// assert_eq!(tap_code_decode(".... ... // ... ....").unwrap(), "s o");
/// ```
pub fn tap_code_decode(text: &str) -> Result<String, CipherError> {
    let mut result = String::with_capacity(text.len());
    let mut word_break = false;

    for segment in text.split('/') {
        let segment = segment.trim();

        if segment.is_empty() {
            word_break = true;
            continue;
        }

        let mut groups = segment.split_whitespace();
        let row = tap_count(groups.next())?;
        let column = tap_count(groups.next())?;

        if groups.next().is_some() {
            return Err(CipherError::MalformedCiphertext);
        }

        let character = letter_at(row, column).ok_or(CipherError::MalformedCiphertext)?;

        if word_break && !result.is_empty() {
            result.push(' ');
        }
        word_break = false;

        result.push(character);
    }

    Ok(result)
}
