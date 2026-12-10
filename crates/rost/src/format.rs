//! Format-string analysis for `zeilenausgabe!`, `formatieren!` & co.
//!
//! Works on the *source text* of a string literal: maps identifiers used as
//! inline captures and named counts (`{länge}`, `{:breite$}`), and reports which
//! arguments are used as values (to be wrapped for German output) and which as
//! counts (must stay `usize`).

use std::collections::BTreeSet;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct FormatInfo {
    /// Positional arguments used as a value.
    pub pos_wert: BTreeSet<usize>,
    /// Positional arguments used as width/precision.
    pub pos_zahl: BTreeSet<usize>,
    /// Named arguments / captures used as a value (already mapped), in order of appearance.
    pub namen_wert: Vec<String>,
    /// Named arguments / captures used as width/precision (already mapped).
    pub namen_zahl: BTreeSet<String>,
    /// The rewritten literal (same quotes/hashes, mapped names).
    pub neuer_text: String,
    /// Names found, with their byte offset inside the literal (for error reporting).
    pub namen_orte: Vec<(String, usize)>,
}

/// Splits a string literal's source text into (prefix, content, suffix).
fn zerlege_literal(lit: &str) -> Option<(&str, &str, &str)> {
    let erstes = lit.find('"')?;
    let letztes = lit.rfind('"')?;
    if letztes <= erstes {
        return None;
    }
    let praefix = &lit[..erstes];
    // raw strings: r#"..."#
    let hashes = praefix.chars().filter(|&c| c == '#').count();
    let inhalt_start = erstes + 1;
    let inhalt_ende = letztes;
    let _ = hashes;
    Some((&lit[..inhalt_start], &lit[inhalt_start..inhalt_ende], &lit[inhalt_ende..]))
}

fn ist_bez_start(c: char) -> bool {
    c == '_' || unicode_ident::is_xid_start(c)
}

fn ist_bez_weiter(c: char) -> bool {
    unicode_ident::is_xid_continue(c)
}

/// Analyses a format string literal. `roh` = raw string (no escapes).
/// `abbilden` maps a German identifier to its Rust name.
pub fn analysiere(lit: &str, roh: bool, abbilden: &dyn Fn(&str) -> String) -> Option<FormatInfo> {
    let (vorn, inhalt, hinten) = zerlege_literal(lit)?;
    let mut info = FormatInfo::default();
    let mut neu = String::with_capacity(lit.len());
    neu.push_str(vorn);
    let basis = vorn.len();
    let zeichen: Vec<(usize, char)> = inhalt.char_indices().collect();
    let mut i = 0;
    let mut naechste_pos = 0usize;

    while i < zeichen.len() {
        let (off, c) = zeichen[i];
        if !roh && c == '\\' {
            // copy escape sequence verbatim
            let start = off;
            i += 1;
            if i < zeichen.len() && zeichen[i].1 == 'u' {
                while i < zeichen.len() && zeichen[i].1 != '}' {
                    i += 1;
                }
            }
            i += 1;
            let ende = if i < zeichen.len() { zeichen[i].0 } else { inhalt.len() };
            neu.push_str(&inhalt[start..ende]);
            continue;
        }
        if c == '{' {
            if i + 1 < zeichen.len() && zeichen[i + 1].1 == '{' {
                neu.push_str("{{");
                i += 2;
                continue;
            }
            // find closing brace
            let mut j = i + 1;
            while j < zeichen.len() && zeichen[j].1 != '}' {
                j += 1;
            }
            if j >= zeichen.len() {
                // malformed; copy rest and let rustc complain
                neu.push_str(&inhalt[off..]);
                break;
            }
            let innen_start = zeichen[i].0 + 1;
            let innen_ende = zeichen[j].0;
            let innen = &inhalt[innen_start..innen_ende];
            let (arg, spec) = match innen.find(':') {
                Some(p) => (&innen[..p], Some(&innen[p + 1..])),
                None => (innen, None),
            };
            neu.push('{');

            // precision `.*` consumes a positional argument before the value
            let mut stern = false;
            let mut neue_spec = String::new();
            if let Some(spec) = spec {
                neue_spec = analysiere_spec(spec, &mut info, &mut stern, &mut naechste_pos, abbilden, basis + innen_start + arg.len() + 1);
            }

            // the argument itself
            let arg_trim = arg.trim();
            if arg_trim.is_empty() {
                info.pos_wert.insert(naechste_pos);
                naechste_pos += 1;
                neu.push_str(arg);
            } else if arg_trim.chars().all(|c| c.is_ascii_digit()) {
                info.pos_wert.insert(arg_trim.parse().unwrap_or(0));
                neu.push_str(arg);
            } else if arg_trim.chars().next().is_some_and(ist_bez_start)
                && arg_trim.chars().all(ist_bez_weiter)
            {
                let name = crate::woerterbuch::nfc(arg_trim);
                let ziel = abbilden(&name);
                info.namen_orte.push((name, basis + innen_start));
                if !info.namen_wert.contains(&ziel) {
                    info.namen_wert.push(ziel.clone());
                }
                neu.push_str(&ziel);
            } else {
                neu.push_str(arg);
            }
            if spec.is_some() {
                neu.push(':');
                neu.push_str(&neue_spec);
            }
            neu.push('}');
            let _ = stern;
            i = j + 1;
            continue;
        }
        if c == '}' && i + 1 < zeichen.len() && zeichen[i + 1].1 == '}' {
            neu.push_str("}}");
            i += 2;
            continue;
        }
        neu.push(c);
        i += 1;
    }
    neu.push_str(hinten);
    info.neuer_text = neu;
    Some(info)
}

