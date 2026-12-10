//! Lossless tokenizer: a thin wrapper around `ra-ap-rustc_lexer` (pinned) with our own token type.

use ra_ap_rustc_lexer::{self as rl, FrontmatterAllowed, LiteralKind, TokenKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LitArt {
    Ganz,
    Komma,
    Zeichen,
    Byte,
    Text,
    ByteText,
    CText,
    RohText,
    RohByteText,
    RohCText,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Art {
    Bezeichner,
    RohBezeichner,
    Lebensdauer,
    RohLebensdauer,
    /// `suffix` is the absolute byte offset where the suffix starts (== `ende` if none).
    Literal { art: LitArt, suffix: usize },
    Leerraum,
    Kommentar,
    Zeichen(char),
    Unbekannt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    pub art: Art,
    pub start: usize,
    pub ende: usize,
}

impl Token {
    pub fn ist_trivia(&self) -> bool {
        matches!(self.art, Art::Leerraum | Art::Kommentar)
    }

    pub fn ist(&self, c: char) -> bool {
        self.art == Art::Zeichen(c)
    }

    pub fn text<'a>(&self, quelle: &'a str) -> &'a str {
        &quelle[self.start..self.ende]
    }
}

pub fn zerlege(quelle: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut pos = 0usize;
    for t in rl::tokenize(quelle, FrontmatterAllowed::No) {
        let start = pos;
        let ende = pos + t.len as usize;
        pos = ende;
        let art = match t.kind {
            TokenKind::LineComment { .. } | TokenKind::BlockComment { .. } => Art::Kommentar,
            TokenKind::Whitespace => Art::Leerraum,
            TokenKind::Ident => Art::Bezeichner,
            TokenKind::RawIdent => Art::RohBezeichner,
            TokenKind::Lifetime { .. } => Art::Lebensdauer,
            TokenKind::RawLifetime => Art::RohLebensdauer,
            TokenKind::Literal { kind, suffix_start } => Art::Literal {
                art: match kind {
                    LiteralKind::Int { .. } => LitArt::Ganz,
                    LiteralKind::Float { .. } => LitArt::Komma,
                    LiteralKind::Char { .. } => LitArt::Zeichen,
                    LiteralKind::Byte { .. } => LitArt::Byte,
                    LiteralKind::Str { .. } => LitArt::Text,
                    LiteralKind::ByteStr { .. } => LitArt::ByteText,
                    LiteralKind::CStr { .. } => LitArt::CText,
                    LiteralKind::RawStr { .. } => LitArt::RohText,
                    LiteralKind::RawByteStr { .. } => LitArt::RohByteText,
                    LiteralKind::RawCStr { .. } => LitArt::RohCText,
                },
                suffix: start + suffix_start as usize,
            },
            TokenKind::Semi => Art::Zeichen(';'),
            TokenKind::Comma => Art::Zeichen(','),
            TokenKind::Dot => Art::Zeichen('.'),
            TokenKind::OpenParen => Art::Zeichen('('),
            TokenKind::CloseParen => Art::Zeichen(')'),
            TokenKind::OpenBrace => Art::Zeichen('{'),
            TokenKind::CloseBrace => Art::Zeichen('}'),
            TokenKind::OpenBracket => Art::Zeichen('['),
            TokenKind::CloseBracket => Art::Zeichen(']'),
            TokenKind::At => Art::Zeichen('@'),
            TokenKind::Pound => Art::Zeichen('#'),
            TokenKind::Tilde => Art::Zeichen('~'),
            TokenKind::Question => Art::Zeichen('?'),
            TokenKind::Colon => Art::Zeichen(':'),
            TokenKind::Dollar => Art::Zeichen('$'),
            TokenKind::Eq => Art::Zeichen('='),
            TokenKind::Bang => Art::Zeichen('!'),
            TokenKind::Lt => Art::Zeichen('<'),
            TokenKind::Gt => Art::Zeichen('>'),
            TokenKind::Minus => Art::Zeichen('-'),
            TokenKind::And => Art::Zeichen('&'),
            TokenKind::Or => Art::Zeichen('|'),
            TokenKind::Plus => Art::Zeichen('+'),
            TokenKind::Star => Art::Zeichen('*'),
            TokenKind::Slash => Art::Zeichen('/'),
            TokenKind::Caret => Art::Zeichen('^'),
            TokenKind::Percent => Art::Zeichen('%'),
            _ => Art::Unbekannt,
        };
        tokens.push(Token { art, start, ende });
    }
    tokens
}

/// For every opening delimiter, the index of its matching closing delimiter.
pub fn paare(tokens: &[Token]) -> Vec<Option<usize>> {
    let mut paar = vec![None; tokens.len()];
    let mut stapel: Vec<(usize, char)> = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        if let Art::Zeichen(c) = t.art {
            match c {
                '(' | '[' | '{' => stapel.push((i, c)),
                ')' | ']' | '}' => {
                    let erwartet = match c {
                        ')' => '(',
                        ']' => '[',
                        _ => '{',
                    };
                    if let Some(pos) = stapel.iter().rposition(|&(_, o)| o == erwartet) {
                        let (j, _) = stapel[pos];
                        stapel.truncate(pos);
                        paar[j] = Some(i);
                    }
                }
                _ => {}
            }
        }
    }
    paar
}
