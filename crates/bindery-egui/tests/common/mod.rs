//! Shared fixtures for the headless tests.
#![allow(dead_code)]

use bindery::{Command, Keymap, Platform};
use bindery_egui::KeymapEditor;
use egui_kittest::{Harness, HarnessBuilder};

/// Editor and keymap, as a host app would keep them.
pub struct State {
    pub keymap: Keymap,
    pub editor: KeymapEditor,
    pub changed: bool,
}

/// A small keymap on a fixed platform, so tests do not depend on the host OS.
pub fn small_keymap() -> Keymap {
    let mut keymap = Keymap::with_platform(Platform::Other);
    keymap.register(Command::new("file.save", "Save", "File", &["Mod+S"]));
    keymap.register(Command::new("file.open", "Open", "File", &["Mod+O"]));
    keymap.register(Command::new("edit.undo", "Undo", "Edit", &["Mod+Z"]));
    keymap.register(Command::new("edit.find", "Find", "Edit", &["Mod+F"]));
    keymap.register(Command::new("app.quit", "Quit", "General", &["Mod+Q"]).locked());
    keymap
}

/// About fifteen commands in four groups, two scopes, one locked, one default clash.
pub fn demo_keymap() -> Keymap {
    let mut keymap = Keymap::with_platform(Platform::Other);
    let commands = [
        Command::new("file.new", "New", "File", &["Mod+N"]),
        Command::new("file.open", "Open", "File", &["Mod+O"]),
        Command::new("file.save", "Save", "File", &["Mod+S"]),
        Command::new("file.save_as", "Save As", "File", &["Mod+Shift+S"]),
        Command::new("edit.undo", "Undo", "Edit", &["Mod+Z"]),
        Command::new("edit.redo", "Redo", "Edit", &["Mod+Shift+Z", "Mod+Y"]),
        Command::new("edit.find", "Find", "Edit", &["Mod+F"]),
        Command::new("edit.duplicate_line", "Duplicate Line", "Edit", &["Mod+D"]),
        Command::new("view.zoom_in", "Zoom In", "View", &["Mod+Equal"]),
        Command::new("view.zoom_out", "Zoom Out", "View", &["Mod+Minus"]),
        Command::new("view.fit", "Fit to Window", "View", &["Mod+0"]),
        Command::new("view.fullscreen", "Full Screen", "View", &["F11"]),
        Command::new("canvas.delete", "Delete Selection", "Canvas", &["Delete"]).scope("canvas"),
        Command::new("canvas.group", "Group", "Canvas", &["Mod+G"]).scope("canvas"),
        Command::new("canvas.duplicate", "Duplicate", "Canvas", &["Mod+D"]).scope("canvas"),
        Command::new("app.cancel", "Cancel", "General", &["Escape"]).locked(),
    ];
    for command in commands {
        keymap.register(command);
    }
    keymap
}

pub fn builder() -> HarnessBuilder<State> {
    Harness::builder().with_size(egui::vec2(1100.0, 700.0))
}

/// A harness that draws the editor over `keymap` every frame.
pub fn harness(keymap: Keymap) -> Harness<'static, State> {
    builder().build_ui_state(
        |ui, state| {
            state.changed |= state.editor.show(ui, &mut state.keymap).changed;
        },
        State { keymap, editor: KeymapEditor::default(), changed: false },
    )
}

/// The bindings of a command as canonical strings.
pub fn bindings(keymap: &Keymap, id: &str) -> Vec<String> {
    keymap.bindings(id).iter().map(|b| b.to_string()).collect()
}
