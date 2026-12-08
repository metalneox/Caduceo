//! Codice Morse.

/// Tabella di conversione: ogni riga contiene un carattere e il suo codice.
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

/// Cerca il codice Morse di un carattere (senza distinzione tra maiuscole e
/// minuscole).
fn lookup_code(character: char) -> Option<&'static str> {
    let character = character.to_ascii_lowercase();
    MORSE_TABLE
        .iter()
        .find(|(symbol, _)| *symbol == character)
        .map(|(_, code)| *code)
}

/// Restituisce il codice Morse di un singolo carattere.
///
/// I caratteri non presenti nella tabella restituiscono una stringa vuota.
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

/// Traduce un singolo codice Morse nel carattere corrispondente.
///
/// I codici sconosciuti restituiscono uno spazio.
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

/// Codifica un'intera stringa in codice Morse.
///
/// Le lettere di una parola sono separate da uno spazio, le parole da ` / `.
/// I caratteri non supportati vengono ignorati.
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

/// Decodifica un'intera stringa in codice Morse.
///
/// È l'inverso di [`morse_encode`]: ` / ` diventa uno spazio tra le parole.
/// Il risultato è in minuscolo.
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
