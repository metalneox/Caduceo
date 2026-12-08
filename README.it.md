# Caduceo

[![CI](https://github.com/MetalNeox/Caduceo/actions/workflows/rust.yml/badge.svg)](https://github.com/MetalNeox/Caduceo/actions/workflows/rust.yml)
[![Docs](https://img.shields.io/badge/docs-online-blue)](https://metalneox.github.io/Caduceo/caduceo/)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue.svg)](LICENSE.md)
[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org)

> Una piccola libreria Rust **senza dipendenze** con cifrari classici e
> curiosità matematiche, scritta per divertimento e per imparare il linguaggio.

**Leggi in:** Italiano · [English](README.md)

![Caduceo](Caduceus.jpg)

Il [caduceo](https://it.wikipedia.org/wiki/Caduceo) è il bastone alato con due
serpenti attorcigliati intorno, attribuito a Ermes / Mercurio. Il progetto
prende il nome per raccogliere un piccolo **framework di cifrari classici** e
qualche gioco matematico.

## Cosa contiene

| Modulo | Contenuto |
| --- | --- |
| [`crypto::ciphers`](https://metalneox.github.io/Caduceo/caduceo/crypto/ciphers/index.html) | Cesare, ROT13, Vigenère, Atbash, Carbonaro, Polybius, Nihilist, Morse, Affine |
| [`math::number_theory`](https://metalneox.github.io/Caduceo/caduceo/math/number_theory/index.html) | Congettura di Collatz, numeri di Armstrong |
| [`utils::string_manipulation`](https://metalneox.github.io/Caduceo/caduceo/utils/string_manipulation/index.html) | Bilanciamento parentesi, rimozione spazi |

## Per iniziare

Clona il repository ed esegui il tour dimostrativo:

```bash
git clone https://github.com/MetalNeox/Caduceo.git
cd Caduceo
cargo run --example tour
```

Oppure aggiungi la libreria al tuo progetto:

```toml
[dependencies]
caduceo = { git = "https://github.com/MetalNeox/Caduceo" }
```

## Esempio d'uso

```rust
use caduceo::crypto::ciphers::{caesar, rot13, vigenere_crypt, vigenere_decrypt};

assert_eq!(caesar("ciao"), "fldr");
assert_eq!(rot13("Hello, world!"), "Uryyb, jbeyq!");

let segreto = vigenere_crypt("Ciao Mondo!", "key");
assert_eq!(segreto, "Mmyy Qmxhm!");
assert_eq!(vigenere_decrypt(&segreto, "key"), "Ciao Mondo!");
```

Tutti i cifrari sono **funzioni pure**: ricevono una `&str` e restituiscono una
nuova `String`. Le maiuscole vengono preservate e i caratteri non gestiti
(spazi, punteggiatura, cifre, lettere accentate) restano invariati.

## Principi di progettazione

- **Nessuna dipendenza** — solo la libreria standard di Rust.
- **Prevedibile** — niente panici sul testo normale, niente stampe nascoste.
- **Amichevole** — input senza distinzione tra maiuscole e minuscole dove ha
  senso, caso preservato nell'output.
- **Documentato** — ogni elemento pubblico ha documentazione ed esempi
  eseguibili.
- **Testato** — vettori noti, andata e ritorno, casi limite.

## Documentazione

La documentazione completa dell'API è su
**<https://metalneox.github.io/Caduceo/caduceo/>**, oppure in locale:

```bash
cargo doc --open
```

## Sviluppo

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

## Roadmap

- [x] Cesare, ROT13, Vigenère, Atbash, Carbonaro
- [x] Quadrato di Polybius e cifrario Nihilist
- [x] Encoder / decoder Morse
- [x] Cifrario affine
- [x] Collatz e numeri di Armstrong
- [ ] Hill, ADFGVX e VIC — volutamente non esposti finché non ci sarà
      un'implementazione vera al posto dei vecchi segnaposto vuoti.

## Licenza

Rilasciato sotto [GNU General Public License v3.0](LICENSE.md).
