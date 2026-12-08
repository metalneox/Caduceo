//! Funzioni condivise dai cifrari (non fanno parte dell'API pubblica).

/// Restituisce la posizione di una lettera ASCII nell'alfabeto (`0..26`).
///
/// Le lettere maiuscole e minuscole hanno la stessa posizione; ogni altro
/// carattere restituisce [`None`].
pub(crate) fn letter_index(character: char) -> Option<u32> {
    match character {
        'a'..='z' => Some(character as u32 - 'a' as u32),
        'A'..='Z' => Some(character as u32 - 'A' as u32),
        _ => None,
    }
}

/// Costruisce una lettera ASCII con lo stesso caso di `original` a partire
/// dalla sua posizione nell'alfabeto (il valore viene ridotto modulo 26).
pub(crate) fn letter_with_case(original: char, index: u32) -> char {
    let base = if original.is_ascii_uppercase() {
        b'A'
    } else {
        b'a'
    };
    (base + (index % 26) as u8) as char
}

/// Sposta una lettera ASCII di `offset` posizioni, preservandone il caso.
///
/// Restituisce [`None`] se `character` non è una lettera ASCII.
pub(crate) fn shifted_letter(character: char, offset: i32) -> Option<char> {
    let index = i64::from(letter_index(character)?);
    let shifted = (index + i64::from(offset)).rem_euclid(26) as u32;
    Some(letter_with_case(character, shifted))
}

/// Sostituisce le lettere di `text` usando `from` e `to` come alfabeti
/// paralleli, preservando il caso. I caratteri non presenti in `from`
/// vengono lasciati invariati.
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
