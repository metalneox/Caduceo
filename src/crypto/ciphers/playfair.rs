//! Playfair cipher.

use super::support::letter_index;
use crate::crypto::CipherError;

/// Side length of the 5×5 Playfair square.
const SIDE: usize = 5;

/// Number of cells in the square.
const GRID_SIZE: usize = SIDE * SIDE;

/// Index of `i` in the alphabet; Playfair merges `j` into it.
const I_INDEX: u32 = 8;

/// Index of `q`, used as a filler when the letter to split is `x`.
const Q_INDEX: u32 = 16;

/// Index of `x` in the alphabet.
const X_INDEX: u32 = 23;

/// A letter ready to be fed to the cipher.
///
/// During encryption a slot can also describe a filler that was not present in
/// the original text, which is why it tracks whether it came from the input.
#[derive(Clone, Copy)]
struct Slot {
    /// Normalized lowercase index (`0..26`) of the letter to transform.
    index: u32,
    /// Character whose case the output letter should inherit.
    case: char,
    /// Whether this slot corresponds to a letter of the input text.
    from_input: bool,
}

/// A validated Playfair key.
///
/// The constructor builds the 5×5 square from the keyword: repeated letters are
/// dropped, `j` is merged into `i`, and the rest of the alphabet fills the empty
/// cells. The square is precomputed once, so it can be reused for many messages.
///
/// ```
/// use caduceo::crypto::ciphers::PlayfairKey;
///
/// let key = PlayfairKey::new("playfair example").unwrap();
/// let encrypted = key.encrypt("HIDETHEGOLDINTHETREESTUMP");
///
/// assert_eq!(encrypted, "BMODZBXDNABEKUDMUIXMMOUVIF");
/// assert_eq!(key.decrypt(&encrypted).unwrap(), "HIDETHEGOLDINTHETREXESTUMP");
/// ```
#[derive(Debug, Clone)]
pub struct PlayfairKey {
    /// Cell index (`0..25`) of each lowercase letter; `j` points to `i`.
    cells: [u8; 26],
    /// Character stored in each cell of the square.
    grid: [char; GRID_SIZE],
}

impl PlayfairKey {
    /// Builds and validates a Playfair key.
    ///
    /// Only ASCII letters are used; case is ignored and `j` is treated as `i`.
    ///
    /// # Errors
    ///
    /// Returns [`CipherError::EmptyKey`] if `key` contains no ASCII letters.
    pub fn new(key: &str) -> Result<Self, CipherError> {
        let mut used = [false; 26];
        let mut grid = ['a'; GRID_SIZE];
        let mut filled = 0;

        for character in key.chars() {
            let Some(index) = letter_index(character) else {
                continue;
            };
            let index = normalize(index) as usize;

            if used[index] {
                continue;
            }

            used[index] = true;
            grid[filled] = lowercase_letter(index as u32);
            filled += 1;
        }

        if filled == 0 {
            return Err(CipherError::EmptyKey);
        }

        for index in 0..26 {
            let index = normalize(index) as usize;

            if used[index] {
                continue;
            }

            used[index] = true;
            grid[filled] = lowercase_letter(index as u32);
            filled += 1;
        }

        debug_assert_eq!(filled, GRID_SIZE);

        let mut cells = [0u8; 26];
        for (cell, character) in grid.iter().enumerate() {
            cells[*character as usize - 'a' as usize] = cell as u8;
        }
        cells['j' as usize - 'a' as usize] = cells['i' as usize - 'a' as usize];

        Ok(Self { cells, grid })
    }

    /// Encrypts `text` with this key.
    ///
    /// Non-letter characters are preserved. Adjacent equal letters (ignoring
    /// case and non-letters) get a filler between them, and a trailing letter is
    /// padded, so the ciphertext may be slightly longer than the input. The
    /// filler is `x`, or `q` when the split letter is itself `x`.
    pub fn encrypt(&self, text: &str) -> String {
        let slots = plaintext_slots(text);
        let transformed = self.transform_slots(&slots, false);

        reinsert(text, &slots, &transformed)
    }

    /// Decrypts `text` with this key.
    ///
    /// Non-letter characters are preserved. Fillers inserted during encryption
    /// are kept, so decrypting a message that needed a filler returns the
    /// original letters plus the filler.
    ///
    /// # Errors
    ///
    /// Returns [`CipherError::MalformedCiphertext`] if `text` contains an odd
    /// number of letters.
    pub fn decrypt(&self, text: &str) -> Result<String, CipherError> {
        let slots = ciphertext_slots(text)?;
        let transformed = self.transform_slots(&slots, true);

        Ok(reinsert(text, &slots, &transformed))
    }

    /// Transforms every digraph, returning one output letter per slot.
    fn transform_slots(&self, slots: &[Slot], decrypt: bool) -> Vec<char> {
        debug_assert_eq!(slots.len() % 2, 0);

        let mut transformed = Vec::with_capacity(slots.len());
        for pair in slots.chunks_exact(2) {
            let (first, second) = self.transform_pair(pair[0], pair[1], decrypt);
            transformed.push(first);
            transformed.push(second);
        }

        transformed
    }

    /// Applies the Playfair rules to a single digraph.
    fn transform_pair(&self, first: Slot, second: Slot, decrypt: bool) -> (char, char) {
        let first_cell = usize::from(self.cells[first.index as usize]);
        let second_cell = usize::from(self.cells[second.index as usize]);

        let (first_row, first_column) = (first_cell / SIDE, first_cell % SIDE);
        let (second_row, second_column) = (second_cell / SIDE, second_cell % SIDE);

        let (new_first, new_second) = if first_row == second_row {
            let delta = if decrypt { SIDE - 1 } else { 1 };
            (
                first_row * SIDE + (first_column + delta) % SIDE,
                second_row * SIDE + (second_column + delta) % SIDE,
            )
        } else if first_column == second_column {
            let delta = if decrypt { SIDE - 1 } else { 1 };
            (
                ((first_row + delta) % SIDE) * SIDE + first_column,
                ((second_row + delta) % SIDE) * SIDE + second_column,
            )
        } else {
            (
                first_row * SIDE + second_column,
                second_row * SIDE + first_column,
            )
        };

        (
            with_case(first.case, self.grid[new_first]),
            with_case(second.case, self.grid[new_second]),
        )
    }
}

