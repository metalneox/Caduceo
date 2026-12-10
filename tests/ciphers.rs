use caduceo::crypto::ciphers::*;
use caduceo::crypto::CipherError;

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
        vigenere_crypt("rapportoimmediato", "verme").unwrap(),
        "megbsmxfuqhiuueos"
    );
    assert_eq!(
        vigenere_decrypt("megbsmxfuqhiuueos", "verme").unwrap(),
        "rapportoimmediato"
    );
}

#[test]
fn vigenere_roundtrip_preserves_case_and_punctuation() {
    let original = "Ciao Mondo!";
    let encrypted = vigenere_crypt(original, "key").unwrap();

    assert_eq!(encrypted, "Mmyy Qmxhm!");
    assert_eq!(vigenere_decrypt(&encrypted, "key").unwrap(), original);
}

#[test]
fn vigenere_rejects_a_key_without_letters() {
    assert_eq!(vigenere_crypt("ciao", "123"), Err(CipherError::EmptyKey));
    assert_eq!(vigenere_decrypt("ciao", "!"), Err(CipherError::EmptyKey));
}

#[test]
fn vigenere_key_can_be_reused() {
    let key = VigenereKey::new("verme").unwrap();
    let encrypted = key.encrypt("rapportoimmediato");

    assert_eq!(encrypted, "megbsmxfuqhiuueos");
    assert_eq!(key.decrypt(&encrypted), "rapportoimmediato");
}

#[test]
fn beaufort_known_vector_and_involution() {
    let original = "DEFENDTHEEASTWALLOFTHECASTLE";
    let encrypted = beaufort(original, "FORTIFICATION").unwrap();

    assert_eq!(encrypted, "CKMPVCPVWPIWUJOGIUAPVWRIWUUK");
    assert_eq!(beaufort(&encrypted, "FORTIFICATION").unwrap(), original);
}

#[test]
fn beaufort_roundtrip_preserves_case_and_punctuation() {
    let original = "Ciao Mondo!";
    let encrypted = beaufort(original, "key").unwrap();

    assert_eq!(beaufort(&encrypted, "key").unwrap(), original);
}

#[test]
fn porta_known_vector_and_involution() {
    let original = "DEFENDTHEEASTWALLOFTHECASTLE";
    let encrypted = porta(original, "FORTIFICATION").unwrap();

    assert_eq!(encrypted, "SYNNJSCVRNRLAHUTUKUCVRYRLANY");
    assert_eq!(porta(&encrypted, "FORTIFICATION").unwrap(), original);
}

#[test]
fn porta_roundtrip_preserves_case_and_punctuation() {
    let original = "Ciao Mondo!";
    let encrypted = porta(original, "key").unwrap();

    assert_eq!(porta(&encrypted, "key").unwrap(), original);
}

#[test]
fn beaufort_and_porta_reject_keys_without_letters() {
    assert_eq!(beaufort("ciao", "123").unwrap_err(), CipherError::EmptyKey);
    assert_eq!(porta("ciao", "!").unwrap_err(), CipherError::EmptyKey);
}

#[test]
fn beaufort_and_porta_reuse_the_vigenere_key() {
    let key = VigenereKey::new("FORTIFICATION").unwrap();

    assert_eq!(
        key.beaufort("DEFENDTHEEASTWALLOFTHECASTLE"),
        "CKMPVCPVWPIWUJOGIUAPVWRIWUUK"
    );
    assert_eq!(
        key.porta("DEFENDTHEEASTWALLOFTHECASTLE"),
        "SYNNJSCVRNRLAHUTUKUCVRYRLANY"
    );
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
    assert_eq!(carbonaro_decrypt("geoa"), "ciao");
    assert_eq!(carbonaro_decrypt("GEOA"), "CIAO");
}

#[test]
fn carbonaro_roundtrip_preserves_case_and_unknown_characters() {
    let original = "Ciao, mondo! 123";

    assert_eq!(carbonaro_decrypt(&carbonaro(original)), original);
}

#[test]
fn substitution_ciphers_keep_unknown_characters() {
    assert_eq!(atbash("ciao, mondo!"), "uozi, milti!");
    assert_eq!(carbonaro("ciao, 123!"), "geoa, 123!");
}

#[test]
fn polybius_known_vectors() {
    assert_eq!(polybius_encode("ciao"), "13241134");
    assert_eq!(polybius_decode("13241134").unwrap(), "ciao");
    assert_eq!(polybius_decode("13 24 11 34").unwrap(), "ciao");
}

#[test]
fn polybius_treats_j_as_i_and_ignores_unknown_characters() {
    assert_eq!(polybius_encode("j"), polybius_encode("i"));
    assert_eq!(polybius_encode("Ciao!"), "13241134");
}

