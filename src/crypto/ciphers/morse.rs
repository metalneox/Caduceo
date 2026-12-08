//! Morse code.

use crate::crypto::CipherError;

/// Conversion table: every row contains a character and its code.
const MORSE_TABLE: &[(char, &str)] = &[
    ('a', ".-"),
    ('b', "-..."),
    ('c', "-.-."),
    ('d', "-.."),
    ('e', "."),
    ('f', "..-."),
    ('g', "--."),
    ('h', "...."),
    ('i', ".."),
    ('j', ".---"),
    ('k', "-.-"),
    ('l', ".-.."),
    ('m', "--"),
    ('n', "-."),
    ('o', "---"),
    ('p', ".--."),
    ('q', "--.-"),
    ('r', ".-."),
    ('s', "..."),
    ('t', "-"),
    ('u', "..-"),
    ('v', "...-"),
    ('w', ".--"),
    ('x', "-..-"),
    ('y', "-.--"),
    ('z', "--.."),
    ('0', "-----"),
    ('1', ".----"),
    ('2', "..---"),
    ('3', "...--"),
    ('4', "....-"),
    ('5', "....."),
    ('6', "-...."),
    ('7', "--..."),
    ('8', "---.."),
    ('9', "----."),
    ('.', ".-.-.-"),
    (',', "--..--"),
    (':', "---..."),
    ('?', "..--.."),
    ('=', "-...-"),
    ('-', "-....-"),
    ('(', "-.--."),
    (')', "-.--.-"),
    ('"', ".-..-."),
    ('\'', ".----."),
    ('/', "-..-."),
    ('@', ".--.-"),
    ('!', "-.-.--"),
];

/// Looks up the Morse code of a character (case-insensitive).
fn lookup_code(character: char) -> Option<&'static str> {
    let character = character.to_ascii_lowercase();
    MORSE_TABLE
        .iter()
        .find(|(symbol, _)| *symbol == character)
        .map(|(_, code)| *code)
}

/// Returns the Morse code of a single character.
///
/// Returns [`None`] for characters that are not in the table.
///
/// ```
/// use caduceo::crypto::ciphers::morse_encode_char;
///
/// assert_eq!(morse_encode_char('a'), Some(".-"));
/// assert_eq!(morse_encode_char('A'), Some(".-"));
/// assert_eq!(morse_encode_char('~'), None);
/// ```
pub fn morse_encode_char(character: char) -> Option<&'static str> {
    lookup_code(character)
}

/// Translates a single Morse code into the corresponding character.
///
/// Returns [`None`] for unknown codes.
///
/// ```
/// use caduceo::crypto::ciphers::morse_decode_char;
///
/// assert_eq!(morse_decode_char(".-"), Some('a'));
/// assert_eq!(morse_decode_char("not code"), None);
/// ```
pub fn morse_decode_char(code: &str) -> Option<char> {
    MORSE_TABLE
        .iter()
        .find(|(_, candidate)| *candidate == code)
        .map(|(symbol, _)| *symbol)
}

/// Encodes a whole string into Morse code.
///
/// Letters within a word are separated by a space, words by ` / `.
/// Unsupported characters are ignored.
///
/// ```
/// use caduceo::crypto::ciphers::morse_encode;
///
/// assert_eq!(morse_encode("sos"), "... --- ...");
/// ```
pub fn morse_encode(text: &str) -> String {
    text.split_whitespace()
        .map(|word| {
            word.chars()
                .filter_map(morse_encode_char)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" / ")
}

/// Decodes a whole Morse code string.
///
/// It is the inverse of [`morse_encode`]: ` / ` becomes a space between words.
/// The result is lowercase.
///
/// # Errors
///
/// Returns [`CipherError::MalformedCiphertext`] if a token is not a valid Morse
/// code.
///
/// ```
/// use caduceo::crypto::ciphers::morse_decode;
///
/// assert_eq!(morse_decode("... --- ...").unwrap(), "sos");
/// assert_eq!(morse_decode("... --- ... / -.-.").unwrap(), "sos c");
/// assert!(morse_decode("... --- ... / nope").is_err());
/// ```
pub fn morse_decode(text: &str) -> Result<String, CipherError> {
    let mut result = String::with_capacity(text.len());

    for token in text.split_whitespace() {
        let character = if token == "/" {
            ' '
        } else {
            morse_decode_char(token).ok_or(CipherError::MalformedCiphertext)?
        };

        result.push(character);
    }

    Ok(result)
}
