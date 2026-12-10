//! `rost` – die Werkzeugkette für Rost, Rust auf Deutsch.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rost::meldung::{ea_fehler, Meldung};
use rost::projekt::{self, Auftrag, Konsole, Optionen, Profil, Projekt};
use rost::uebersetzer::{self, Eingabe};
use rost::woerterbuch::nfc;

const HILFE: &str = "\
Rost – Rust auf Deutsch

Aufruf: rost <befehl> [optionen]

Befehle:
  neu <name>          Neues Projekt anlegen
  baue                Projekt übersetzen und bauen
  starte [-- …]       Projekt bauen und ausführen; Argumente nach `--`
                      gehen an das Programm
  prüfe               Projekt auf Fehler prüfen, ohne zu bauen
  übersetze <datei>   Den erzeugten Rust-Code einer Datei anzeigen
  säubere             Den Ordner `ziel/` löschen
  hilfe               Diese Hilfe anzeigen

Optionen:
  --freigabe          Optimiert bauen (Freigabeprofil)
  --urtext            Unübersetzte Compilermeldungen im Original zeigen
  --fassung           Fassung von rost anzeigen
";

struct Aufruf {
    befehl: Option<String>,
    argumente: Vec<String>,
    programm_argumente: Vec<String>,
    freigabe: bool,
    urtext: bool,
}

fn zerlege_aufruf() -> Result<Aufruf, Meldung> {
    let mut a = Aufruf { befehl: None, argumente: Vec::new(), programm_argumente: Vec::new(), freigabe: false, urtext: false };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let arg = nfc(&arg);
        match arg.as_str() {
            "--" => {
                a.programm_argumente.extend(args.by_ref());
                break;
            }
            "--freigabe" => a.freigabe = true,
            "--urtext" => a.urtext = true,
            "--fassung" | "-f" => a.befehl = Some("fassung".into()),
            "--hilfe" | "-h" => a.befehl = Some("hilfe".into()),
            s if s.starts_with('-') => {
                return Err(Meldung::fehler(format!("Unbekannte Option `{s}`")).mit_hilfe("siehe `rost hilfe`"));
            }
            _ if a.befehl.is_none() => a.befehl = Some(arg),
            _ => a.argumente.push(arg),
        }
    }
    Ok(a)
}

