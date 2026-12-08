# Caduceo

[![CI](https://github.com/MetalNeox/Caduceo/actions/workflows/rust.yml/badge.svg)](https://github.com/MetalNeox/Caduceo/actions/workflows/rust.yml)
[![Docs](https://img.shields.io/badge/docs-online-blue)](https://metalneox.github.io/Caduceo/caduceo/)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue.svg)](LICENSE.md)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org)

> A tiny, dependency-free Rust library of classical ciphers and math curiosities,
> written for fun and to learn the language.

**Read this in:** [Italiano](README.it.md) · English

![Caduceus](Caduceus.jpg)

The [caduceus](https://en.wikipedia.org/wiki/Caduceus) is the winged staff with
two snakes coiled around it, attributed to Hermes / Mercury. This project borrows
the name for a small **framework of classical ciphers** and mathematical toys.

## What's inside

| Module | Contents |
| --- | --- |
| [`crypto::ciphers`](https://metalneox.github.io/Caduceo/caduceo/crypto/ciphers/index.html) | Caesar, ROT13, Vigenère, Atbash, Carbonaro, Polybius, Nihilist, Morse, Affine |
| [`math::number_theory`](https://metalneox.github.io/Caduceo/caduceo/math/number_theory/index.html) | Collatz conjecture, Armstrong numbers |
| [`utils::string_manipulation`](https://metalneox.github.io/Caduceo/caduceo/utils/string_manipulation/index.html) | Bracket matching, whitespace removal |

## Getting started

Clone the repository and run the guided tour:

```bash
git clone https://github.com/MetalNeox/Caduceo.git
cd Caduceo
cargo run --example tour
```

Or add the library to your project:

```toml
[dependencies]
caduceo = { git = "https://github.com/MetalNeox/Caduceo" }
```

## Usage

```rust
use caduceo::crypto::ciphers::{caesar, rot13, vigenere_crypt, vigenere_decrypt};

assert_eq!(caesar("ciao"), "fldr");
assert_eq!(rot13("Hello, world!"), "Uryyb, jbeyq!");

let secret = vigenere_crypt("Ciao Mondo!", "key");
assert_eq!(secret, "Mmyy Qmxhm!");
assert_eq!(vigenere_decrypt(&secret, "key"), "Ciao Mondo!");
```

All ciphers are **pure functions**: they take a `&str` and return a new
`String`. Uppercase letters are preserved and characters a cipher does not
handle (spaces, punctuation, digits, accented letters) are left untouched.

## Design principles

- **Dependency-free** — only the Rust standard library.
- **Predictable** — no panics on normal text, no hidden printing.
- **Friendly** — case-insensitive input where it makes sense, case preserved on output.
- **Documented** — every public item has docs and runnable examples.
- **Tested** — known vectors, round trips and edge cases.

## Documentation

The complete API reference is available at
**<https://metalneox.github.io/Caduceo/caduceo/>**, or locally:

```bash
cargo doc --open
```

## Development

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

## Roadmap

- [x] Caesar, ROT13, Vigenère, Atbash, Carbonaro
- [x] Polybius square and Nihilist cipher
- [x] Morse encoder / decoder
- [x] Affine cipher
- [x] Collatz and Armstrong numbers
- [ ] Hill cipher, ADFGVX and VIC — intentionally not exposed until a real
      implementation replaces the old empty placeholders.

## License

Released under the [GNU General Public License v3.0](LICENSE.md).
