//! Laufzeit für Rost-Programme.
//!
//! Der Rost-Übersetzer bindet diese Kiste in jedes erzeugte Programm ein. Sie
//! sorgt dafür, dass zur Laufzeit nichts Englisches ausgegeben wird:
//! deutsche Formatierung (`wahr`, `Etwas(5)`), deutsche Absturzmeldungen und
//! ein Einstiegspunkt, der Fehler aus `haupt` auf Deutsch meldet.

#![allow(clippy::all)]

mod deutsch;
mod erweiterung;
mod makros;
mod start;
mod wortschatz;

pub mod absturz;
pub mod verdeutschen;

pub use deutsch::Deutsch;
pub use start::{starte, Abschluss};

/// Wird von den erzeugten Dateien eingebunden (`use ::rost_laufzeit::vorspiel::*;`).
pub mod vorspiel {
    pub use crate::erweiterung::{RostErwarten, RostZerlegen, RostZuZeichenkette};
}

#[doc(hidden)]
pub fn untersuchen_ausgabe<T: core::fmt::Debug + ?Sized>(datei: &str, zeile: u32, spalte: u32, text: &str, wert: &T) {
    std::eprintln!("[{datei}:{zeile}:{spalte}] {text} = {:#?}", Deutsch(wert));
}
