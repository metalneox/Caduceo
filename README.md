# Caduceo

[![CI](https://github.com/MetalNeox/Caduceo/actions/workflows/rust.yml/badge.svg)](https://github.com/MetalNeox/Caduceo/actions/workflows/rust.yml)
[![Docs](https://img.shields.io/badge/docs-online-blue)](https://metalneox.github.io/Caduceo/caduceo/)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org)

> A tiny, dependency-free Rust library of classical ciphers and math curiosities,
> written for fun and to learn the language.

![Caduceus](Caduceus.jpg)

The [caduceus](https://en.wikipedia.org/wiki/Caduceus) is the winged staff with
two snakes coiled around it, attributed to Hermes / Mercury. This project borrows
the name for a small **framework of classical ciphers** and mathematical toys.

## What's inside

| Module | Contents |
| --- | --- |
| [`crypto::ciphers`](https://metalneox.github.io/Caduceo/caduceo/crypto/ciphers/index.html) | Caesar, ROT13, Vigenère, Beaufort, Porta, Atbash, Carbonaro, Polybius, Nihilist, Tap code, Morse, Affine, Playfair |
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
use caduceo::prelude::*;

assert_eq!(caesar("ciao"), "fldr");
assert_eq!(rot13("Hello, world!"), "Uryyb, jbeyq!");

let secret = vigenere_crypt("Ciao Mondo!", "key").unwrap();
assert_eq!(secret, "Mmyy Qmxhm!");
assert_eq!(vigenere_decrypt(&secret, "key").unwrap(), "Ciao Mondo!");
```

All ciphers are **pure functions** over their input. Operations that can fail
return a `Result` with a `CipherError` instead of panicking, so invalid keys and
malformed ciphertexts are explicit and testable.

Validated key types let you check configuration once and reuse it:

```rust
use caduceo::prelude::*;

let key = AffineKey::new(5, 8).unwrap();
let encrypted = key.encrypt("ciao");

assert_eq!(encrypted, "swia");
assert_eq!(key.decrypt(&encrypted), "ciao");
```

### Tap code

The tap code uses the standard 5×5 Polybius square, where `c` and `k` share a
cell:

```text
   1   2   3   4   5
1  A   B  C/K  D   E
2  F   G   H   I   J
3  L   M   N   O   P
4  Q   R   S   T   U
5  V   W   X   Y   Z
```

Each letter is two groups of taps (its row and column), written with dots:

```rust
use caduceo::prelude::*;

let encoded = tap_code_encode("ciao");
assert_eq!(encoded, ". ... / .. .... / . . / ... ....");
assert_eq!(tap_code_decode(&encoded).unwrap(), "ciao");
```

Letters are separated by `/` and words by `//`.

## Design principles

- **Dependency-free** — only the Rust standard library.
- **Predictable** — explicit `Result` errors, no panics on normal text, no hidden printing.
- **Type-safe** — validated keys (`VigenereKey`, `AffineKey`) and reusable squares (`PolybiusSquare`).
- **Friendly** — case-insensitive input where it makes sense, case preserved on output.
- **Documented** — every public item has docs and runnable examples.
- **Tested** — known vectors, round trips, edge cases and error paths.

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
- [x] Tap code encoder / decoder
- [x] Morse encoder / decoder
- [x] Affine cipher
- [x] Playfair cipher
- [x] Beaufort and Porta ciphers
- [x] Collatz and Armstrong numbers
- [x] Typed errors, validated keys and a zero-dependency property test suite
- [ ] Hill cipher, ADFGVX and VIC — intentionally not exposed until a real
      implementation replaces the old empty placeholders.

## License

Released under the [MIT License](LICENSE).
