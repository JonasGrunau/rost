# Rost

**Rust, aber auf Deutsch.** *Rust, but in German.*

*Rost* is the German word for rust. It is also a strict German version of the
Rust programming language. Every English word is replaced: keywords,
types, the standard library, macros, the command line, compiler errors and the
output of your programs. Write `fn` or `println!` and Rost refuses, telling you
the German word to use instead.

Under the hood it is real Rust. Rost translates your code and lets `rustc` do
the work, so you keep the borrow checker, zero-cost abstractions and native
speed.

<table>
<tr><th>Rust</th><th>Rost</th></tr>
<tr>
<td>

```rust
fn main() {
    let words = vec!["Apfel", "Banane", "Kirsche"];
    for (i, word) in words.iter().enumerate() {
        if word.len() > 5 {
            println!("{i}: {word}");
        }
    }
    let total: usize = words.iter().map(|w| w.len()).sum();
    println!("{total} {:?} {}", words.first(), total > 20);
}
```

</td>
<td>

```rust
funktion haupt() {
    sei wörter = vektor!["Apfel", "Banane", "Kirsche"];
    für (i, wort) in wörter.durchlaufen().nummerieren() {
        wenn wort.länge() > 5 {
            zeilenausgabe!("{i}: {wort}");
        }
    }
    sei gesamt: ngröße = wörter.durchlaufen().abbilden(|w| w.länge()).summe();
    zeilenausgabe!("{gesamt} {:?} {}", wörter.erstes(), gesamt > 20);
}
```

</td>
</tr>
<tr>
<td>

```
1: Banane
2: Kirsche
18 Some("Apfel") false
```

</td>
<td>

```
1: Banane
2: Kirsche
18 Etwas("Apfel") falsch
```

</td>
</tr>
</table>

## Getting started

