//! Layout selection and physical identity through the real editor widget.
mod common;

use bindery_egui::KeyboardLayout;
use common::{bindings, harness};
use egui_kittest::kittest::Queryable;

#[test]
fn layout_ids_roundtrip() {
    for layout in [KeyboardLayout::UsAnsi, KeyboardLayout::GermanIso, KeyboardLayout::FrenchIso] {
        assert_eq!(KeyboardLayout::from_id(layout.as_str()), Some(layout));
    }
    assert_eq!(KeyboardLayout::from_id("unknown"), None);
}

#[test]
fn layout_labels_and_canonical_search_both_work() {
    let mut map = common::small_keymap();
    map.set_str("file.open", &["Ctrl+Y"]).unwrap();
    let mut h = harness(map);
    h.get_by_label("German ISO").click();
    h.run();
    h.get_by_label("Remove Ctrl+Z from Open");
    h.get_by_role(egui::Role::TextInput).focus();
    h.run();
    h.get_by_role(egui::Role::TextInput).type_text("ctrl+y");
    h.run();
    h.get_by_label("Open");
    assert!(h.query_by_label("Save").is_none());
}

#[test]
fn switching_and_clicking_preserves_physical_bindings() {
    let mut h = harness(common::small_keymap());
    h.get_by_label("German ISO").click();
    h.run();
    assert_eq!(h.state().editor.keyboard_layout(), KeyboardLayout::GermanIso);
    assert!(!h.state().changed);
    h.get_by_label("Open").click();
    h.run();
    h.get_by_label("Key Z").click();
    h.run();
    assert_eq!(bindings(&h.state().keymap, "file.open"), ["Mod+O", "Y"]);
    h.get_by_label("Record shortcut for Open").click();
    h.run();
    h.event(egui::Event::Key { key: egui::Key::Z, physical_key: Some(egui::Key::Y), pressed: true, repeat: false, modifiers: egui::Modifiers::NONE });
    h.run();
    assert_eq!(bindings(&h.state().keymap, "file.open"), ["Mod+O", "Y"]);
    h.get_by_label("French ISO").click();
    h.run();
    h.get_by_label("Key A").click();
    h.run();
    assert_eq!(bindings(&h.state().keymap, "file.open"), ["Mod+O", "Y", "Q"]);
    h.get_by_label("Key <").click();
    h.run();
    assert_eq!(bindings(&h.state().keymap, "file.open"), ["Mod+O", "Y", "Q", "IntlBackslash"]);
    h.get_by_label("Key *").click();
    h.run();
    assert_eq!(bindings(&h.state().keymap, "file.open"), ["Mod+O", "Y", "Q", "IntlBackslash", "Backslash"]);
    h.get_by_label("US ANSI").click();
    h.run();
    assert_eq!(bindings(&h.state().keymap, "file.open"), ["Mod+O", "Y", "Q", "IntlBackslash", "Backslash"]);
}