#[test]
fn polybius_roundtrip() {
    let original = "abcdefghiklmnopqrstuvwxyz";
    let encrypted = polybius_encode(original);

    assert_eq!(polybius_decode(&encrypted).unwrap(), original);
}

#[test]
fn polybius_rejects_malformed_ciphertext() {
    assert_eq!(
        polybius_decode("1").unwrap_err(),
        CipherError::MalformedCiphertext
    );
    assert_eq!(
        polybius_decode("99").unwrap_err(),
        CipherError::MalformedCiphertext
    );
    assert_eq!(
        polybius_decode("13x24").unwrap_err(),
        CipherError::MalformedCiphertext
    );
}

#[test]
fn polybius_square_can_be_customized_and_reused() {
    let square = PolybiusSquare::with_size("abcd", 2).unwrap();

    assert_eq!(square.size(), 2);
    assert_eq!(square.encode("ad"), "1122");
    assert_eq!(square.decode("11 22").unwrap(), "ad");
}

#[test]
fn polybius_square_validates_the_alphabet() {
    assert_eq!(
        PolybiusSquare::with_size("abc", 2).unwrap_err(),
        CipherError::InvalidAlphabet
    );
    assert_eq!(
        PolybiusSquare::with_size("aabc", 2).unwrap_err(),
        CipherError::InvalidAlphabet
    );
    assert_eq!(
        PolybiusSquare::with_size("ab", 0).unwrap_err(),
        CipherError::InvalidAlphabet
    );
}

#[test]
fn nihilist_known_vector() {
    assert_eq!(nihilist_crypt("prova", "ciao").unwrap(), "65 46 57 94 37");
    assert_eq!(nihilist_decrypt("65 46 57 94 37", "ciao").unwrap(), "prova");
}

#[test]
fn nihilist_roundtrip() {
    let original = "prova";
    let encrypted = nihilist_crypt(original, "ciao").unwrap();

    assert_eq!(nihilist_decrypt(&encrypted, "ciao").unwrap(), original);
}

#[test]
fn nihilist_rejects_invalid_keys_and_ciphertext() {
    assert_eq!(
        nihilist_crypt("prova", "123").unwrap_err(),
        CipherError::EmptyKey
    );
    assert_eq!(
        nihilist_decrypt("65 46 57 94 37", "123").unwrap_err(),
        CipherError::EmptyKey
    );
    assert_eq!(
        nihilist_decrypt("65 nope", "ciao").unwrap_err(),
        CipherError::MalformedCiphertext
    );
}

#[test]
fn tap_code_known_vectors() {
    assert_eq!(tap_code_encode("ciao"), ". ... / .. .... / . . / ... ....");
    assert_eq!(
        tap_code_decode(". ... / .. .... / . . / ... ....").unwrap(),
        "ciao"
    );
    assert_eq!(tap_code_encode("sos"), ".... ... / ... .... / .... ...");
}

#[test]
fn tap_code_merges_k_into_c_and_ignores_punctuation() {
    assert_eq!(tap_code_encode("k"), tap_code_encode("c"));
    assert_eq!(tap_code_encode("Ciao!"), tap_code_encode("ciao"));
    assert_eq!(tap_code_encode(""), "");
}

#[test]
fn tap_code_roundtrip_preserves_words() {
    let original = "the cub jumped over a lazy fox";
    let encoded = tap_code_encode(original);

    assert_eq!(tap_code_decode(&encoded).unwrap(), original);
}

#[test]
fn tap_code_rejects_malformed_ciphertext() {
    assert_eq!(
        tap_code_decode(".").unwrap_err(),
        CipherError::MalformedCiphertext
    );
    assert_eq!(
        tap_code_decode("...... .").unwrap_err(),
        CipherError::MalformedCiphertext
    );
    assert_eq!(
        tap_code_decode(".. ... extra").unwrap_err(),
        CipherError::MalformedCiphertext
    );
    assert_eq!(
        tap_code_decode(".. ... / x").unwrap_err(),
        CipherError::MalformedCiphertext
    );
}

#[test]
fn affine_known_vectors() {
    assert_eq!(affine_crypt("ciao", (5, 8)).unwrap(), "swia");
    assert_eq!(affine_crypt("CIAO", (5, 8)).unwrap(), "SWIA");
    assert_eq!(affine_decrypt("swia", (5, 8)).unwrap(), "ciao");
    assert_eq!(affine_decrypt("SWIA", (5, 8)).unwrap(), "CIAO");
}

