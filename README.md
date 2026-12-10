# Rost

**Rust, aber auf Deutsch.**

*Rost* ist eine streng deutsche Fassung der Programmiersprache Rust. Jedes
englische Wort ist ersetzt: Schlüsselwörter, Typen, die Standardbibliothek,
Makros, die Befehlszeile, die Fehlermeldungen des Compilers und die Ausgabe
deiner Programme. Wer `fn` oder `println!` schreibt, bekommt einen Fehler mit
dem deutschen Wort, das an diese Stelle gehört.

Darunter steckt echtes Rust. Rost übersetzt deinen Code und überlässt die
Arbeit `rustc`. Ausleihprüfung, Abstraktionen ohne Laufzeitkosten und die
Geschwindigkeit nativen Codes bleiben also erhalten.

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

## Erste Schritte

Du brauchst eine Rust-Werkzeugkette (`cargo` und `rustc`, zum Beispiel über
[rustup](https://rustup.rs)).

```sh
git clone https://github.com/JonasGrunau/rost
cd rost
cargo install --path crates/rost

rost neu hallo        # Projekt anlegen
cd hallo
rost starte           # bauen und ausführen → Hallo, Welt!
```

| Befehl | Wirkung |
|---|---|
| `rost neu <name>` | neues Projekt anlegen |
| `rost starte [-- …]` | bauen und ausführen; Argumente nach `--` gehen an das Programm |
| `rost baue` | bauen (`--freigabe` für eine optimierte Fassung) |
| `rost prüfe` | auf Fehler prüfen, ohne zu bauen |
| `rost übersetze <datei>` | den aus einer Datei erzeugten Rust-Code zeigen |
| `rost säubere` | den Ordner `ziel/` löschen |
| `rost hilfe` | Hilfe anzeigen |

Ein Projekt besteht aus einer `Rost.toml` und den Quelltexten in `quelle/`:

```
hallo/
├── Rost.toml            [paket] name = "hallo", version = "0.1.0"
├── quelle/
│   ├── haupt.rost       Einstiegspunkt: funktion haupt()
│   ├── formen.rost      geladen durch `modul formen;` in haupt.rost
│   └── formen/
│       └── kreis.rost   geladen durch `öffentlich modul kreis;` in formen.rost
└── ziel/                Bauergebnisse
```

## Deutsch bis in die letzte Zeile

### Fehlermeldungen

Rost liest die Meldungen von `rustc`, übersetzt sie und zeigt auf die Stelle
in deiner `.rost`-Datei. Code in den Meldungen erscheint wieder als Rost.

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

Rund 320 Vorlagen decken Typ-, Namens-, Ausleih-, Lebensdauer-, Muster- und
Syntaxfehler ab, dazu die häufigen Warnungen. Hat eine Meldung keine Vorlage,
zeigt Rost `Meldung noch nicht übersetzt` an; das englische Original gibt es
nur mit `--urtext`. Jede solche Meldung landet außerdem in
`ziel/unuebersetzt.log`, so lassen sich fehlende Übersetzungen leicht sammeln.

### Kein Englisch erlaubt

```
fehler: Englischer Bezeichner `println` ist in Rost nicht erlaubt
 --> quelle/haupt.rost:4:5
  |
4 |     println!("hallo");
  |     ^^^^^^^
  |
  = hilfe: verwende `zeilenausgabe`
```

Rost lehnt Rust-Schlüsselwörter ab, ebenso die rund 3.000 Namen der
Standardbibliothek (aus der offiziellen Dokumentation), englische
Literal-Endungen wie `5i32` und Schreibweisen ohne Umlaute wie `fuer` oder
`laenge`. Erlaubt sind Wörter, die in beiden Sprachen gleich lauten, etwa
`in`, `name`, `index` oder `max`.

Die Prüfung macht keine Ausnahmen: Im Beispiel `bibliothek` heißt die Variable
für Kafkas *Der Process* `prozess`, denn `process` ist ein Modul der
Standardbibliothek.

### Programmausgabe

Die Laufzeitbibliothek übersetzt, was Programme ausgeben: `wahr`/`falsch`,
`Etwas(5)`/`Nichts`, `Gut(…)`/`Fehler(…)`, Fehlermeldungen der
Standardbibliothek und Abstürze:

```
Absturz in Faden 'haupt' bei quelle/haupt.rost:3:
Teiler darf nicht null sein (a = 1)
```

```
Absturz in Faden 'haupt' bei quelle/haupt.rost:21:
`Ergebnis::auspacken()` wurde auf einem `Fehler`-Wert aufgerufen: ZahlZerlegeFehler { art: UngültigeZiffer }
```

## Wortschatz

### Schlüsselwörter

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

### Grundtypen

| Rust | Rost | Herkunft |
|---|---|---|
| `i8` … `i128`, `isize` | `g8` … `g128`, `ggröße` | *ganz* (ganze Zahlen) |
| `u8` … `u128`, `usize` | `n8` … `n128`, `ngröße` | *natürlich* (natürliche Zahlen) |
| `f32`, `f64` | `k32`, `k64` | *Kommazahl* |
| `bool`, `char`, `str` | `wahrheitswert`, `zeichen`, `text` | |

Die Typnamen dienen zugleich als Literal-Endungen: `5n8`, `2.0k64`.

### Einige Namen aus der Standardbibliothek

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

Die vollständige Liste mit über 500 Einträgen steht in
[`woerterbuch/woerterbuch.toml`](woerterbuch/woerterbuch.toml).

## Beispiele

Neben jedem Beispiel in [`beispiele/`](beispiele) liegt seine erwartete
Ausgabe (`erwartet.ausgabe`), und die Tests führen alle Beispiele aus. Eines
startest du mit `cd beispiele/kleinsprache && rost starte`.

### Größere Programme

| Beispiel | Inhalt |
|---|---|
| [`kleinsprache`](beispiele/kleinsprache/quelle/haupt.rost) | Interpreter für eine kleine Rechensprache: Zerleger, Parser mit Operatorrangfolge, Variablen, Fehlermeldungen mit Spaltenmarkierung |
| [`routenplaner`](beispiele/routenplaner/quelle/haupt.rost) | kürzeste Wege zwischen 16 deutschen Städten nach Dijkstra, mit `Halde`, `Umgekehrt` und Lebensdauern |
| [`bibliothek`](beispiele/bibliothek/quelle/haupt.rost) | Ausleihverwaltung mit eigenem Fehlertyp, `Fehlertyp`, `Baumtabelle` und `?` in `haupt` |
| [`matrizen`](beispiele/matrizen/quelle/haupt.rost) | generische Matrizen mit überladenen Operatoren (`Addition`, `Multiplikation`, `Index`), Matrixpotenz, Drehungen |
| [`spiel_des_lebens`](beispiele/spiel_des_lebens/quelle/haupt.rost) | Conways Spiel des Lebens auf einem Torus, eigene `Anzeige`, Periodensuche |

Ein Ausschnitt aus der Ausgabe von `kleinsprache`:

```
> sei höhe = 4.5
  höhe ← 4.5
…
> 2 ^ 3 ^ 2
  = 512
…
> 2 * (3 + 4
            ^
  Fehler: erwartet: `)`
```

### Kleinere Beispiele

| Beispiel | Inhalt |
|---|---|
| [`fizzbuzz`](beispiele/fizzbuzz/quelle/haupt.rost) | Schleifen, `vergleiche` über Tupel |
| [`primzahlen`](beispiele/primzahlen/quelle/haupt.rost) | Sieb des Eratosthenes, Durchlaufketten, `fenster`, `stücke` |
| [`formen`](beispiele/formen/quelle/haupt.rost) | Strukturen, Merkmale, Merkmalsobjekte, `#[ableiten]`, `Anzeige` |
| [`stapel`](beispiele/stapel/quelle/haupt.rost) | generische Typen, Merkmalsschranken, `Vielleicht`, `solange sei` |
| [`rechner`](beispiele/rechner/quelle/haupt.rost) | rekursive Aufzählungen, `Schachtel`, `?` mit eigenem Fehlertyp |
| [`muster`](beispiele/muster/quelle/haupt.rost) | Mustervergleich: Wächter, Bereiche, `@`-Bindungen, Teilstücke |
| [`fibonacci`](beispiele/fibonacci/quelle/haupt.rost) | ein eigener `Durchlauf`, anonyme Funktionen, Überlaufprüfung |
| [`wortzählung`](beispiele/wortz%C3%A4hlung/quelle/haupt.rost) | `Streutabelle`, Einträge, Sortieren |
| [`datei_lesen`](beispiele/datei_lesen/quelle/haupt.rost) | Dateien lesen, Fehler mit `?` weiterreichen |
| [`fehlerrückgabe`](beispiele/fehlerr%C3%BCckgabe/quelle/haupt.rost) | `haupt` gibt einen eigenen Fehlertyp zurück |
| [`fäden`](beispiele/f%C3%A4den/quelle/haupt.rost) | Fäden, `Arz`, `Sperre`, `verschiebe`-Funktionen |
| [`makros`](beispiele/makros/quelle/haupt.rost) | `makro_regeln!` mit Wiederholungen |
| [`geometrie`](beispiele/geometrie/quelle) | ein Projekt aus mehreren Dateien mit verschachtelten Modulen |
| [`absturz`](beispiele/absturz/quelle/haupt.rost) | ein absichtlicher Absturz und sein deutscher Bericht |

## So funktioniert es

```
quelle/*.rost ──► rost ──► ziel/rust/*.rs ──► cargo / rustc ──► Programm
                   │                              │
                   │  Symbole ersetzen            │  Diagnosen als JSON
                   │  Strengeprüfung              ▼
                   │  Quellkarte  ◄────────────── deutsche Fehlermeldungen
                   ▼
          ziel/laufzeit/  (kleine Laufzeitbibliothek: deutsche Ausgabe und Absturzmeldungen)
```

Rost übersetzt jede `.rost`-Datei Symbol für Symbol in eine `.rs`-Datei. Die
Symbole liefert der Lexer von `rustc` selbst, veröffentlicht als
`ra-ap-rustc_lexer`. Kommentare, Leerraum und Zeilennummern bleiben
unverändert, und eine Quellkarte hält jede Änderung innerhalb einer Zeile fest.

Das Wörterbuch [`woerterbuch/woerterbuch.toml`](woerterbuch/woerterbuch.toml)
ordnet jedem deutschen Wort genau ein englisches zu und umgekehrt. Deshalb wird
jedes Programm einheitlich übersetzt, und Meldungen lassen sich exakt
zurückübersetzen.

Cargo läuft mit JSON-Ausgabe, die englische Darstellung von `rustc` bekommst
du nie zu sehen. Rost gleicht jede Meldung mit den Vorlagen in
[`meldungen.toml`](crates/rost/src/meldungen.toml) ab, rechnet ihre Stellen in
die `.rost`-Datei zurück und stellt sie im gewohnten Stil von `rustc` dar.

Zur Laufzeit verpacken die Formatierungsmakros ihre Argumente, deshalb
erscheinen `wahr`, `Etwas(…)` und deutsche Feldnamen. Ein eigener
Absturzbehandler meldet Abstürze auf Deutsch, und wenn `haupt` einen `Fehler`
zurückgibt, steht auch dieser Bericht auf Deutsch da.

## Aufbau des Repositorys

```
crates/rost/            der Befehl rost (Übersetzer, Diagnosen, Projektverwaltung)
crates/rost-laufzeit/   Laufzeitbibliothek, wird in jedes Projekt eingebettet
woerterbuch/            das Wörterbuch und die Liste englischer Namen der Standardbibliothek
beispiele/              Beispielprogramme mit erwarteter Ausgabe
```

## Das Wörterbuch erweitern

Einen Namen der Standardbibliothek ohne deutschen Eintrag kannst du noch nicht
benutzen. So fügst du einen hinzu:

1. Trag das Paar in den passenden Abschnitt von `woerterbuch/woerterbuch.toml`
   ein, etwa `"teilen_bei" = "split_at"` unter `[methoden]`.
2. Führe `ROST_AKTUALISIEREN=1 cargo test -p rost --test woerterbuch` aus. Der
   Test prüft die Regeln des Wörterbuchs (eindeutig in beide Richtungen, keine
   Überschneidungen, kein Englisch, NFC) und erzeugt die Wortliste der Laufzeit
   neu.

Die Liste der englischen Namen, `woerterbuch/englisch.txt`, entsteht aus der
lokalen Rust-Dokumentation: `cargo run -p rost --example inventar`.

## Tests

```sh
cargo test --workspace
```

- Regeln des Wörterbuchs
- Modultests des Übersetzers
- Meldungen der Strengeprüfung
- deutsche Diagnosen für aufgezeichnete Compilerausgaben fehlerhafter Programme
- vollständige Läufe aller Beispiele
- eine Lecksuche, die fehlschlägt, sobald eine Ausgabe ein Wort von der
  englischen Liste enthält

Nach einer gewollten Änderung erzeugt `ROST_AKTUALISIEREN=1 cargo test` die
erwarteten Dateien neu.

## Grenzen

- Kommazahlen erscheinen mit Punkt (`3.14`), nicht mit deutschem Komma.
- An einigen Stellen kann noch Englisch durchrutschen:
  - Abbrüche, die den Absturzbehandler umgehen (Stapelüberlauf, Speichermangel)
  - `Diagnose`-Ausgabe von Interna der Standardbibliothek, die nicht im
    Wörterbuch stehen
  - `type_name`
  - Meldungen des Betriebssystems, die in der Tabelle der Laufzeit fehlen
- Kisten von Drittanbietern werden noch nicht unterstützt.
- Rost ist ein Experiment und ein Sprachspielzeug, kein Werkzeug für den
  Produktiveinsatz.

## Lizenz

Rost steht nach deiner Wahl unter der
[Apache License, Version 2.0](LICENSE-APACHE) oder der
[MIT-Lizenz](LICENSE-MIT).
