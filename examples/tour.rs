//! Piccola panoramica della libreria.
//!
//! Esegui con:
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
    println!("=== Caduceo — tour dei cifrari ===\n");

    let text = "Ciao, mondo!";

    println!("Testo originale: {text}\n");

    println!("Cesare (shift 3):      {}", caesar(text));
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
    println!("Codifica:  {polybius}");
    println!("Decodifica: {}", polybius_decrypt(&polybius, 5));

    println!("\n--- Nihilist ---");
    let nihilist = nihilist_crypt("prova", "ciao");
    println!("Codifica:  {nihilist}");
    println!("Decodifica: {}", nihilist_decrypt(&nihilist, "ciao"));

    println!("\n--- Morse ---");
    let morse = morse_encode("sos ciao");
    println!("Codifica:  {morse}");
    println!("Decodifica: {}", morse_decode(&morse));

    println!("\n=== Curiosità matematiche ===\n");
    match collatz(27) {
        Some(steps) => println!("Collatz(27) = {steps} passi"),
        None => println!("Collatz(27) non calcolabile"),
    }
    println!("153 è di Armstrong? {}", is_armstrong_number(153));
    println!(
        "Le parentesi di \"(a[b]{{c}})\" sono bilanciate? {}",
        brackets_are_balanced("(a[b]{c})")
    );
}
