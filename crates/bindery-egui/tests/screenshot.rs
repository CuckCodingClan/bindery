//! Renders the editor to PNG files for documentation.
//!
//! Ignored by default because it needs a GPU (or a software Vulkan driver):
//!
//! ```text
//! BINDERY_SHOT_DIR=/some/dir VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json \
//!     cargo test -p bindery-egui --all-features --test screenshot -- --ignored
//! ```

mod common;

use common::{builder, demo_keymap, State};
use egui::Theme;
use egui_kittest::kittest::Queryable;
use bindery_egui::{KeyboardLayout, KeymapEditor};

fn render(theme: Theme, layout: KeyboardLayout, name: &str) {
    let dir = std::env::var("BINDERY_SHOT_DIR").expect("set BINDERY_SHOT_DIR");
    let mut editor = KeymapEditor::default();
    editor.set_keyboard_layout(layout);
    let mut h = builder().wgpu().with_theme(theme).build_ui_state(
        |ui, state: &mut State| {
            egui::CentralPanel::default().show(ui, |ui| {
                state.editor.show(ui, &mut state.keymap);
            });
        },
        State { keymap: demo_keymap(), editor, changed: false },
    );
    h.get_by_label("Duplicate Line").click();
    h.run();
    h.get_by_label("Toggle Ctrl").click();
    h.run();
    h.get_by_label("Duplicate Line").click();
    h.run();
    h.get_by_label("Key D").click();
    h.run();
    h.get_by_label("Clear filter");
    let image = h.render().expect("render");
    image.save(format!("{dir}/{name}")).expect("save png");
}

#[test]
#[ignore = "needs a GPU or software Vulkan driver"]
fn editor_dark() {
    render(Theme::Dark, KeyboardLayout::GermanIso, "editor-dark.png");
}

#[test]
#[ignore = "needs a GPU or software Vulkan driver"]
fn editor_light() {
    render(Theme::Light, KeyboardLayout::FrenchIso, "editor-light.png");
}
