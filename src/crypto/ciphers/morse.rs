//! Morse code.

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
/// Characters that are not in the table return an empty string.
///
/// ```
/// use caduceo::crypto::ciphers::morse_coder;
///
/// assert_eq!(morse_coder('a'), ".-");
/// assert_eq!(morse_coder('A'), ".-");
/// ```
pub fn morse_coder(character: char) -> &'static str {
    lookup_code(character).unwrap_or("")
}

/// Translates a single Morse code into the corresponding character.
///
/// Unknown codes return a space.
///
/// ```
/// use caduceo::crypto::ciphers::morse_decoder;
///
/// assert_eq!(morse_decoder(".-"), 'a');
/// ```
pub fn morse_decoder(text: &str) -> char {
    MORSE_TABLE
        .iter()
        .find(|(_, code)| *code == text)
        .map(|(symbol, _)| *symbol)
        .unwrap_or(' ')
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
                .filter_map(lookup_code)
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
/// ```
/// use caduceo::crypto::ciphers::morse_decode;
///
/// assert_eq!(morse_decode("... --- ..."), "sos");
/// assert_eq!(morse_decode("... --- ... / -.-."), "sos c");
/// ```
pub fn morse_decode(text: &str) -> String {
    text.split_whitespace()
        .map(|token| {
            if token == "/" {
                ' '
            } else {
                morse_decoder(token)
            }
        })
        .collect()
}