fn main() -> ExitCode {
    let konsole = Konsole::neu();
    let aufruf = match zerlege_aufruf() {
        Ok(a) => a,
        Err(m) => return melde(&konsole, m),
    };
    let opt = Optionen {
        profil: if aufruf.freigabe { Profil::Freigabe } else { Profil::Entwicklung },
        urtext: aufruf.urtext,
    };
    match aufruf.befehl.as_deref() {
        None | Some("hilfe") => {
            print!("{HILFE}");
            ExitCode::SUCCESS
        }
        Some("fassung") => {
            println!("rost {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("neu") => neu(&konsole, &aufruf),
        Some("baue") => bauen(&konsole, &opt, Auftrag::Bauen).map(|_| ExitCode::SUCCESS).unwrap_or(ExitCode::FAILURE),
        Some("prüfe") => bauen(&konsole, &opt, Auftrag::Pruefen).map(|_| ExitCode::SUCCESS).unwrap_or(ExitCode::FAILURE),
        Some("starte") => starte(&konsole, &opt, &aufruf),
        Some("übersetze") => zeige_rust(&konsole, &aufruf),
        Some("säubere") => saeubere(&konsole),
        Some(b) => {
            let mut m = Meldung::fehler(format!("Unbekannter Befehl `{b}`"));
            let vorschlag = match b {
                "pruefe" => Some("prüfe"),
                "uebersetze" => Some("übersetze"),
                "saeubere" => Some("säubere"),
                "new" => Some("neu"),
                "build" => Some("baue"),
                "run" => Some("starte"),
                "check" => Some("prüfe"),
                "clean" => Some("säubere"),
                "help" => Some("hilfe"),
                _ => None,
            };
            m = match vorschlag {
                Some(v) => m.mit_hilfe(format!("meintest du `rost {v}`?")),
                None => m.mit_hilfe("siehe `rost hilfe`"),
            };
            melde(&konsole, m)
        }
    }
}

fn melde(konsole: &Konsole, m: Meldung) -> ExitCode {
    konsole.meldungen(&[m], &HashMap::new(), false);
    ExitCode::FAILURE
}

fn neu(konsole: &Konsole, aufruf: &Aufruf) -> ExitCode {
    let Some(pfad) = aufruf.argumente.first() else {
        return melde(konsole, Meldung::fehler("Es fehlt der Name des Projekts").mit_hilfe("Aufruf: `rost neu <name>`"));
    };
    let ordner = PathBuf::from(pfad);
    let name = ordner.file_name().map(|n| nfc(&n.to_string_lossy())).unwrap_or_default();
    match projekt::neu(&ordner, &name) {
        Ok(()) => {
            konsole.status("Angelegt", &format!("Rost-Projekt `{name}`"));
            ExitCode::SUCCESS
        }
        Err(m) => melde(konsole, m),
    }
}

fn lade_projekt(konsole: &Konsole) -> Result<Projekt, ()> {
    let hier = std::env::current_dir().unwrap_or_default();
    Projekt::finde(&hier).map_err(|m| {
        let _ = melde(konsole, m);
    })
}

fn bauen(konsole: &Konsole, opt: &Optionen, auftrag: Auftrag) -> Result<(Projekt, Option<PathBuf>), ()> {
    let p = lade_projekt(konsole)?;
    konsole.status("Übersetze", &format!("{} (quelle/ → ziel/rust/)", p.name));
    let dateien = match p.uebersetze() {
        Ok(d) => d,
        Err((fehler, quellen)) => {
            konsole.meldungen(&fehler, &quellen, false);
            let n = fehler.len();
            let m = Meldung::fehler(format!(
                "`{}` konnte wegen {} nicht übersetzt werden",
                p.name,
                if n == 1 { "1 Fehler".to_string() } else { format!("{n} Fehlern") }
            ));
            konsole.meldungen(&[m], &quellen, false);
            return Err(());
        }
    };
    if let Err(e) = p.schreibe(&dateien) {
        let _ = melde(konsole, Meldung::fehler(format!("`ziel/` kann nicht geschrieben werden: {}", ea_fehler(&e))));
        return Err(());
    }
    let programm = p.kompiliere(&dateien, auftrag, opt, konsole)?;
    Ok((p, programm))
}

fn starte(konsole: &Konsole, opt: &Optionen, aufruf: &Aufruf) -> ExitCode {
    let Ok((p, Some(programm))) = bauen(konsole, opt, Auftrag::Bauen) else {
        return ExitCode::FAILURE;
    };
    let mut argumente = aufruf.argumente.clone();
    argumente.extend(aufruf.programm_argumente.iter().cloned());
    konsole.status("Starte", &p.anzeigepfad(&programm));
    match std::process::Command::new(&programm).args(&argumente).status() {
        Ok(s) => match s.code() {
            Some(c) => ExitCode::from(c.clamp(0, 255) as u8),
            None => {
                let _ = melde(konsole, Meldung::fehler("Das Programm wurde durch ein Signal beendet"));
                ExitCode::FAILURE
            }
        },
        Err(e) => melde(konsole, Meldung::fehler(format!("Das Programm konnte nicht gestartet werden: {}", ea_fehler(&e)))),
    }
}

fn zeige_rust(konsole: &Konsole, aufruf: &Aufruf) -> ExitCode {
    let Some(datei) = aufruf.argumente.first() else {
        return melde(konsole, Meldung::fehler("Es fehlt die Datei").mit_hilfe("Aufruf: `rost übersetze quelle/haupt.rost`"));
    };
    let quelle = match std::fs::read_to_string(datei) {
        Ok(q) => q,
        Err(e) => return melde(konsole, Meldung::fehler(format!("`{datei}` kann nicht gelesen werden: {}", ea_fehler(&e)))),
    };
    let wurzel = Path::new(datei).file_name().is_some_and(|n| nfc(&n.to_string_lossy()) == "haupt.rost");
    let u = uebersetzer::uebersetze(&Eingabe { pfad: datei, quelle: &quelle, wurzel });
    if !u.fehler.is_empty() {
        let quellen = HashMap::from([(datei.clone(), quelle)]);
        konsole.meldungen(&u.fehler, &quellen, false);
        return ExitCode::FAILURE;
    }
    print!("{}", u.rust);
    ExitCode::SUCCESS
}

fn saeubere(konsole: &Konsole) -> ExitCode {
    let Ok(p) = lade_projekt(konsole) else { return ExitCode::FAILURE };
    let ziel = p.ziel();
    if ziel.exists() {
        if let Err(e) = std::fs::remove_dir_all(&ziel) {
            return melde(konsole, Meldung::fehler(format!("`ziel/` kann nicht gelöscht werden: {}", ea_fehler(&e))));
        }
    }
    konsole.status("Gesäubert", &p.anzeigepfad(&ziel));
    ExitCode::SUCCESS
}
