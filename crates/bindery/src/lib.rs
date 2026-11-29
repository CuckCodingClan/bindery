//! Bindery: a toolkit-neutral keyboard shortcut registry.
//!
//! Register [`Command`]s with default [`Binding`]s, let the user override them,
//! detect conflicts, and save the overrides. It has no GUI or windowing
//! dependency; adapter crates translate a toolkit's key events into [`Chord`]s.
//!
//! ```
//! use bindery::{Binding, Command, Keymap};
//!
//! let mut keymap = Keymap::new();
//! keymap.register(Command::new("file.save", "Save", "File", &["Mod+S"]));
//! keymap.set_str("file.save", &["Mod+Alt+S"]).unwrap();
//! assert_eq!(keymap.bindings("file.save")[0].to_string(), "Mod+Alt+S");
//! ```

#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
struct ReadmeDoctests;

mod chord;
mod key;
mod keymap;

pub use chord::{Binding, Chord, Modifiers, ParseError, Platform};
pub use key::Key;
pub use keymap::{Command, Conflict, Error, Keymap, GLOBAL};
