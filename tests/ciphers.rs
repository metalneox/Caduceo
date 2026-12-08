use caduceo::crypto::ciphers::*;

#[test]
fn caesar_shifts_letters_and_keeps_the_rest() {
    assert_eq!(caesar("ciao"), "fldr");
    assert_eq!(caesar("Ciao, mondo!"), "Fldr, prqgr!");
    assert_eq!(caesar_with_shift("abc", 1), "bcd");
    assert_eq!(caesar_with_shift("abc", -1), "zab");
    assert_eq!(caesar_with_shift("abc", 29), "def");
}

#[test]
fn rot13_is_its_own_inverse() {
    let original = "Hello, world!";
    let encrypted = rot13(original);

    assert_eq!(encrypted, "Uryyb, jbeyq!");
    assert_eq!(rot13(&encrypted), original);
}

#[test]
fn vigenere_known_vector() {
    assert_eq!(
        vigenere_crypt("rapportoimmediato", "verme"),
        "megbsmxfuqhiuueos"
    );
    assert_eq!(
        vigenere_decrypt("megbsmxfuqhiuueos", "verme"),
        "rapportoimmediato"
    );
}

#[test]
fn vigenere_roundtrip_preserves_case_and_punctuation() {
    let original = "Ciao Mondo!";
    let encrypted = vigenere_crypt(original, "key");

    assert_eq!(encrypted, "Mmyy Qmxhm!");
    assert_eq!(vigenere_decrypt(&encrypted, "key"), original);
}

#[test]
fn vigenere_without_letters_in_the_key_leaves_the_text_unchanged() {
    assert_eq!(vigenere_crypt("ciao", "123"), "ciao");
}

#[test]
fn atbash_known_vectors() {
    assert_eq!(atbash("ciao"), "uozi");
    assert_eq!(atbash("CIAO"), "UOZI");
    assert_eq!(atbash("atbash"), "zdvzep");
}

#[test]
fn atbash_is_its_own_inverse() {
    let original = "abcdefghilmnopqrstuvz, 123!";

    assert_eq!(atbash(&atbash(original)), original);
}

#[test]
fn carbonaro_known_vectors() {
    assert_eq!(carbonaro("ciao"), "geoa");
    assert_eq!(carbonaro("CIAO"), "GEOA");
}

#[test]
fn substitution_ciphers_keep_unknown_characters() {
    assert_eq!(atbash("ciao, mondo!"), "uozi, milti!");
    assert_eq!(carbonaro("ciao, 123!"), "geoa, 123!");
}

#[test]
fn polybius_known_vectors() {
    assert_eq!(polybius_crypt("ciao", 5), "13241134");
    assert_eq!(polybius_decrypt("13241134", 5), "ciao");
    assert_eq!(polybius_decrypt("13 24 11 34", 5), "ciao");
}

#[test]
fn polybius_treats_j_as_i_and_ignores_unknown_characters() {
    assert_eq!(polybius_crypt("j", 5), polybius_crypt("i", 5));
    assert_eq!(polybius_crypt("Ciao!", 5), "13241134");
}

#[test]
fn polybius_roundtrip() {
    let original = "abcdefghiklmnopqrstuvwxyz";
    let encrypted = polybius_crypt(original, 5);

    assert_eq!(polybius_decrypt(&encrypted, 5), original);
}

#[test]
fn nihilist_known_vector() {
    assert_eq!(nihilist_crypt("prova", "ciao"), "65 46 57 94 37");
    assert_eq!(nihilist_decrypt("65 46 57 94 37", "ciao"), "prova");
}

#[test]
fn nihilist_roundtrip() {
    let original = "prova";
    let encrypted = nihilist_crypt(original, "ciao");

    assert_eq!(nihilist_decrypt(&encrypted, "ciao"), original);
}

#[test]
fn nihilist_without_a_valid_key_returns_an_empty_string() {
    assert_eq!(nihilist_crypt("prova", "123"), "");
    assert_eq!(nihilist_decrypt("65 46 57 94 37", "123"), "");
}

#[test]
fn affine_known_vectors() {
    assert_eq!(affine_crypt((5, 8), "ciao"), "swia");
    assert_eq!(affine_crypt((5, 8), "CIAO"), "SWIA");
    assert_eq!(affine_decrypt((5, 8), "swia"), "ciao");
    assert_eq!(affine_decrypt((5, 8), "SWIA"), "CIAO");
}

#[test]
fn affine_roundtrip_preserves_punctuation() {
    let original = "Ciao, Mondo!";
    let encrypted = affine_crypt((5, 8), original);

    assert_eq!(affine_decrypt((5, 8), &encrypted), original);
}

#[test]
#[should_panic(expected = "coprime with 26")]
fn affine_decrypt_panics_with_a_non_invertible_key() {
    let _ = affine_decrypt((2, 8), "swia");
}

#[test]
fn morse_symbol_level_conversion() {
    assert_eq!(morse_coder('a'), ".-");
    assert_eq!(morse_coder('A'), ".-");
    assert_eq!(morse_decoder(".-"), 'a');
    assert_eq!(morse_coder('?'), "..--..");
    assert_eq!(morse_decoder("..--.."), '?');
}

#[test]
fn morse_whole_message_roundtrip() {
    let original = "sos ciao";
    let encoded = morse_encode(original);

    assert_eq!(encoded, "... --- ... / -.-. .. .- ---");
    assert_eq!(morse_decode(&encoded), original);
}

#[test]
fn morse_encode_ignores_unknown_characters() {
    assert_eq!(morse_encode("a~b"), ".- -...");
    assert_eq!(morse_encode(""), "");
}
