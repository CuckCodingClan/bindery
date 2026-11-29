//! Modifiers, chords (modifiers + key) and bindings (one chord, or a sequence).

use crate::key::Key;
use std::fmt;

/// The platform decides what `Mod` means and how labels are drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Platform {
    Mac,
    Other,
}

impl Platform {
    /// The platform this program was compiled for.
    pub fn current() -> Platform {
        if cfg!(target_os = "macos") {
            Platform::Mac
        } else {
            Platform::Other
        }
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum ParseError {
    Empty,
    UnknownKey(String),
    UnknownModifier(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => f.write_str("empty binding"),
            ParseError::UnknownKey(k) => write!(f, "unknown key `{k}`"),
            ParseError::UnknownModifier(m) => write!(f, "unknown modifier `{m}`"),
        }
    }
}

impl std::error::Error for ParseError {}

/// A set of modifier keys. `MOD` is the platform's command modifier: Cmd on
/// macOS, Ctrl elsewhere. It is resolved with [`Chord::resolve`] before two
/// chords are compared.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Debug)]
pub struct Modifiers(u8);

impl Modifiers {
    pub const NONE: Modifiers = Modifiers(0);
    pub const CTRL: Modifiers = Modifiers(1);
    pub const SHIFT: Modifiers = Modifiers(2);
    pub const ALT: Modifiers = Modifiers(4);
    pub const META: Modifiers = Modifiers(8);
    pub const MOD: Modifiers = Modifiers(16);

    pub fn contains(self, other: Modifiers) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// This set with the modifiers in `other` removed.
    pub fn without(self, other: Modifiers) -> Modifiers {
        Modifiers(self.0 & !other.0)
    }

    fn parse(s: &str) -> Option<Modifiers> {
        Some(match s.to_ascii_lowercase().as_str() {
            "mod" => Modifiers::MOD,
            "ctrl" | "control" => Modifiers::CTRL,
            "shift" => Modifiers::SHIFT,
            "alt" | "option" | "opt" => Modifiers::ALT,
            "meta" | "cmd" | "command" | "super" | "win" => Modifiers::META,
            _ => return None,
        })
    }

    fn resolve(self, platform: Platform) -> Modifiers {
        if !self.contains(Modifiers::MOD) {
            return self;
        }
        let rest = Modifiers(self.0 & !Modifiers::MOD.0);
        rest | if platform == Platform::Mac { Modifiers::META } else { Modifiers::CTRL }
    }
}

impl std::ops::BitOr for Modifiers {
    type Output = Modifiers;
    fn bitor(self, rhs: Modifiers) -> Modifiers {
        Modifiers(self.0 | rhs.0)
    }
}

/// Modifiers plus one key, e.g. `Mod+Shift+S`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
pub struct Chord {
    pub mods: Modifiers,
    pub key: Key,
}

impl Chord {
    pub fn new(mods: Modifiers, key: Key) -> Chord {
        Chord { mods, key }
    }

    /// Parses `"Mod+Shift+S"`. The last `+`-separated token is the key.
    pub fn parse(s: &str) -> Result<Chord, ParseError> {
        let s = s.trim();
        if s.is_empty() {
            return Err(ParseError::Empty);
        }
        let mut tokens: Vec<&str> = s.split('+').map(str::trim).collect();
        let key_tok = tokens.pop().unwrap_or("");
        let key = Key::parse(key_tok).ok_or_else(|| ParseError::UnknownKey(key_tok.to_string()))?;
        let mut mods = Modifiers::NONE;
        for t in tokens {
            mods = mods | Modifiers::parse(t).ok_or_else(|| ParseError::UnknownModifier(t.to_string()))?;
        }
        Ok(Chord { mods, key })
    }

    /// Replaces `Mod` with the concrete modifier for `platform`.
    pub fn resolve(self, platform: Platform) -> Chord {
        Chord { mods: self.mods.resolve(platform), key: self.key }
    }

    /// The opposite of [`resolve`](Chord::resolve): replaces the platform's
    /// command modifier (Cmd on macOS, Ctrl elsewhere) with `Mod`. Use it on a
    /// chord recorded from the keyboard, so the saved binding works on every platform.
    pub fn portable(self, platform: Platform) -> Chord {
        let command = if platform == Platform::Mac { Modifiers::META } else { Modifiers::CTRL };
        if !self.mods.contains(command) {
            return self;
        }
        Chord { mods: self.mods.without(command) | Modifiers::MOD, key: self.key }
    }

