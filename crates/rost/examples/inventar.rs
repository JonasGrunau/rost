//! Erzeugt `woerterbuch/englisch.txt`: alle Namen der Standardbibliothek aus der
//! lokalen Rust-Dokumentation (`rustup component add rust-docs`).
//!
//! Aufruf: `cargo run -p rost --example inventar`

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const AUSGESCHLOSSEN: &[&str] = &["arch", "simd", "intrinsics", "os", "autodiff", "assert_matches", "unsafe_binder"];
const ARTEN: &[&str] = &[
    "struct", "enum", "trait", "fn", "macro", "type", "constant", "primitive", "union", "traitalias", "derive",
    "attr", "static", "keyword",
];
const ANKER: &[&str] = &["method.", "tymethod.", "variant.", "associatedtype.", "associatedconstant.", "structfield."];

fn main() {
    let sysroot = Command::new("rustc").args(["--print", "sysroot"]).output().expect("rustc nicht gefunden");
    let sysroot = String::from_utf8_lossy(&sysroot.stdout).trim().to_string();
    let doku = PathBuf::from(sysroot).join("share/doc/rust/html/std");
    if !doku.join("index.html").exists() {
        eprintln!("Keine lokale Dokumentation gefunden. Installiere sie mit `rustup component add rust-docs`.");
        std::process::exit(1);
    }
    let mut namen = BTreeSet::new();
    besuche(&doku, &doku, &mut namen);
    let ausgabe = concat!(env!("CARGO_MANIFEST_DIR"), "/../../woerterbuch/englisch.txt");
    let mut text = String::from(
        "# Englische Namen der Standardbibliothek (erzeugt von `cargo run -p rost --example inventar`).\n\
         # In Rost-Quelltext werden sie abgelehnt, außer sie stehen als Homograph im Wörterbuch.\n",
    );
    for n in &namen {
        text.push_str(n);
        text.push('\n');
    }
    fs::write(ausgabe, text).expect("englisch.txt nicht schreibbar");
    eprintln!("{} Namen nach woerterbuch/englisch.txt geschrieben", namen.len());
}

fn gueltig(n: &str) -> bool {
    n.chars().count() > 1
        && n.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !n.starts_with("__")
}

fn besuche(wurzel: &Path, ordner: &Path, namen: &mut BTreeSet<String>) {
    let Ok(eintraege) = fs::read_dir(ordner) else { return };
    for e in eintraege.flatten() {
        let pfad = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if pfad.is_dir() {
            if ordner == wurzel && AUSGESCHLOSSEN.contains(&name.as_str()) {
                continue;
            }
            if pfad.join("index.html").exists() && gueltig(&name) {
                namen.insert(name.clone());
            }
            besuche(wurzel, &pfad, namen);
            continue;
        }
        let Some(stamm) = name.strip_suffix(".html") else { continue };
        if let Some((art, item)) = stamm.split_once('.') {
            if ARTEN.contains(&art) && gueltig(item) {
                namen.insert(item.to_string());
            }
        }
        let Ok(inhalt) = fs::read_to_string(&pfad) else { continue };
        for teil in inhalt.split("id=\"").skip(1) {
            let Some(ende) = teil.find('"') else { continue };
            let id = &teil[..ende];
            for anker in ANKER {
                if let Some(rest) = id.strip_prefix(anker) {
                    let item = rest.split('-').next().unwrap_or(rest);
                    if gueltig(item) {
                        namen.insert(item.to_string());
                    }
                }
            }
        }
    }
}
