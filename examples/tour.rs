//! A short tour of the library.
//!
//! Run it with:
//!
//! ```text
//! cargo run --example tour
//! ```

use caduceo::crypto::ciphers::{
    affine_crypt, affine_decrypt, atbash, caesar, carbonaro, morse_decode, morse_encode,
    nihilist_crypt, nihilist_decrypt, polybius_crypt, polybius_decrypt, rot13, vigenere_crypt,
    vigenere_decrypt,
};
use caduceo::math::number_theory::{collatz, is_armstrong_number};
use caduceo::utils::string_manipulation::brackets_are_balanced;

fn main() {
    println!("=== Caduceo — cipher tour ===\n");

    let text = "Hello, world!";

    println!("Original text: {text}\n");

    println!("Caesar (shift 3):      {}", caesar(text));
    println!("ROT13:                 {}", rot13(text));
    println!("Atbash:                {}", atbash(text));
    println!("Carbonaro:             {}", carbonaro(text));
    println!("Vigenère (key):        {}", vigenere_crypt(text, "key"));
    println!(
        "Vigenère (decrypt):    {}",
        vigenere_decrypt(&vigenere_crypt(text, "key"), "key")
    );
    println!("Affine (5, 8):         {}", affine_crypt((5, 8), text));
    println!(
        "Affine (decrypt):      {}",
        affine_decrypt((5, 8), &affine_crypt((5, 8), text))
    );

    println!("\n--- Polybius ---");
    let polybius = polybius_crypt("ciao", 5);
    println!("Encode:    {polybius}");
    println!("Decode:    {}", polybius_decrypt(&polybius, 5));

    println!("\n--- Nihilist ---");
    let nihilist = nihilist_crypt("prova", "ciao");
    println!("Encode:    {nihilist}");
    println!("Decode:    {}", nihilist_decrypt(&nihilist, "ciao"));

    println!("\n--- Morse ---");
    let morse = morse_encode("sos ciao");
    println!("Encode:    {morse}");
    println!("Decode:    {}", morse_decode(&morse));

    println!("\n=== Math curiosities ===\n");
    match collatz(27) {
        Some(steps) => println!("Collatz(27) = {steps} steps"),
        None => println!("Collatz(27) cannot be computed"),
    }
    println!("Is 153 an Armstrong number? {}", is_armstrong_number(153));
    println!(
        "Are the brackets in \"(a[b]{{c}})\" balanced? {}",
        brackets_are_balanced("(a[b]{c})")
    );
}
