//! Methoden, die in Rost anders arbeiten als ihr englisches Gegenstück.

use core::any::type_name;
use core::fmt;
use core::str::FromStr;

use crate::Deutsch;

/// `x.zu_zeichenkette()` – wie `to_string`, aber mit deutscher Formatierung (`wahr`).
pub trait RostZuZeichenkette {
    fn __rost_zu_zeichenkette(&self) -> String;
}

impl<T: fmt::Display + ?Sized> RostZuZeichenkette for T {
    fn __rost_zu_zeichenkette(&self) -> String {
        format!("{}", Deutsch(self))
    }
}

/// `text.zerlegen::<T>()` – wie `parse`, versteht aber `wahr` und `falsch`.
pub trait RostZerlegen {
    fn __rost_zerlegen<F: FromStr>(&self) -> Result<F, F::Err>;
}

impl RostZerlegen for str {
    fn __rost_zerlegen<F: FromStr>(&self) -> Result<F, F::Err> {
        if type_name::<F>() == "bool" {
            let t = match self {
                "wahr" => "true",
                "falsch" => "false",
                // the English spellings are not valid Rost
                "true" | "false" => "\u{0}",
                s => s,
            };
            return t.parse();
        }
        self.parse()
    }
}

/// `x.erwarten("…")` – wie `expect`, mit deutscher Absturzmeldung.
pub trait RostErwarten<T> {
    fn __rost_erwarten(self, nachricht: &str) -> T;
}

impl<T> RostErwarten<T> for Option<T> {
    #[track_caller]
    fn __rost_erwarten(self, nachricht: &str) -> T {
        match self {
            Some(t) => t,
            None => panic!("{nachricht}"),
        }
    }
}

impl<T, E: fmt::Debug> RostErwarten<T> for Result<T, E> {
    #[track_caller]
    fn __rost_erwarten(self, nachricht: &str) -> T {
        match self {
            Ok(t) => t,
            Err(e) => panic!("{nachricht}: {:?}", Deutsch(&e)),
        }
    }
}
