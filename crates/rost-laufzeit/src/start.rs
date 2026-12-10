use std::fmt;
use std::process::ExitCode;

use crate::{absturz, Deutsch};

/// Was `haupt` zurückgeben darf.
pub trait Abschluss {
    fn abschluss(self) -> ExitCode;
}

impl Abschluss for () {
    fn abschluss(self) -> ExitCode {
        ExitCode::SUCCESS
    }
}

impl Abschluss for ExitCode {
    fn abschluss(self) -> ExitCode {
        self
    }
}

impl<T: Abschluss, E: fmt::Debug> Abschluss for Result<T, E> {
    fn abschluss(self) -> ExitCode {
        match self {
            Ok(t) => t.abschluss(),
            Err(e) => {
                eprintln!("Fehler: {:?}", Deutsch(&e));
                ExitCode::FAILURE
            }
        }
    }
}

/// Einstiegspunkt: installiert die deutsche Absturzmeldung und ruft `haupt` auf.
pub fn starte<T: Abschluss>(haupt: fn() -> T) -> ExitCode {
    absturz::installiere();
    haupt().abschluss()
}