/// Reduces an alphabet index, merging `j` into `i`.
fn normalize(index: u32) -> u32 {
    if index == I_INDEX + 1 {
        I_INDEX
    } else {
        index
    }
}

/// Builds a lowercase ASCII letter from its alphabet index.
fn lowercase_letter(index: u32) -> char {
    (b'a' + index as u8) as char
}

/// Gives `letter` the same case as `original`.
fn with_case(original: char, letter: char) -> char {
    if original.is_ascii_uppercase() {
        letter.to_ascii_uppercase()
    } else {
        letter
    }
}

/// Builds a filler slot, choosing `q` when the letter to split is `x` and
/// borrowing the case of the letter it is inserted next to.
fn filler_slot(index: u32, case: char) -> Slot {
    let filler_index = if index == X_INDEX { Q_INDEX } else { X_INDEX };
    let filler = lowercase_letter(filler_index);

    Slot {
        index: filler_index,
        case: with_case(case, filler),
        from_input: false,
    }
}

/// Extracts the letters of `text` and splits them into Playfair digraphs.
fn plaintext_slots(text: &str) -> Vec<Slot> {
    let letters: Vec<Slot> = text
        .chars()
        .filter_map(|character| {
            letter_index(character).map(|index| Slot {
                index: normalize(index),
                case: character,
                from_input: true,
            })
        })
        .collect();

    let mut slots = Vec::with_capacity(letters.len() + 1);
    let mut position = 0;

    while position < letters.len() {
        let first = letters[position];

        if position + 1 == letters.len() {
            slots.push(first);
            slots.push(filler_slot(first.index, first.case));
            position += 1;
        } else {
            let second = letters[position + 1];

            if first.index == second.index {
                slots.push(first);
                slots.push(filler_slot(first.index, first.case));
                position += 1;
            } else {
                slots.push(first);
                slots.push(second);
                position += 2;
            }
        }
    }

    slots
}

/// Extracts the letters of a ciphertext and ensures they form whole digraphs.
fn ciphertext_slots(text: &str) -> Result<Vec<Slot>, CipherError> {
    let slots: Vec<Slot> = text
        .chars()
        .filter_map(|character| {
            letter_index(character).map(|index| Slot {
                index: normalize(index),
                case: character,
                from_input: true,
            })
        })
        .collect();

    if slots.len() % 2 == 0 {
        Ok(slots)
    } else {
        Err(CipherError::MalformedCiphertext)
    }
}

/// Puts the transformed letters back among the original non-letter characters.
fn reinsert(text: &str, slots: &[Slot], transformed: &[char]) -> String {
    let tokens: Vec<char> = text.chars().collect();
    let letter_positions: Vec<usize> = tokens
        .iter()
        .enumerate()
        .filter(|(_, character)| letter_index(**character).is_some())
        .map(|(position, _)| position)
        .collect();

    let mut result = String::with_capacity(text.len() + 1);
    let mut cursor = 0;
    let mut next_letter = 0;

    for (slot, character) in slots.iter().zip(transformed) {
        if slot.from_input {
            let target = letter_positions[next_letter];
            next_letter += 1;

            while cursor < target {
                result.push(tokens[cursor]);
                cursor += 1;
            }

            result.push(*character);
            cursor = target + 1;
        } else {
            result.push(*character);
        }
    }

    while cursor < tokens.len() {
        result.push(tokens[cursor]);
        cursor += 1;
    }

    result
}

/// Encrypts `text` with the Playfair cipher using `key`.
///
/// The key is case-insensitive, repeated letters are ignored and `j` is merged
/// into `i`. Non-letter characters are preserved in place.
///
/// See the [Playfair cipher](https://en.wikipedia.org/wiki/Playfair_cipher).
///
/// # Errors
///
/// Returns [`CipherError::EmptyKey`] if `key` contains no ASCII letters.
///
/// ```
/// use caduceo::crypto::ciphers::playfair_crypt;
///
/// let encrypted = playfair_crypt("HIDETHEGOLDINTHETREESTUMP", "playfair example").unwrap();
/// assert_eq!(encrypted, "BMODZBXDNABEKUDMUIXMMOUVIF");
/// ```
pub fn playfair_crypt(text: &str, key: &str) -> Result<String, CipherError> {
    Ok(PlayfairKey::new(key)?.encrypt(text))
}

/// Decrypts `text` with the Playfair cipher using `key`.
///
/// It is the inverse of [`playfair_crypt`], up to the fillers that encryption
/// may have inserted.
///
/// # Errors
///
/// Returns [`CipherError::EmptyKey`] if `key` contains no ASCII letters, or
/// [`CipherError::MalformedCiphertext`] if `text` contains an odd number of
/// letters.
///
/// ```
/// use caduceo::crypto::ciphers::playfair_decrypt;
///
/// let plain = playfair_decrypt("BMODZBXDNABEKUDMUIXMMOUVIF", "playfair example").unwrap();
/// assert_eq!(plain, "HIDETHEGOLDINTHETREXESTUMP");
/// ```
pub fn playfair_decrypt(text: &str, key: &str) -> Result<String, CipherError> {
    PlayfairKey::new(key)?.decrypt(text)
}