    /// A label for the user: `⌘⇧S` on macOS, `Ctrl+Shift+S` elsewhere.
    /// `Mod` is shown as the platform's modifier.
    pub fn label(&self, platform: Platform) -> String {
        let c = self.resolve(platform);
        let m = c.mods;
        let mut out = String::new();
        if platform == Platform::Mac {
            for (flag, sym) in [(Modifiers::CTRL, "⌃"), (Modifiers::ALT, "⌥"), (Modifiers::SHIFT, "⇧"), (Modifiers::META, "⌘")] {
                if m.contains(flag) {
                    out.push_str(sym);
                }
            }
            out.push_str(c.key.label());
        } else {
            for (flag, name) in [(Modifiers::CTRL, "Ctrl"), (Modifiers::ALT, "Alt"), (Modifiers::SHIFT, "Shift"), (Modifiers::META, "Meta")] {
                if m.contains(flag) {
                    out.push_str(name);
                    out.push('+');
                }
            }
            out.push_str(c.key.label());
        }
        out
    }
}

/// Canonical, parseable form: `Mod+Ctrl+Alt+Shift+Meta+Key`.
impl fmt::Display for Chord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (flag, name) in [
            (Modifiers::MOD, "Mod"),
            (Modifiers::CTRL, "Ctrl"),
            (Modifiers::ALT, "Alt"),
            (Modifiers::SHIFT, "Shift"),
            (Modifiers::META, "Meta"),
        ] {
            if self.mods.contains(flag) {
                write!(f, "{name}+")?;
            }
        }
        write!(f, "{}", self.key)
    }
}

/// One or more chords pressed in order: `Mod+S`, or `Mod+K, Mod+C`.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Binding(Vec<Chord>);

impl Binding {
    pub fn single(chord: Chord) -> Binding {
        Binding(vec![chord])
    }

    /// Returns `None` for an empty sequence.
    pub fn from_chords(chords: Vec<Chord>) -> Option<Binding> {
        if chords.is_empty() {
            None
        } else {
            Some(Binding(chords))
        }
    }

    /// Parses `"Mod+K, Mod+C"` (comma-separated steps).
    pub fn parse(s: &str) -> Result<Binding, ParseError> {
        let chords = s.split(',').map(Chord::parse).collect::<Result<Vec<_>, _>>()?;
        Ok(Binding(chords))
    }

    pub fn chords(&self) -> &[Chord] {
        &self.0
    }

    pub fn resolve(&self, platform: Platform) -> Binding {
        Binding(self.0.iter().map(|c| c.resolve(platform)).collect())
    }

    /// True if `other`'s steps are the first steps of this binding (or equal).
    pub fn starts_with(&self, other: &Binding) -> bool {
        self.0.len() >= other.0.len() && self.0[..other.0.len()] == other.0[..]
    }

    pub fn label(&self, platform: Platform) -> String {
        self.0.iter().map(|c| c.label(platform)).collect::<Vec<_>>().join(", ")
    }
}

impl fmt::Display for Binding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, c) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{c}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_and_display_roundtrip() {
        for s in ["Mod+S", "Mod+Shift+S", "F5", "Ctrl+Alt+Delete", "Mod+K, Mod+C", "Shift+BracketLeft"] {
            let b = Binding::parse(s).unwrap();
            assert_eq!(b.to_string(), s);
            assert_eq!(Binding::parse(&b.to_string()).unwrap(), b);
        }
    }

    #[test]
    fn display_is_canonical_order_and_aliases_work() {
        assert_eq!(Binding::parse("shift+cmd+s").unwrap().to_string(), "Shift+Meta+S");
        assert_eq!(Chord::parse("Ctrl+-").unwrap().to_string(), "Ctrl+Minus");
        assert_eq!(Chord::parse("alt+[").unwrap().key.name(), "BracketLeft");
    }

    #[test]
    fn errors() {
        assert_eq!(Chord::parse(""), Err(ParseError::Empty));
        assert_eq!(Chord::parse("Ctrl+"), Err(ParseError::UnknownKey(String::new())));
        assert_eq!(Chord::parse("Hyper+S"), Err(ParseError::UnknownModifier("Hyper".into())));
        assert!(Binding::parse("Mod+K, ").is_err());
    }

    #[test]
    fn mod_resolves_per_platform() {
        let c = Chord::parse("Mod+Shift+S").unwrap();
        assert_eq!(c.resolve(Platform::Mac), Chord::parse("Meta+Shift+S").unwrap());
        assert_eq!(c.resolve(Platform::Other), Chord::parse("Ctrl+Shift+S").unwrap());
        assert_eq!(c.label(Platform::Mac), "⇧⌘S");
        assert_eq!(c.label(Platform::Other), "Ctrl+Shift+S");
        assert_eq!(Chord::parse("Mod+BracketLeft").unwrap().label(Platform::Other), "Ctrl+[");
        assert_eq!(Chord::parse("PageDown").unwrap().label(Platform::Other), "PgDn");
    }

    #[test]
    fn portable_undoes_resolve() {
        let c = Chord::parse("Mod+Shift+S").unwrap();
        for p in [Platform::Mac, Platform::Other] {
            assert_eq!(c.resolve(p).portable(p), c);
        }
        // Ctrl on macOS is not the command modifier, so it stays.
        let ctrl = Chord::parse("Ctrl+S").unwrap();
        assert_eq!(ctrl.portable(Platform::Mac), ctrl);
        assert_eq!(ctrl.portable(Platform::Other), Chord::parse("Mod+S").unwrap());
    }

    #[test]
    fn prefix() {
        let a = Binding::parse("Mod+K, Mod+C").unwrap();
        let b = Binding::parse("Mod+K").unwrap();
        assert!(a.starts_with(&b));
        assert!(!b.starts_with(&a));
    }
}
