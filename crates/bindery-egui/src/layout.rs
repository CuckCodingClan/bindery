//! The on-screen keyboard, based on XKB's `us`, `de` and `fr` basic symbols.
//! Letter legends use conventional uppercase keycap text; dead keys show their accent.
//! XKB LSGT is winit/egui IntlBackslash, and BKSL is Backslash.

/// A cell is `(name, width)`. An empty name is a gap, `@Name` is a modifier
/// key, `#Name` is drawn but does nothing, anything else is a Bindery key name.
type Cell = (&'static str, f32);

/// The physical arrangement and unshifted legends of the on-screen keyboard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyboardLayout {
    #[default]
    UsAnsi,
    GermanIso,
    FrenchIso,
}

impl KeyboardLayout {
    /// Stable identifier suitable for storing as a preference.
    pub const fn as_str(self) -> &'static str {
        match self { Self::UsAnsi => "us-ansi", Self::GermanIso => "de-iso", Self::FrenchIso => "fr-iso" }
    }

    /// Parses a stable layout identifier.
    pub fn from_id(id: &str) -> Option<Self> {
        match id { "us-ansi" => Some(Self::UsAnsi), "de-iso" => Some(Self::GermanIso), "fr-iso" => Some(Self::FrenchIso), _ => None }
    }

    pub(crate) fn legend(self, key: bindery::Key) -> &'static str {
        let n = key.name();
        match self {
            Self::GermanIso => match n {
                "Backquote" => "^", "Minus" => "ß", "Equal" => "´", "Y" => "Z", "Z" => "Y",
                "BracketLeft" => "Ü", "BracketRight" => "+", "Semicolon" => "Ö", "Quote" => "Ä",
                "Backslash" => "#", "IntlBackslash" => "<", "Slash" => "-", _ => key.label(),
            },
            Self::FrenchIso => match n {
                "Backquote" => "²", "1" => "&", "2" => "é", "3" => "\"", "4" => "'", "5" => "(",
                "6" => "-", "7" => "è", "8" => "_", "9" => "ç", "0" => "à", "Minus" => ")", "Equal" => "=",
                "Q" => "A", "W" => "Z", "A" => "Q", "Z" => "W", "BracketLeft" => "^", "BracketRight" => "$",
                "Semicolon" => "M", "Quote" => "ù", "Backslash" => "*", "IntlBackslash" => "<", "M" => ",",
                "Comma" => ";", "Period" => ":", "Slash" => "!", _ => key.label(),
            },
            Self::UsAnsi => key.label(),
        }
    }

    pub(crate) fn chord_label(self, chord: &bindery::Chord, platform: bindery::Platform) -> String {
        let original = chord.label(platform);
        let prefix = original.strip_suffix(chord.key.label()).unwrap_or(&original);
        format!("{prefix}{}", self.legend(chord.key))
    }

    pub(crate) fn binding_label(self, binding: &bindery::Binding, platform: bindery::Platform) -> String {
        binding.chords().iter().map(|c| self.chord_label(c, platform)).collect::<Vec<_>>().join(", ")
    }

    pub(crate) fn rows(self) -> Vec<Vec<Cell>> {
        let mut rows: Vec<Vec<Cell>> = ROWS.iter().map(|r| r.to_vec()).collect();
        if self != Self::UsAnsi {
            // ISO: BKSL is immediately left of Enter on the home row; LSGT
            // is between the shortened left Shift and AB01. Enter spans rows.
            rows[2][13] = ("", 1.5);
            let enter = rows[3].iter().position(|c| c.0 == "Enter").unwrap();
            rows[3].splice(enter..=enter, [("Backslash", 1.0), ("Enter", 1.25)]);
            rows[4][0].1 = 1.25;
            rows[4].insert(1, ("IntlBackslash", 1.0));
        }
        rows
    }
}

/// Width of the whole keyboard in key units: 15 for the main block, a gap, 3 for the navigation block.
pub(crate) const WIDTH: f32 = 18.5;

