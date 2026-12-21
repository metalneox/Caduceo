//! String manipulation utilities.

/// Checks that the brackets `()`, `[]` and `{}` are balanced and correctly
/// nested.
///
/// See [Bracket matching](https://en.wikipedia.org/wiki/Bracket_matching).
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

/// Removes every whitespace character from a string.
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

/// Convert string roman number to i32
///
/// ```
/// use caduceo::utils::string_manipulation::roman_to_int;
///
/// assert_eq!(roman_to_int("IV".to_string()), 4);
/// assert_eq!(roman_to_int("MCMXCIV".to_string()), 1994);
/// ```

pub fn roman_to_int(s: String) -> i32 {
    fn value(b: u8) -> Option<i32> {
        match b {
            b'I' => Some(1),
            b'V' => Some(5),
            b'X' => Some(10),
            b'L' => Some(50),
            b'C' => Some(100),
            b'D' => Some(500),
            b'M' => Some(1000),
            _ => None,
        }
    }

    let bytes = s.as_bytes();
    let mut total = 0;
    let mut i = 0;

    while i < bytes.len() {
        let curr = value(bytes[i]).expect("carattere romano non valido");

        if i + 1 < bytes.len() {
            let next = value(bytes[i + 1]).expect("carattere romano non valido");
            if curr < next {
                total += next - curr;
                i += 2;
                continue;
            }
        }

        total += curr;
        i += 1;
    }

    total
}
