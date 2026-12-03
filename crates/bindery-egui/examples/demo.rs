//! A small app with the shortcut editor in its window.
//!
//! Run it with `cargo run -p bindery-egui --example demo`. Changes are saved to
//! `bindery-demo-keymap.json` in the working directory and loaded at start-up.

use bindery::{Command, Keymap};
use bindery_egui::{triggered, KeyboardLayout, KeymapEditor};
use egui::{CentralPanel, Panel};

const SAVE_FILE: &str = "bindery-demo-keymap.json";
const LAYOUT_FILE: &str = "bindery-demo-layout.txt";
/// The scope the demo window is "in". Commands of the `canvas` scope win over `global` ones.
const ACTIVE_SCOPE: &str = "canvas";

fn build_keymap() -> Keymap {
    let mut keymap = Keymap::new();
    let commands = [
        Command::new("file.new", "New", "File", &["Mod+N"]),
        Command::new("file.open", "Open", "File", &["Mod+O"]),
        Command::new("file.save", "Save", "File", &["Mod+S"]),
        Command::new("file.save_as", "Save As", "File", &["Mod+Shift+S"]),
        Command::new("edit.undo", "Undo", "Edit", &["Mod+Z"]),
        Command::new("edit.redo", "Redo", "Edit", &["Mod+Shift+Z", "Mod+Y"]),
        Command::new("edit.find", "Find", "Edit", &["Mod+F"]),
        // Deliberately clashes with `canvas.duplicate`: a global and a canvas command share Mod+D.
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

struct Demo {
    keymap: Keymap,
    editor: KeymapEditor,
    last: String,
}

impl Demo {
    fn new() -> Demo {
        let mut keymap = build_keymap();
        let last = match std::fs::read_to_string(SAVE_FILE) {
            Ok(text) => match keymap.load_json(&text) {
                Ok(_) => format!("Loaded {SAVE_FILE}"),
                Err(e) => format!("Could not load {SAVE_FILE}: {e}"),
            },
            Err(_) => "Press a shortcut".to_owned(),
        };
        let mut editor = KeymapEditor::default();
        if let Ok(preference) = std::fs::read_to_string(LAYOUT_FILE) {
            if let Some(layout) = KeyboardLayout::from_id(preference.trim()) {
                editor.set_keyboard_layout(layout);
            }
        }
        Demo { keymap, editor, last }
    }
}

impl eframe::App for Demo {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        if !self.editor.is_recording() {
            if let Some(command) = triggered(ui.ctx(), &self.keymap, ACTIVE_SCOPE) {
                self.last = format!("Triggered {}", command.name);
            }
        }
        Panel::bottom("status").show(ui, |ui| {
            ui.label(&self.last);
        });
        CentralPanel::default().show(ui, |ui| {
            let response = self.editor.show(ui, &mut self.keymap);
            if response.changed {
                self.last = match std::fs::write(SAVE_FILE, self.keymap.to_json()) {
                    Ok(()) => format!("Saved {SAVE_FILE}"),
                    Err(e) => format!("Could not save {SAVE_FILE}: {e}"),
                };
            }
            if response.layout_changed {
                if let Err(e) = std::fs::write(LAYOUT_FILE, self.editor.keyboard_layout().as_str()) {
                    self.last = format!("Could not save {LAYOUT_FILE}: {e}");
                }
            }
        });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1100.0, 700.0]),
        ..Default::default()
    };
    let title = format!("Bindery {}", release_version());
    eframe::run_native(&title, options, Box::new(|_cc| Ok(Box::new(Demo::new()))))
}

fn release_version() -> String {
    let year: u32 = env!("CARGO_PKG_VERSION_MAJOR").parse().expect("numeric Cargo major");
    let month: u32 = env!("CARGO_PKG_VERSION_MINOR").parse().expect("numeric Cargo minor");
    format!("{year:02}{month:02}.{}", env!("CARGO_PKG_VERSION_PATCH"))
}