/// Parses `[[fill]align][sign]['#']['0'][width]['.' precision][type]` and
/// rewrites named counts. Returns the rewritten spec.
fn analysiere_spec(
    spec: &str,
    info: &mut FormatInfo,
    stern: &mut bool,
    naechste_pos: &mut usize,
    abbilden: &dyn Fn(&str) -> String,
    spec_basis: usize,
) -> String {
    let z: Vec<(usize, char)> = spec.char_indices().collect();
    let mut i = 0;
    let mut out = String::new();
    let ist_align = |c: char| matches!(c, '<' | '^' | '>');
    // fill + align
    if z.len() >= 2 && ist_align(z[1].1) {
        out.push(z[0].1);
        out.push(z[1].1);
        i = 2;
    } else if !z.is_empty() && ist_align(z[0].1) {
        out.push(z[0].1);
        i = 1;
    }
    // sign, #, 0
    while i < z.len() && matches!(z[i].1, '+' | '-' | '#') {
        out.push(z[i].1);
        i += 1;
    }
    // `0` flag, unless it is the positional count `0$`
    if i < z.len() && z[i].1 == '0' && !(i + 1 < z.len() && z[i + 1].1 == '$') {
        out.push('0');
        i += 1;
    }
    // width
    i = zaehler(&z, i, spec, &mut out, info, abbilden, spec_basis);
    // precision
    if i < z.len() && z[i].1 == '.' {
        out.push('.');
        i += 1;
        if i < z.len() && z[i].1 == '*' {
            out.push('*');
            *stern = true;
            info.pos_zahl.insert(*naechste_pos);
            *naechste_pos += 1;
            i += 1;
        } else {
            i = zaehler(&z, i, spec, &mut out, info, abbilden, spec_basis);
        }
    }
    // type (rest)
    if i < z.len() {
        out.push_str(&spec[z[i].0..]);
    }
    out
}

/// Parses a count: integer, `N$` or `name$`. Returns the new index.
fn zaehler(
    z: &[(usize, char)],
    mut i: usize,
    spec: &str,
    out: &mut String,
    info: &mut FormatInfo,
    abbilden: &dyn Fn(&str) -> String,
    spec_basis: usize,
) -> usize {
    let start = i;
    if i < z.len() && z[i].1.is_ascii_digit() {
        while i < z.len() && z[i].1.is_ascii_digit() {
            i += 1;
        }
        let ende = if i < z.len() { z[i].0 } else { spec.len() };
        let zahl = &spec[z[start].0..ende];
        if i < z.len() && z[i].1 == '$' {
            info.pos_zahl.insert(zahl.parse().unwrap_or(0));
            out.push_str(zahl);
            out.push('$');
            return i + 1;
        }
        out.push_str(zahl);
        return i;
    }
    if i < z.len() && ist_bez_start(z[i].1) {
        let mut j = i;
        while j < z.len() && ist_bez_weiter(z[j].1) {
            j += 1;
        }
        if j < z.len() && z[j].1 == '$' {
            let ende = z[j].0;
            let name = crate::woerterbuch::nfc(&spec[z[i].0..ende]);
            let ziel = abbilden(&name);
            info.namen_orte.push((name, spec_basis + z[i].0));
            info.namen_zahl.insert(ziel.clone());
            out.push_str(&ziel);
            out.push('$');
            return j + 1;
        }
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    fn abb(s: &str) -> String {
        match s {
            "länge" => "len".into(),
            other => other.into(),
        }
    }

    #[test]
    fn einfache_platzhalter() {
        let i = analysiere("\"{} und {}\"", false, &abb).unwrap();
        assert_eq!(i.pos_wert, [0, 1].into_iter().collect());
        assert_eq!(i.neuer_text, "\"{} und {}\"");
    }

    #[test]
    fn eingefangene_namen_werden_abgebildet() {
        let i = analysiere("\"{länge:>5} {x:?}\"", false, &abb).unwrap();
        assert_eq!(i.neuer_text, "\"{len:>5} {x:?}\"");
        assert_eq!(i.namen_wert, vec!["len".to_string(), "x".to_string()]);
    }

    #[test]
    fn zaehler_werden_nicht_als_wert_gezaehlt() {
        let i = analysiere("\"{:.*} {:breite$} {0:1$}\"", false, &abb).unwrap();
        assert!(i.pos_zahl.contains(&0));
        assert!(i.pos_wert.contains(&1));
        assert!(i.namen_zahl.contains("breite"));
        assert!(i.pos_zahl.contains(&1));
    }

    #[test]
    fn escapes_und_doppelte_klammern() {
        let i = analysiere("\"{{länge}} \\u{1F600} {länge}\"", false, &abb).unwrap();
        assert_eq!(i.neuer_text, "\"{{länge}} \\u{1F600} {len}\"");
        assert_eq!(i.namen_wert, vec!["len".to_string()]);
    }

    #[test]
    fn rohe_zeichenketten() {
        let i = analysiere("r#\"{länge}\"#", true, &abb).unwrap();
        assert_eq!(i.neuer_text, "r#\"{len}\"#");
    }
}