You need a Rust toolchain (`cargo` and `rustc`, e.g. from [rustup](https://rustup.rs)).

```sh
git clone https://github.com/JonasGrunau/rost
cd rost
cargo install --path crates/rost

rost neu hallo        # create a project
cd hallo
rost starte           # build and run → Hallo, Welt!
```

| Command | What it does |
|---|---|
| `rost neu <name>` | create a new project |
| `rost starte [-- …]` | build and run; arguments after `--` go to the program |
| `rost baue` | build (`--freigabe` for an optimized build) |
| `rost prüfe` | check for errors without building |
| `rost übersetze <datei>` | show the Rust code generated from a file |
| `rost säubere` | delete the `ziel/` folder |
| `rost hilfe` | show help |

A project consists of a `Rost.toml` and the sources in `quelle/`:

```
hallo/
├── Rost.toml            [paket] name = "hallo", version = "0.1.0"
├── quelle/
│   ├── haupt.rost       entry point: funktion haupt()
│   ├── formen.rost      loaded by `modul formen;` in haupt.rost
│   └── formen/
│       └── kreis.rost   loaded by `öffentlich modul kreis;` in formen.rost
└── ziel/                build output
```

## German all the way down

### Compiler errors

Rost reads `rustc`'s messages, translates them and points into your `.rost`
file. Code in the messages is translated back into Rost.

```
fehler[E0382]: Ausleihe eines verschobenen Werts: `s`
 --> quelle/haupt.rost:5:26
  |
3 |     sei s = Zeichenkette::von("x");
  |         - verschoben, weil `s` den Typ `Zeichenkette` hat, der `Kopierbar` nicht umsetzt
4 |     verbrauche(s);
  |                - der Wert wurde hier verschoben
5 |     zeilenausgabe!("{}", s);
  |                          ^ der Wert wird hier nach dem Verschieben ausgeliehen
  |
hinweis: lass Funktion `verbrauche` den Wert ausleihen, wenn sie ihn nicht besitzen muss
 --> quelle/haupt.rost:1:24
  |
1 | funktion verbrauche(s: Zeichenkette) {}
  |          ---------- in dieser Funktion
  |                        ^^^^^^^^^^^^ dieser Parameter übernimmt den Wert
  |
  = hilfe: klone den Wert, wenn die Kosten vertretbar sind: `.klonen()`
```

About 300 message templates cover type, name, borrow, lifetime, pattern and
syntax errors as well as the common warnings. A message without a template is
shown as `Meldung noch nicht übersetzt`, with the English original only when
you pass `--urtext`. It is also logged to `ziel/unuebersetzt.log`, so missing
translations are easy to collect.

### No English allowed

```
fehler: Englischer Bezeichner `println` ist in Rost nicht erlaubt
 --> quelle/haupt.rost:4:5
  |
4 |     println!("hallo");
  |     ^^^^^^^
  |
  = hilfe: verwende `zeilenausgabe`
```

Rost rejects Rust keywords, the names of the standard library (about 3,000,
taken from the official documentation), English literal suffixes such as
`5i32`, and umlaut-free spellings such as `fuer` or `laenge`. Words that are
the same in both languages, like `in`, `name`, `index` or `max`, are allowed.

### Program output

The runtime translates what programs print: `wahr`/`falsch`,
`Etwas(5)`/`Nichts`, `Gut(…)`/`Fehler(…)`, standard error messages, and crashes:

```
Absturz in Faden 'haupt' bei quelle/haupt.rost:3:
Teiler darf nicht null sein (a = 1)
```

```
Absturz in Faden 'haupt' bei quelle/haupt.rost:21:
`Ergebnis::auspacken()` wurde auf einem `Fehler`-Wert aufgerufen: ZahlZerlegeFehler { art: UngültigeZiffer }
```

## Vocabulary

### Keywords

| Rust | Rost | Rust | Rost | Rust | Rost |
|---|---|---|---|---|---|
| `fn` | `funktion` | `let` | `sei` | `mut` | `veränderlich` |
| `pub` | `öffentlich` | `struct` | `struktur` | `enum` | `aufzählung` |
| `impl` | `umsetzung` | `trait` | `merkmal` | `type` | `typ` |
| `if` / `else` | `wenn` / `sonst` | `match` | `vergleiche` | `for` / `in` | `für` / `in` |
| `while` | `solange` | `loop` | `schleife` | `break` / `continue` | `abbrechen` / `weiter` |
| `return` | `zurück` | `use` | `benutze` | `mod` | `modul` |
| `self` / `Self` | `selbst` / `Selbst` | `super` | `über` | `crate` | `kiste` |
| `const` | `konstante` | `static` | `statisch` | `'static` | `'statisch` |
| `as` | `als` | `ref` | `referenz` | `move` | `verschiebe` |
| `dyn` | `dynamisch` | `where` | `wobei` | `unsafe` | `unsicher` |
| `async` / `await` | `asynchron` / `abwarten` | `true` / `false` | `wahr` / `falsch` | `macro_rules!` | `makro_regeln!` |

### Primitive types

| Rust | Rost | |
|---|---|---|
| `i8` … `i128`, `isize` | `g8` … `g128`, `ggröße` | *ganz* (whole) |
| `u8` … `u128`, `usize` | `n8` … `n128`, `ngröße` | *natürlich* (natural) |
| `f32`, `f64` | `k32`, `k64` | *Kommazahl* (decimal) |
| `bool`, `char`, `str` | `wahrheitswert`, `zeichen`, `text` | |

The type names double as literal suffixes: `5n8`, `2.0k64`.

### A few names from the standard library

| Rust | Rost | Rust | Rost |
|---|---|---|---|
| `String` | `Zeichenkette` | `println!` | `zeilenausgabe!` |
| `Vec` | `Vektor` | `format!` | `formatieren!` |
| `Option`: `Some`, `None` | `Vielleicht`: `Etwas`, `Nichts` | `vec!` | `vektor!` |
| `Result`: `Ok`, `Err` | `Ergebnis`: `Gut`, `Fehler` | `panic!` | `panik!` |
| `Box` | `Schachtel` | `assert_eq!` | `behaupten_gleich!` |
| `HashMap` | `Streutabelle` | `dbg!` | `untersuchen!` |
| `Debug`, `Display` | `Diagnose`, `Anzeige` | `todo!` | `zu_erledigen!` |
| `Clone`, `Copy` | `Klonbar`, `Kopierbar` | `.len()` | `.länge()` |
| `Iterator` | `Durchlauf` | `.iter()` | `.durchlaufen()` |
| `std::collections` | `standard::sammlungen` | `.unwrap()` | `.auspacken()` |
| `#[derive(…)]` | `#[ableiten(…)]` | `.collect()` | `.sammeln()` |

The full list, about 500 entries, is in
[`woerterbuch/woerterbuch.toml`](woerterbuch/woerterbuch.toml).

## Examples

Each example in [`beispiele/`](beispiele) has its expected output next to it
(`erwartet.ausgabe`), and the test suite runs all of them.

| Example | Shows |
|---|---|
| [`fizzbuzz`](beispiele/fizzbuzz/quelle/haupt.rost) | loops, `vergleiche` on tuples |
| [`primzahlen`](beispiele/primzahlen/quelle/haupt.rost) | sieve of Eratosthenes, iterator chains, `fenster`, `stücke` |
| [`formen`](beispiele/formen/quelle/haupt.rost) | structs, traits, trait objects, `#[ableiten]`, `Anzeige` |
| [`stapel`](beispiele/stapel/quelle/haupt.rost) | generics, trait bounds, `Vielleicht`, `solange sei` |
| [`rechner`](beispiele/rechner/quelle/haupt.rost) | recursive enums, `Schachtel`, `?` with a custom error |
| [`muster`](beispiele/muster/quelle/haupt.rost) | pattern matching: guards, ranges, `@` bindings, slices |
| [`fibonacci`](beispiele/fibonacci/quelle/haupt.rost) | a custom `Durchlauf`, closures, overflow checks |
| [`wortzählung`](beispiele/wortz%C3%A4hlung/quelle/haupt.rost) | `Streutabelle`, entries, sorting |
| [`datei_lesen`](beispiele/datei_lesen/quelle/haupt.rost) | file I/O, error propagation with `?` |
| [`fehlerrückgabe`](beispiele/fehlerr%C3%BCckgabe/quelle/haupt.rost) | `haupt` returning a custom error type |
| [`fäden`](beispiele/f%C3%A4den/quelle/haupt.rost) | threads, `Arz`, `Sperre`, `verschiebe` closures |
| [`makros`](beispiele/makros/quelle/haupt.rost) | `makro_regeln!` with repetitions |
| [`geometrie`](beispiele/geometrie/quelle) | a project with several files and nested modules |
| [`absturz`](beispiele/absturz/quelle/haupt.rost) | a deliberate crash and its German report |

Run one with `cd beispiele/primzahlen && rost starte`.

## How it works

```
quelle/*.rost ──► rost ──► ziel/rust/*.rs ──► cargo / rustc ──► program
                   │                              │
                   │  token rewrite                │  JSON diagnostics
                   │  strictness checks            ▼
                   │  source map  ◄────────── German error messages
                   ▼
          ziel/laufzeit/  (small runtime: German output and crash messages)
```

- **Translation.** Rost translates each `.rost` file token by token into a
  `.rs` file. Comments, whitespace and line numbers stay the same, and a
  source map records every change within a line. Tokens come from `rustc`'s
  own lexer (published as `ra-ap-rustc_lexer`).
- **Dictionary.**
  [`woerterbuch/woerterbuch.toml`](woerterbuch/woerterbuch.toml) maps each
  German word to exactly one English word. Because the mapping is one-to-one,
  any program translates consistently and messages can be translated back
  exactly.
- **Diagnostics.** `rost` runs cargo with JSON output and never shows
  `rustc`'s English rendering. It matches each message against the templates in
  [`meldungen.toml`](crates/rost/src/meldungen.toml), maps the spans back into
  the `.rost` file and renders them in the familiar `rustc` style.
- **Runtime.** Format macros wrap their arguments, so `wahr`, `Etwas(…)` and
  German field names come out. A panic hook prints German crash messages,
  and `haupt` may return `Ergebnis` with a German error report.

## Repository layout

```
crates/rost/            the rost command (translator, diagnostics, project handling)
crates/rost-laufzeit/   runtime library, embedded into every project
woerterbuch/            the dictionary and the list of English std names
beispiele/              example programs with expected output
```

## Extending the dictionary

A standard library name without a German entry can't be used yet. To add one:

1. Add the pair to the right section of `woerterbuch/woerterbuch.toml`, e.g.
   `"teilen_bei" = "split_at"` under `[methoden]`.
2. Run `ROST_AKTUALISIEREN=1 cargo test -p rost --test woerterbuch`. This checks
   the dictionary's rules (one-to-one, no collisions, no English, NFC) and
   regenerates the runtime's word list.

The list of English names, `woerterbuch/englisch.txt`, is generated from the
local Rust documentation with `cargo run -p rost --example inventar`.

## Tests

```sh
cargo test --workspace
```

- dictionary invariants
- translator unit tests
- strictness messages
- German diagnostics for recorded compiler output of broken programs
- end-to-end runs of every example
- a leak scan that fails if any output contains a word from the English list

After an intended change, regenerate the expected files with
`ROST_AKTUALISIEREN=1 cargo test`.

## Limits

- Decimal numbers print with a point (`3.14`), not a German comma.
- Some text can still come out English:
  - aborts that skip the panic hook (stack overflow, out of memory)
  - `Debug` output of standard library internals without a dictionary entry
  - `type_name`
  - operating system messages missing from the runtime's table
- Third-party crates are not supported yet.
- Rost is an experiment and a language toy, not a production tool.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.
