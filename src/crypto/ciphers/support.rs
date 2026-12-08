//! Functions shared by the ciphers (not part of the public API).

/// Returns the position of an ASCII letter in the alphabet (`0..26`).
///
/// Uppercase and lowercase letters have the same position; every other
/// character returns [`None`].
pub(crate) fn letter_index(character: char) -> Option<u32> {
    match character {
        'a'..='z' => Some(character as u32 - 'a' as u32),
        'A'..='Z' => Some(character as u32 - 'A' as u32),
        _ => None,
    }
}

/// Builds an ASCII letter with the same case as `original` from its position
/// in the alphabet (the value is reduced modulo 26).
pub(crate) fn letter_with_case(original: char, index: u32) -> char {
    let base = if original.is_ascii_uppercase() {
        b'A'
    } else {
        b'a'
    };
    (base + (index % 26) as u8) as char
}

/// Shifts an ASCII letter by `offset` positions, preserving its case.
///
/// Returns [`None`] if `character` is not an ASCII letter.
pub(crate) fn shifted_letter(character: char, offset: i32) -> Option<char> {
    let index = i64::from(letter_index(character)?);
    let shifted = (index + i64::from(offset)).rem_euclid(26) as u32;
    Some(letter_with_case(character, shifted))
}

/// Replaces the letters of `text` using `from` and `to` as parallel
/// alphabets, preserving the case. Characters that are not in `from` are left
/// unchanged.
pub(crate) fn substitute(text: &str, from: &str, to: &str) -> String {
    let to: Vec<char> = to.chars().collect();
    debug_assert_eq!(from.chars().count(), to.len());

    text.chars()
        .map(|character| {
            let lower = character.to_ascii_lowercase();
            let Some(index) = from.chars().position(|candidate| candidate == lower) else {
                return character;
            };

            let mapped = to[index];
            if character.is_ascii_uppercase() {
                mapped.to_ascii_uppercase()
            } else {
                mapped
            }
        })
        .collect()
}
