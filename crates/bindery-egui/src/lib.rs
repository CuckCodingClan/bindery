//! egui front end for Bindery: a keyboard shortcut editor with a visual
//! keyboard, and the glue that turns key presses into commands.
//!
//! [`KeymapEditor`] shows every command of a [`bindery::Keymap`] next to a
//! drawn keyboard. Users pick a command and press a shortcut (or click a key),
//! and see conflicts before they apply them. All colours come from the
//! `egui::Visuals` of the `Ui` it is drawn in, so it follows your theme.
//!
//! ```no_run
//! use bindery::{Command, Keymap};
//! use bindery_egui::{triggered, KeymapEditor};
//!
//! struct App {
//!     keymap: Keymap,
//!     editor: KeymapEditor,
//! }
//!
//! impl App {
//!     fn new() -> App {
//!         let mut keymap = Keymap::new();
//!         keymap.register(Command::new("file.save", "Save", "File", &["Mod+S"]));
//!         App { keymap, editor: KeymapEditor::default() }
//!     }
//!
//!     /// Call once per frame with the `Ui` of your window or panel.
//!     fn ui(&mut self, ui: &mut egui::Ui) {
//!         // Run shortcuts, but not while the user is recording a new one.
//!         if !self.editor.is_recording() {
//!             if let Some(command) = triggered(ui.ctx(), &self.keymap, "global") {
//!                 println!("run {}", command.id);
//!             }
//!         }
//!         if self.editor.show(ui, &mut self.keymap).changed {
//!             // Save `self.keymap.overrides()` (or `to_json()` with bindery's `json` feature).
//!         }
//!     }
//! }
//! ```

mod convert;
mod editor;
mod keyboard;
mod layout;

pub use convert::{chord_from_egui, key_from_egui, modifiers_from_egui, triggered};
pub use editor::{EditorResponse, KeymapEditor};
pub use layout::KeyboardLayout;
