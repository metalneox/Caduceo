//! Dependency-free property-style tests.
//!
//! Inputs are generated with a small deterministic linear congruential
//! generator, so the tests are reproducible and the crate keeps zero
//! dependencies (including dev-dependencies).

use caduceo::prelude::*;

/// Characters used to build arbitrary strings, including non-ASCII text.
const SAMPLE_CHARS: &[char] = &[
    'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's',
    't', 'u', 'v', 'w', 'x', 'y', 'z', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L',
    'M', 'N', 'O', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', '0', '1', '2', '3', '4',
    '5', '6', '7', '8', '9', ' ', '!', '?', ',', '.', ';', ':', '-', '_', '(', ')', '[', ']', '{',
    '}', '\n', '\t', 'è', 'é', 'à', 'ò', 'ù', '€',
];

/// Minimal deterministic pseudo-random generator.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0
    }

    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }

    fn string(&mut self, max_len: usize) -> String {
        let len = self.below(max_len + 1);
        (0..len)
            .map(|_| SAMPLE_CHARS[self.below(SAMPLE_CHARS.len())])
            .collect()
    }

    fn word(&mut self, max_len: usize, alphabet: &[char]) -> String {
        let len = self.below(max_len + 1);
        (0..len)
            .map(|_| alphabet[self.below(alphabet.len())])
            .collect()
    }
}

#[test]
fn affine_roundtrip_holds_for_random_text_and_valid_keys() {
    const VALID_A: [i32; 12] = [1, 3, 5, 7, 9, 11, 15, 17, 19, 21, 23, 25];

    let mut rng = Rng::new(0xCAFE);
    for _ in 0..128 {
        let text = rng.string(64);

        for a in VALID_A {
            let key = (a, rng.below(26) as i32);
            let encrypted = affine_crypt(&text, key).unwrap();

            assert_eq!(affine_decrypt(&encrypted, key).unwrap(), text);
        }
    }
}

#[test]
fn vigenere_roundtrip_holds_for_random_text() {
    let mut rng = Rng::new(0xBEEF);

    for _ in 0..128 {
        let text = rng.string(64);

        for key in ["key", "verme", "ABC", "x", "long-key-123"] {
            let encrypted = vigenere_crypt(&text, key).unwrap();

            assert_eq!(vigenere_decrypt(&encrypted, key).unwrap(), text);
        }
    }
}

#[test]
fn beaufort_and_porta_are_involutions_for_random_text() {
    let mut rng = Rng::new(0xCA7B);

    for _ in 0..128 {
        let text = rng.string(64);

        for key in ["key", "verme", "ABC", "x", "long-key-123"] {
            let beaufort_encrypted = beaufort(&text, key).unwrap();
            let porta_encrypted = porta(&text, key).unwrap();

            assert_eq!(beaufort(&beaufort_encrypted, key).unwrap(), text);
            assert_eq!(porta(&porta_encrypted, key).unwrap(), text);
        }
    }
}

#[test]
fn atbash_is_an_involution_for_random_text() {
    let mut rng = Rng::new(0x1234);

    for _ in 0..128 {
        let text = rng.string(64);

        assert_eq!(atbash(&atbash(&text)), text);
    }
}

#[test]
fn carbonaro_roundtrip_holds_for_random_text() {
    let mut rng = Rng::new(0xC4B0);

    for _ in 0..128 {
        let text = rng.string(64);

        assert_eq!(carbonaro_decrypt(&carbonaro(&text)), text);
    }
}

#[test]
fn polybius_roundtrip_holds_for_representable_text() {
    let alphabet: Vec<char> = "abcdefghiklmnopqrstuvwxyz".chars().collect();
    let square = PolybiusSquare::standard();
    let mut rng = Rng::new(0x5678);

    for _ in 0..128 {
        let text = rng.word(40, &alphabet);
        let encoded = square.encode(&text);

        assert_eq!(square.decode(&encoded).unwrap(), text);
    }
}

#[test]
fn tap_code_roundtrip_holds_for_representable_text() {
    let alphabet: Vec<char> = "abcdefghijlmnopqrstuvwxyz".chars().collect();
    let mut rng = Rng::new(0x7A90);

    for _ in 0..128 {
        let words: Vec<String> = (0..=rng.below(3))
            .map(|_| rng.word(12, &alphabet))
            .collect();
        let text = words.join(" ");
        let encoded = tap_code_encode(&text);

        assert_eq!(
            tap_code_decode(&encoded).unwrap(),
            text.split_whitespace().collect::<Vec<_>>().join(" ")
        );
    }
}

#[test]
fn morse_roundtrip_holds_for_supported_characters() {
    let alphabet: Vec<char> = "abcdefghijklmnopqrstuvwxyz0123456789.,:?=-()\"/@!'"
        .chars()
        .collect();
    let mut rng = Rng::new(0x9ABC);

    for _ in 0..128 {
        let text = rng.word(24, &alphabet);
        let encoded = morse_encode(&text);

        assert_eq!(morse_decode(&encoded).unwrap(), text);
    }
}

#[test]
fn ciphers_do_not_panic_on_arbitrary_unicode() {
    let mut rng = Rng::new(0xDEF0);

    for _ in 0..128 {
        let text = rng.string(40);

        let _ = caesar(&text);
        let _ = rot13(&text);
        let _ = atbash(&text);
        let _ = carbonaro(&text);
        let _ = carbonaro_decrypt(&text);
        let _ = vigenere_crypt(&text, "key").unwrap();
        let _ = beaufort(&text, "key").unwrap();
        let _ = porta(&text, "key").unwrap();
        let _ = affine_crypt(&text, (5, 8)).unwrap();
        let _ = polybius_encode(&text);
        let _ = nihilist_crypt(&text, "key").unwrap();
        let _ = tap_code_encode(&text);
        let _ = tap_code_decode(&text);
        let _ = morse_encode(&text);
        let encrypted = playfair_crypt(&text, "key").unwrap();
        let _ = playfair_decrypt(&encrypted, "key").unwrap();
    }
}