pub(crate) const ROWS: &[&[Cell]] = &[
    &[
        ("Escape", 1.0),
        ("", 1.0),
        ("F1", 1.0),
        ("F2", 1.0),
        ("F3", 1.0),
        ("F4", 1.0),
        ("", 0.5),
        ("F5", 1.0),
        ("F6", 1.0),
        ("F7", 1.0),
        ("F8", 1.0),
        ("", 0.5),
        ("F9", 1.0),
        ("F10", 1.0),
        ("F11", 1.0),
        ("F12", 1.0),
    ],
    &[
        ("Backquote", 1.0),
        ("1", 1.0),
        ("2", 1.0),
        ("3", 1.0),
        ("4", 1.0),
        ("5", 1.0),
        ("6", 1.0),
        ("7", 1.0),
        ("8", 1.0),
        ("9", 1.0),
        ("0", 1.0),
        ("Minus", 1.0),
        ("Equal", 1.0),
        ("Backspace", 2.0),
        ("", 0.5),
        ("Insert", 1.0),
        ("Home", 1.0),
        ("PageUp", 1.0),
    ],
    &[
        ("Tab", 1.5),
        ("Q", 1.0),
        ("W", 1.0),
        ("E", 1.0),
        ("R", 1.0),
        ("T", 1.0),
        ("Y", 1.0),
        ("U", 1.0),
        ("I", 1.0),
        ("O", 1.0),
        ("P", 1.0),
        ("BracketLeft", 1.0),
        ("BracketRight", 1.0),
        ("Backslash", 1.5),
        ("", 0.5),
        ("Delete", 1.0),
        ("End", 1.0),
        ("PageDown", 1.0),
    ],
    &[
        ("#Caps", 1.75),
        ("A", 1.0),
        ("S", 1.0),
        ("D", 1.0),
        ("F", 1.0),
        ("G", 1.0),
        ("H", 1.0),
        ("J", 1.0),
        ("K", 1.0),
        ("L", 1.0),
        ("Semicolon", 1.0),
        ("Quote", 1.0),
        ("Enter", 2.25),
    ],
    &[
        ("@Shift", 2.25),
        ("Z", 1.0),
        ("X", 1.0),
        ("C", 1.0),
        ("V", 1.0),
        ("B", 1.0),
        ("N", 1.0),
        ("M", 1.0),
        ("Comma", 1.0),
        ("Period", 1.0),
        ("Slash", 1.0),
        ("@Shift", 2.75),
        ("", 1.5),
        ("ArrowUp", 1.0),
    ],
    &[
        ("@Ctrl", 1.5),
        ("@Meta", 1.25),
        ("@Alt", 1.25),
        ("Space", 7.0),
        ("@Alt", 1.25),
        ("@Meta", 1.25),
        ("@Ctrl", 1.5),
        ("", 0.5),
        ("ArrowLeft", 1.0),
        ("ArrowDown", 1.0),
        ("ArrowRight", 1.0),
    ],
];

#[cfg(test)]
mod tests {
    use super::*;
    use bindery::Key;
    use std::collections::BTreeSet;

    #[test]
    fn rows_fit_and_keys_are_real_and_unique() {
        let mut seen = BTreeSet::new();
        for row in ROWS {
            let width: f32 = row.iter().map(|c| c.1).sum();
            assert!(width <= WIDTH + 1e-3, "row too wide: {width}");
            for (name, _) in row.iter().filter(|c| !c.0.is_empty() && !c.0.starts_with(['@', '#'])) {
                let key = Key::parse(name).unwrap_or_else(|| panic!("`{name}` is not a Bindery key"));
                assert_eq!(key.name(), *name, "use the canonical name");
                assert!(seen.insert(key), "`{name}` appears twice");
            }
        }
        // Everything except F13 to F24 is on the keyboard.
        let missing: Vec<&str> = Key::all().filter(|k| !seen.contains(k)).map(|k| k.name()).collect();
        assert_eq!(missing.len(), 13, "{missing:?}");
        assert!(missing.iter().all(|n| n.starts_with('F') || *n == "IntlBackslash"));
    }
}
