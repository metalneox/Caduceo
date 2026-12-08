//! Utilità per la manipolazione delle stringhe.

/// Verifica che le parentesi `()`, `[]` e `{}` siano bilanciate e annidate
/// correttamente.
///
/// Vedi [Bracket matching](https://it.wikipedia.org/wiki/Bilanciamento_delle_parentesi).
///
/// ```
/// use caduceo::utils::string_manipulation::brackets_are_balanced;
///
/// assert!(brackets_are_balanced("({[]})"));
/// assert!(!brackets_are_balanced("([)]"));
/// assert!(!brackets_are_balanced("((("));
/// ```
pub fn brackets_are_balanced(text: &str) -> bool {
    let mut stack = Vec::new();

    for character in text.chars() {
        match character {
            '(' | '[' | '{' => stack.push(character),
            ')' | ']' | '}' => {
                let Some(opening) = stack.pop() else {
                    return false;
                };

                let matches = matches!((opening, character), ('(', ')') | ('[', ']') | ('{', '}'));

                if !matches {
                    return false;
                }
            }
            _ => {}
        }
    }

    stack.is_empty()
}

/// Rimuove tutti gli spazi bianchi da una stringa.
///
/// ```
/// use caduceo::utils::string_manipulation::remove_whitespace;
///
/// assert_eq!(remove_whitespace(" c i a o \n"), "ciao");
/// ```
pub fn remove_whitespace(text: &str) -> String {
    text.chars()
        .filter(|character| !character.is_whitespace())
        .collect()
}
