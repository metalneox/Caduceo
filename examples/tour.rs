//! A short tour of the library.
//!
//! Run it with:
//!
//! ```text
//! cargo run --example tour
//! ```

use caduceo::prelude::*;

fn main() {
    println!("=== Caduceo — cipher tour ===\n");

    let text = "Hello, world!";

    println!("Original text: {text}\n");

    println!("Caesar (shift 3):      {}", caesar(text));
    println!("ROT13:                 {}", rot13(text));
    println!("Atbash:                {}", atbash(text));

    let carbonaro_text = carbonaro(text);
    println!("Carbonaro:             {carbonaro_text}");
    println!(
        "Carbonaro (decrypt):   {}",
        carbonaro_decrypt(&carbonaro_text)
    );

    let vigenere = vigenere_crypt(text, "key").unwrap();
    println!("Vigenère (key):        {vigenere}");
    println!(
        "Vigenère (decrypt):    {}",
        vigenere_decrypt(&vigenere, "key").unwrap()
    );

    let beaufort_text = beaufort(text, "key").unwrap();
    println!("Beaufort (key):        {beaufort_text}");
    println!(
        "Beaufort (decrypt):    {}",
        beaufort(&beaufort_text, "key").unwrap()
    );

    let porta_text = porta(text, "key").unwrap();
    println!("Porta (key):           {porta_text}");
    println!(
        "Porta (decrypt):       {}",
        porta(&porta_text, "key").unwrap()
    );

    let affine = affine_crypt(text, (5, 8)).unwrap();
    println!("Affine (5, 8):         {affine}");
    println!(
        "Affine (decrypt):      {}",
        affine_decrypt(&affine, (5, 8)).unwrap()
    );

    let playfair_text = "The quick brown fox";
    let playfair = playfair_crypt(playfair_text, "playfair example").unwrap();
    println!("Playfair (key):        {playfair}");
    println!(
        "Playfair (decrypt):    {}",
        playfair_decrypt(&playfair, "playfair example").unwrap()
    );

    println!("\n--- Validated keys ---");
    let vigenere_key = VigenereKey::new("key").unwrap();
    let affine_key = AffineKey::new(5, 8).unwrap();
    let playfair_key = PlayfairKey::new("playfair example").unwrap();
    println!("Vigenère key reuse:    {}", vigenere_key.encrypt(text));
    println!("Beaufort key reuse:    {}", vigenere_key.beaufort(text));
    println!("Porta key reuse:       {}", vigenere_key.porta(text));
    println!("Affine key reuse:      {}", affine_key.encrypt(text));
    println!(
        "Playfair key reuse:    {}",
        playfair_key.encrypt(playfair_text)
    );

    println!("\n--- Polybius ---");
    let polybius = polybius_encode("ciao");
    println!("Encode:    {polybius}");
    println!("Decode:    {}", polybius_decode(&polybius).unwrap());

    println!("\n--- Nihilist ---");
    let nihilist = nihilist_crypt("prova", "ciao").unwrap();
    println!("Encode:    {nihilist}");
    println!(
        "Decode:    {}",
        nihilist_decrypt(&nihilist, "ciao").unwrap()
    );

    println!("\n--- Tap code ---");
    let tap_code = tap_code_encode("sos ciao");
    println!("Encode:    {tap_code}");
    println!("Decode:    {}", tap_code_decode(&tap_code).unwrap());

    println!("\n--- Morse ---");
    let morse = morse_encode("sos ciao");
    println!("Encode:    {morse}");
    println!("Decode:    {}", morse_decode(&morse).unwrap());

    println!("\n=== Math curiosities ===\n");
    match collatz_steps(27) {
        Some(steps) => println!("Collatz(27) = {steps} steps"),
        None => println!("Collatz(27) cannot be computed"),
    }
    println!("Is 153 an Armstrong number? {}", is_armstrong_number(153));
    println!(
        "Are the brackets in \"(a[b]{{c}})\" balanced? {}",
        brackets_are_balanced("(a[b]{c})")
    );
}
