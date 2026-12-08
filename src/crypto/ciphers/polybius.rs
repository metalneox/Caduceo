//! Quadrato di Polybius e cifrario Nihilist.

/// Alfabeto del quadrato di Polybius 5×5: `i` e `j` condividono una casella.
const POLYBIUS_ALPHABET: &str = "abcdefghiklmnopqrstuvwxyz";

/// Alfabeto mescolato usato dal cifrario Nihilist.
const NIHILIST_ALPHABET: &str = "zebrascdfghiklmnopqtuvwxy";

/// Un quadrato di Polybius con coordinate espresse come numeri a due cifre
/// (`11` = prima riga, prima colonna).
#[derive(Debug, Clone)]
struct PolybiusSquare {
    cells: Vec<char>,
    size: usize,
}

impl PolybiusSquare {
    /// Costruisce un quadrato `size × size` con le prime `size²` lettere
    /// dell'alfabeto fornito.
    fn new(alphabet: &str, size: usize) -> Self {
        assert!(
            (1..=9).contains(&size),
            "la dimensione del quadrato deve essere compresa tra 1 e 9"
        );

        Self {
            cells: alphabet.chars().take(size * size).collect(),
            size,
        }
    }

    /// Normalizza una lettera: il caso viene ignorato e `j` viene associata a
    /// `i` quando il quadrato non contiene una cella dedicata a `j`.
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

    /// Restituisce il codice a due cifre della lettera, se presente.
    fn code_of(&self, character: char) -> Option<usize> {
        let character = self.normalize(character)?;
        let index = self.cells.iter().position(|cell| *cell == character)?;
        let row = index / self.size;
        let column = index % self.size;
        Some((row + 1) * 10 + column + 1)
    }

    /// Restituisce la lettera associata a un codice a due cifre, se valido.
    fn char_at(&self, code: usize) -> Option<char> {
        let row = code / 10;
        let column = code % 10;

        if row == 0 || column == 0 || column > self.size {
            return None;
        }

        self.cells.get((row - 1) * self.size + column - 1).copied()
    }
}

/// Codifica `text` con il quadrato di Polybius.
///
/// Ogni lettera diventa una coppia di cifre (riga e colonna). `size` è il lato
/// del quadrato, tipicamente 5. Le lettere non presenti nel quadrato vengono
/// ignorate e `j` viene trattata come `i`.
///
/// Vedi [Polybius square](https://it.wikipedia.org/wiki/Quadrato_di_Polibio).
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

/// Decodifica un testo cifrato con il quadrato di Polybius.
///
/// Le cifre vengono lette a coppie; spazi e altri separatori sono ignorati.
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

/// Estrae i codici delle lettere della chiave per il cifrario Nihilist.
fn key_codes(square: &PolybiusSquare, key: &str) -> Vec<usize> {
    key.chars()
        .filter_map(|character| square.code_of(character))
        .collect()
}

/// Cifra `text` con il cifrario Nihilist e la chiave `key`.
///
/// Ogni lettera del testo viene sommata al codice della lettera corrispondente
/// della chiave, che si ripete ciclicamente. I valori risultanti sono separati
/// da spazi.
///
/// Vedi [Nihilist cipher](https://en.wikipedia.org/wiki/Nihilist_cipher).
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

/// Decifra `text` con il cifrario Nihilist e la chiave `key`.
///
/// È l'inverso di [`nihilist_crypt`].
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
