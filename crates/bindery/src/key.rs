//! Physical keys, named after the W3C `KeyboardEvent.code` positions.
//!
//! A [`Key`] is a position on the keyboard, not a character, so a binding
//! keeps working on AZERTY, Dvorak and other layouts. Numpad keys and media
//! keys are not covered yet.

use std::fmt;

const LETTERS: [&str; 26] = [
    "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z",
];
const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
const FKEYS: [&str; 24] = [
    "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "F13", "F14", "F15", "F16", "F17", "F18", "F19", "F20", "F21", "F22", "F23", "F24",
];

/// Canonical name and accepted aliases (aliases are matched case-insensitively).
const NAMED: &[(&str, &[&str])] = &[
    ("Escape", &["esc"]),
    ("Enter", &["return"]),
    ("Space", &["spacebar"]),
    ("Tab", &[]),
    ("Backspace", &["bksp"]),
    ("Delete", &["del"]),
    ("Insert", &["ins"]),
    ("Home", &[]),
    ("End", &[]),
    ("PageUp", &["pgup"]),
    ("PageDown", &["pgdn"]),
    ("ArrowUp", &["up"]),
    ("ArrowDown", &["down"]),
    ("ArrowLeft", &["left"]),
    ("ArrowRight", &["right"]),
    ("Minus", &["-"]),
    ("Equal", &["="]),
    ("BracketLeft", &["["]),
    ("BracketRight", &["]"]),
    ("Backslash", &["\\"]),
    ("IntlBackslash", &[]),
    ("Semicolon", &[";"]),
    ("Quote", &["'"]),
    ("Comma", &[]),
    ("Period", &["."]),
    ("Slash", &["/"]),
    ("Backquote", &["`"]),
];

/// A physical key.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct Key(&'static str);

impl Key {
    /// Parses a key name or alias, case-insensitively: `"s"`, `"F5"`, `"esc"`, `"["`.
    pub fn parse(s: &str) -> Option<Key> {
        let l = s.trim().to_ascii_lowercase();
        if l.is_empty() {
            return None;
        }
        if l.len() == 1 {
            let c = l.as_bytes()[0];
            if c.is_ascii_lowercase() {
                return Some(Key(LETTERS[(c - b'a') as usize]));
            }
            if c.is_ascii_digit() {
                return Some(Key(DIGITS[(c - b'0') as usize]));
            }
        }
        if let Some(i) = FKEYS.iter().position(|k| k.eq_ignore_ascii_case(&l)) {
            return Some(Key(FKEYS[i]));
        }
        for &(name, aliases) in NAMED {
            if name.eq_ignore_ascii_case(&l) || aliases.contains(&l.as_str()) {
                return Some(Key(name));
            }
        }
        None
    }

    /// Canonical display name (`"S"`, `"Escape"`, `"F5"`).
    pub fn name(&self) -> &'static str {
        self.0
    }

    /// Short label for the user: the character on a US keyboard for punctuation
    /// (`"["`, `"-"`), a short word for the rest (`"Esc"`, `"PgUp"`, `"Up"`).
    pub fn label(&self) -> &'static str {
        match self.0 {
            "Minus" => "-",
            "Equal" => "=",
            "BracketLeft" => "[",
            "BracketRight" => "]",
            "Backslash" => "\\",
            "Semicolon" => ";",
            "Quote" => "'",
            "Comma" => ",",
            "Period" => ".",
            "Slash" => "/",
            "Backquote" => "`",
            "Escape" => "Esc",
            "PageUp" => "PgUp",
            "PageDown" => "PgDn",
            "ArrowUp" => "Up",
            "ArrowDown" => "Down",
            "ArrowLeft" => "Left",
            "ArrowRight" => "Right",
            other => other,
        }
    }

    /// The W3C `KeyboardEvent.code` string (`"KeyS"`, `"Digit0"`, `"Escape"`).
    pub fn code(&self) -> String {
        let b = self.0.as_bytes();
        if b.len() == 1 && b[0].is_ascii_uppercase() {
            format!("Key{}", self.0)
        } else if b.len() == 1 && b[0].is_ascii_digit() {
            format!("Digit{}", self.0)
        } else {
            self.0.to_string()
        }
    }

    /// Every key Bindery knows, for building a keyboard view.
    pub fn all() -> impl Iterator<Item = Key> {
        LETTERS
            .iter()
            .chain(DIGITS.iter())
            .chain(FKEYS.iter())
            .copied()
            .chain(NAMED.iter().map(|(n, _)| *n))
            .map(Key)
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_names_and_aliases() {
        assert_eq!(Key::parse("s").unwrap().name(), "S");
        assert_eq!(Key::parse("0").unwrap().name(), "0");
        assert_eq!(Key::parse("f12").unwrap().name(), "F12");
        assert_eq!(Key::parse("ESC").unwrap().name(), "Escape");
        assert_eq!(Key::parse("[").unwrap().name(), "BracketLeft");
        assert_eq!(Key::parse("pgdn").unwrap().name(), "PageDown");
        assert!(Key::parse("").is_none());
        assert!(Key::parse("F25").is_none());
        assert!(Key::parse("banana").is_none());
    }

    #[test]
    fn w3c_codes() {
        assert_eq!(Key::parse("s").unwrap().code(), "KeyS");
        assert_eq!(Key::parse("5").unwrap().code(), "Digit5");
        assert_eq!(Key::parse("f5").unwrap().code(), "F5");
        assert_eq!(Key::parse("up").unwrap().code(), "ArrowUp");
    }

    #[test]
    fn every_key_roundtrips() {
        for k in Key::all() {
            assert_eq!(Key::parse(k.name()), Some(k), "{k}");
        }
    }
}