#[test]
fn affine_roundtrip_preserves_punctuation() {
    let original = "Ciao, Mondo!";
    let encrypted = affine_crypt(original, (5, 8)).unwrap();

    assert_eq!(affine_decrypt(&encrypted, (5, 8)).unwrap(), original);
}

#[test]
fn affine_rejects_a_non_invertible_key() {
    assert_eq!(
        affine_crypt("ciao", (2, 8)).unwrap_err(),
        CipherError::InvalidAffineKey
    );
    assert_eq!(
        affine_decrypt("swia", (2, 8)).unwrap_err(),
        CipherError::InvalidAffineKey
    );
}

#[test]
fn affine_key_can_be_reused() {
    let key = AffineKey::new(5, 8).unwrap();
    let encrypted = key.encrypt("ciao");

    assert_eq!(encrypted, "swia");
    assert_eq!(key.decrypt(&encrypted), "ciao");
}

#[test]
fn playfair_known_vector() {
    assert_eq!(
        playfair_crypt("HIDETHEGOLDINTHETREESTUMP", "playfair example").unwrap(),
        "BMODZBXDNABEKUDMUIXMMOUVIF"
    );
    assert_eq!(
        playfair_decrypt("BMODZBXDNABEKUDMUIXMMOUVIF", "playfair example").unwrap(),
        "HIDETHEGOLDINTHETREXESTUMP"
    );
}

#[test]
fn playfair_roundtrip_preserves_case_and_punctuation() {
    let original = "The quick, brown fox!";
    let encrypted = playfair_crypt(original, "playfair example").unwrap();
    let decrypted = playfair_decrypt(&encrypted, "playfair example").unwrap();

    assert_eq!(decrypted, original);
    assert_eq!(encrypted.len(), original.len());
}

#[test]
fn playfair_inserts_fillers_between_equal_letters() {
    let encrypted = playfair_crypt("balloon", "playfair example").unwrap();

    assert_eq!(
        playfair_decrypt(&encrypted, "playfair example").unwrap(),
        "balxloon"
    );
}

#[test]
fn playfair_merges_j_into_i() {
    assert_eq!(
        playfair_crypt("jam", "playfair example").unwrap(),
        playfair_crypt("iam", "playfair example").unwrap()
    );
}

#[test]
fn playfair_rejects_invalid_keys_and_malformed_ciphertext() {
    assert_eq!(
        playfair_crypt("ciao", "123").unwrap_err(),
        CipherError::EmptyKey
    );
    assert_eq!(
        playfair_decrypt("ciao", "!").unwrap_err(),
        CipherError::EmptyKey
    );
    assert_eq!(
        playfair_decrypt("abc", "key").unwrap_err(),
        CipherError::MalformedCiphertext
    );
}

#[test]
fn playfair_key_can_be_reused() {
    let key = PlayfairKey::new("playfair example").unwrap();
    let encrypted = key.encrypt("HIDETHEGOLDINTHETREESTUMP");

    assert_eq!(encrypted, "BMODZBXDNABEKUDMUIXMMOUVIF");
    assert_eq!(
        key.decrypt(&encrypted).unwrap(),
        "HIDETHEGOLDINTHETREXESTUMP"
    );
}

#[test]
fn morse_symbol_level_conversion() {
    assert_eq!(morse_encode_char('a'), Some(".-"));
    assert_eq!(morse_encode_char('A'), Some(".-"));
    assert_eq!(morse_encode_char('?'), Some("..--.."));
    assert_eq!(morse_encode_char('~'), None);

    assert_eq!(morse_decode_char(".-"), Some('a'));
    assert_eq!(morse_decode_char("..--.."), Some('?'));
    assert_eq!(morse_decode_char("not code"), None);
}

#[test]
fn morse_whole_message_roundtrip() {
    let original = "sos ciao";
    let encoded = morse_encode(original);

    assert_eq!(encoded, "... --- ... / -.-. .. .- ---");
    assert_eq!(morse_decode(&encoded).unwrap(), original);
}

#[test]
fn morse_encode_ignores_unknown_characters() {
    assert_eq!(morse_encode("a~b"), ".- -...");
    assert_eq!(morse_encode(""), "");
}

#[test]
fn morse_decode_rejects_unknown_codes() {
    assert_eq!(
        morse_decode("... --- ... / nope").unwrap_err(),
        CipherError::MalformedCiphertext
    );
}

#[test]
fn cipher_errors_have_human_readable_messages() {
    assert_eq!(
        CipherError::InvalidAffineKey.to_string(),
        "affine key must be coprime with 26"
    );
    assert_eq!(
        CipherError::EmptyKey.to_string(),
        "key must contain at least one letter"
    );
    assert_eq!(
        CipherError::MalformedCiphertext.to_string(),
        "malformed ciphertext"
    );
}
