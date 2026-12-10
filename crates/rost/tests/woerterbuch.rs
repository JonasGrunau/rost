use rost::woerterbuch::{pruefe, woerterbuch, wortschatz_quelle};

const INVENTAR: &str = include_str!("../../../woerterbuch/englisch.txt");

#[test]
fn invarianten() {
    let probleme = pruefe(woerterbuch(), INVENTAR);
    assert!(probleme.is_empty(), "Wörterbuch-Probleme:\n{}", probleme.join("\n"));
}

#[test]
fn wortschatz_ist_aktuell() {
    let pfad = concat!(env!("CARGO_MANIFEST_DIR"), "/../rost-laufzeit/src/wortschatz.rs");
    let erwartet = wortschatz_quelle(woerterbuch());
    let ist = std::fs::read_to_string(pfad).unwrap_or_default();
    if std::env::var_os("ROST_AKTUALISIEREN").is_some() {
        if ist != erwartet {
            std::fs::write(pfad, &erwartet).unwrap();
        }
        return;
    }
    assert!(ist == erwartet, "wortschatz.rs ist veraltet: ROST_AKTUALISIEREN=1 cargo test -p rost --test woerterbuch");
}
