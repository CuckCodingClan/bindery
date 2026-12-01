//! Translating egui input into Bindery types, and finding the command a key press triggers.

use bindery::{Binding, Chord, Command, Key, Keymap, Modifiers};

/// Maps an egui key to a Bindery key. Returns `None` for keys Bindery does not
/// cover (modifier keys, media keys, F25 and above).
///
/// egui's shifted symbols (`:`, `?`, `{` ...) map to the key that types them on
/// a US layout. They only show up when the platform does not report a physical key.
pub fn key_from_egui(key: egui::Key) -> Option<Key> {
    use egui::Key as K;
    let name = match key {
        K::ArrowDown => "ArrowDown",
        K::ArrowUp => "ArrowUp",
        K::ArrowLeft => "ArrowLeft",
        K::ArrowRight => "ArrowRight",
        K::Equals | K::Plus => "Equal",
        K::OpenBracket | K::OpenCurlyBracket => "BracketLeft",
        K::CloseBracket | K::CloseCurlyBracket => "BracketRight",
        K::Backtick => "Backquote",
        K::Semicolon | K::Colon => "Semicolon",
        K::Backslash | K::Pipe => "Backslash",
        K::Slash | K::Questionmark => "Slash",
        K::Exclamationmark => "1",
        other => other.name(),
    };
    Key::parse(name)
}

/// The concrete modifiers egui reports as held. Never contains `Mod`.
pub fn modifiers_from_egui(m: egui::Modifiers) -> Modifiers {
    let mut out = Modifiers::NONE;
    for (held, flag) in [(m.ctrl, Modifiers::CTRL), (m.shift, Modifiers::SHIFT), (m.alt, Modifiers::ALT), (m.mac_cmd, Modifiers::META)] {
        if held {
            out = out | flag;
        }
    }
    out
}

/// The chord for an egui key event, preferring the physical key so bindings
/// follow key positions, not the active layout.
pub fn chord_from_egui(key: egui::Key, physical_key: Option<egui::Key>, modifiers: egui::Modifiers) -> Option<Chord> {
    let key = physical_key.and_then(key_from_egui).or_else(|| key_from_egui(key))?;
    Some(Chord::new(modifiers_from_egui(modifiers), key))
}

fn is_function_key(key: Key) -> bool {
    let n = key.name();
    n.len() > 1 && n.starts_with('F') && n[1..].bytes().all(|b| b.is_ascii_digit())
}

/// Returns the command triggered by a key press this frame in `scope`, and
/// consumes that key event. Call it once per frame.
///
/// While a text field has focus, plain keys and Shift+key are left alone so the
/// user can type; chords with Ctrl, Alt or Cmd and the function keys still fire.
///
/// Skip this while [`KeymapEditor::is_recording`](crate::KeymapEditor::is_recording)
/// is true, or the key the user is recording will trigger a command instead.
/// Only single-chord bindings are matched; sequences such as `Mod+K, Mod+C` are not yet.
pub fn triggered<'a>(ctx: &egui::Context, keymap: &'a Keymap, scope: &str) -> Option<&'a Command> {
    let typing = ctx.egui_wants_keyboard_input();
    ctx.input_mut(|i| {
        let mut hit = None;
        i.events.retain(|event| {
            if hit.is_some() {
                return true;
            }
            let egui::Event::Key { key, physical_key, pressed: true, modifiers, .. } = event else {
                return true;
            };
            let Some(chord) = chord_from_egui(*key, *physical_key, *modifiers) else {
                return true;
            };
            let plain = chord.mods.without(Modifiers::SHIFT).is_empty();
            if typing && plain && !is_function_key(chord.key) {
                return true;
            }
            hit = keymap.lookup(&Binding::single(chord), scope);
            hit.is_none()
        });
        hit
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn every_bindery_key_is_reachable_from_egui() {
        let reachable: BTreeSet<Key> = egui::Key::ALL.iter().filter_map(|k| key_from_egui(*k)).collect();
        let all: BTreeSet<Key> = Key::all().collect();
        assert_eq!(reachable, all);
    }

    #[test]
    fn maps_names_that_differ() {
        assert_eq!(key_from_egui(egui::Key::Num7).unwrap().name(), "7");
        assert_eq!(key_from_egui(egui::Key::Equals).unwrap().name(), "Equal");
        assert_eq!(key_from_egui(egui::Key::OpenBracket).unwrap().name(), "BracketLeft");
        assert_eq!(key_from_egui(egui::Key::Backtick).unwrap().name(), "Backquote");
        assert_eq!(key_from_egui(egui::Key::ArrowLeft).unwrap().name(), "ArrowLeft");
        assert!(key_from_egui(egui::Key::F25).is_none());
        assert!(key_from_egui(egui::Key::ShiftLeft).is_none());
    }

    #[test]
    fn physical_key_wins_over_the_logical_key() {
        // AZERTY: the key in the Q position types "A".
        let c = chord_from_egui(egui::Key::A, Some(egui::Key::Q), egui::Modifiers::CTRL).unwrap();
        assert_eq!(c.to_string(), "Ctrl+Q");
        let c = chord_from_egui(egui::Key::A, None, egui::Modifiers::SHIFT).unwrap();
        assert_eq!(c.to_string(), "Shift+A");
    }
}
