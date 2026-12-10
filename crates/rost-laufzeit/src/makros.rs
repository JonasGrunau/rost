//! Makros, die der Rost-Übersetzer anstelle der englischen Standardmakros einsetzt.

#[doc(hidden)]
#[macro_export]
macro_rules! behaupten {
    ($bed:expr, $text:literal $(,)?) => {
        if !$bed {
            $crate::absturz::behauptung_fehlgeschlagen($text, ::core::option::Option::None)
        }
    };
    ($bed:expr, $text:literal, $($arg:tt)+) => {
        if !$bed {
            $crate::absturz::behauptung_fehlgeschlagen($text, ::core::option::Option::Some(::core::format_args!($($arg)+)))
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! entwicklungs_behaupten {
    ($($arg:tt)*) => { if ::core::cfg!(debug_assertions) { $crate::behaupten!($($arg)*) } };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __rost_vergleich {
    ($op:tt, $l:expr, $r:expr $(,)?) => {
        match (&$l, &$r) {
            (links, rechts) => {
                if !(*links $op *rechts) {
                    $crate::absturz::vergleich_fehlgeschlagen(::core::stringify!($op), &*links, &*rechts, ::core::option::Option::None)
                }
            }
        }
    };
    ($op:tt, $l:expr, $r:expr, $($arg:tt)+) => {
        match (&$l, &$r) {
            (links, rechts) => {
                if !(*links $op *rechts) {
                    $crate::absturz::vergleich_fehlgeschlagen(::core::stringify!($op), &*links, &*rechts, ::core::option::Option::Some(::core::format_args!($($arg)+)))
                }
            }
        }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! behaupten_gleich {
    ($($arg:tt)*) => { $crate::__rost_vergleich!(==, $($arg)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! behaupten_ungleich {
    ($($arg:tt)*) => { $crate::__rost_vergleich!(!=, $($arg)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! entwicklungs_behaupten_gleich {
    ($($arg:tt)*) => { if ::core::cfg!(debug_assertions) { $crate::behaupten_gleich!($($arg)*) } };
}

#[doc(hidden)]
#[macro_export]
macro_rules! entwicklungs_behaupten_ungleich {
    ($($arg:tt)*) => { if ::core::cfg!(debug_assertions) { $crate::behaupten_ungleich!($($arg)*) } };
}

#[doc(hidden)]
#[macro_export]
macro_rules! zu_erledigen {
    () => { $crate::absturz::zu_erledigen(::core::option::Option::None) };
    ($($arg:tt)+) => { $crate::absturz::zu_erledigen(::core::option::Option::Some(::core::format_args!($($arg)+))) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! nicht_umgesetzt {
    () => { $crate::absturz::nicht_umgesetzt(::core::option::Option::None) };
    ($($arg:tt)+) => { $crate::absturz::nicht_umgesetzt(::core::option::Option::Some(::core::format_args!($($arg)+))) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! unerreichbar {
    () => { $crate::absturz::unerreichbar(::core::option::Option::None) };
    ($($arg:tt)+) => { $crate::absturz::unerreichbar(::core::option::Option::Some(::core::format_args!($($arg)+))) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! untersuchen {
    ($d:literal, $z:literal, $s:literal;) => {
        ::std::eprintln!("[{}:{}:{}]", $d, $z, $s)
    };
    ($d:literal, $z:literal, $s:literal; $t:literal => $e:expr $(,)?) => {
        match $e {
            wert => {
                $crate::untersuchen_ausgabe($d, $z, $s, $t, &wert);
                wert
            }
        }
    };
    ($d:literal, $z:literal, $s:literal; $($t:literal => $e:expr),+ $(,)?) => {
        ($($crate::untersuchen!($d, $z, $s; $t => $e)),+,)
    };
}
