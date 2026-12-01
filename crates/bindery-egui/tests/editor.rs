//! Drives the real `KeymapEditor` widget headlessly and checks the resulting `Keymap`.

mod common;

use common::{bindings, harness};
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};

#[test]
fn recording_a_key_adds_a_portable_binding() {
    let mut h = harness(common::small_keymap());
    h.get_by_label("Record shortcut for Open").click();
    h.run();
    assert!(h.state().editor.is_recording());

    h.key_press_modifiers(Modifiers::CTRL | Modifiers::SHIFT, Key::P);
    h.run();

    assert!(!h.state().editor.is_recording());
    assert!(h.state().changed);
    assert_eq!(bindings(&h.state().keymap, "file.open"), ["Mod+O", "Mod+Shift+P"]);
}

#[test]
fn recording_consumes_the_key_event() {
    let mut h = harness(common::small_keymap());
    h.get_by_label("Record shortcut for Open").click();
    h.run();
    h.key_press(Key::P);
    h.run();
    // Pressed keys were taken out of the input, so a host calling `triggered` afterwards sees nothing.
    assert!(!h.input().events.iter().any(|e| matches!(e, egui::Event::Key { key: Key::P, .. })));
}

#[test]
fn escape_cancels_recording() {
    let mut h = harness(common::small_keymap());
    h.get_by_label("Record shortcut for Open").click();
    h.run();
    assert!(h.state().editor.is_recording());

    h.key_press(Key::Escape);
    h.run();

    assert!(!h.state().editor.is_recording());
    assert!(!h.state().changed);
    assert!(!h.state().keymap.is_customized("file.open"));
    assert_eq!(bindings(&h.state().keymap, "file.open"), ["Mod+O"]);
}

#[test]
fn clash_prompt_replace_moves_the_key() {
    let mut h = harness(common::small_keymap());
    h.get_by_label("Record shortcut for Open").click();
    h.run();
    h.key_press_modifiers(Modifiers::CTRL, Key::F);
    h.run();

    // Nothing is applied until the user decides, and the prompt names the other command.
    assert_eq!(bindings(&h.state().keymap, "file.open"), ["Mod+O"]);
    assert_eq!(bindings(&h.state().keymap, "edit.find"), ["Mod+F"]);
    h.get_by_label_contains("is already used by Find");

    h.get_by_label("Replace").click();
    h.run();

    assert_eq!(bindings(&h.state().keymap, "file.open"), ["Mod+O", "Mod+F"]);
    assert!(bindings(&h.state().keymap, "edit.find").is_empty());
    assert!(h.query_by_label("Replace").is_none());
}

#[test]
fn clash_prompt_cancel_leaves_both_untouched() {
    let mut h = harness(common::small_keymap());
    h.get_by_label("Record shortcut for Open").click();
    h.run();
    h.key_press_modifiers(Modifiers::CTRL, Key::F);
    h.run();

    h.get_by_label("Cancel").click();
    h.run();

    assert_eq!(bindings(&h.state().keymap, "file.open"), ["Mod+O"]);
    assert_eq!(bindings(&h.state().keymap, "edit.find"), ["Mod+F"]);
    assert!(h.state().keymap.overrides().is_empty());
    assert!(!h.state().changed);
    assert!(h.query_by_label("Replace").is_none());
}

#[test]
fn clash_with_a_locked_command_cannot_be_replaced() {
    let mut h = harness(common::small_keymap());
    h.get_by_label("Record shortcut for Open").click();
    h.run();
    h.key_press_modifiers(Modifiers::CTRL, Key::Q);
    h.run();

    h.get_by_label_contains("A conflicting command is locked");
    assert!(h.query_by_label("Replace").is_none());
    h.get_by_label("Cancel").click();
    h.run();
    assert!(h.state().keymap.overrides().is_empty());
}

#[test]
fn remove_a_binding() {
    let mut h = harness(common::small_keymap());
    h.get_by_label("Remove Ctrl+S from Save").click();
    h.run();

    assert!(h.state().changed);
    assert!(bindings(&h.state().keymap, "file.save").is_empty());
    assert!(h.state().keymap.is_customized("file.save"));
}

#[test]
fn reset_one_command() {
    let mut keymap = common::small_keymap();
    keymap.set_str("file.save", &["Mod+Alt+S"]).unwrap();
    keymap.set_str("file.open", &[]).unwrap();
    let mut h = harness(keymap);

    h.get_by_label("Reset Save").click();
    h.run();

    assert_eq!(bindings(&h.state().keymap, "file.save"), ["Mod+S"]);
    assert!(!h.state().keymap.is_customized("file.save"));
    assert!(h.state().keymap.is_customized("file.open"));
    // Reset is only offered for customized commands.
    assert!(h.query_by_label("Reset Save").is_none());
    assert!(h.query_by_label("Reset Undo").is_none());
}

#[test]
fn reset_all() {
    let mut keymap = common::small_keymap();
    keymap.set_str("file.save", &["Mod+Alt+S"]).unwrap();
    keymap.set_str("edit.undo", &[]).unwrap();
    let mut h = harness(keymap);

    h.get_by_label("Reset all").click();
    h.run();

    assert_eq!(h.state().keymap.overrides().len(), 2);
    h.get_by_label("Cancel").click();
    h.run();
    assert_eq!(h.state().keymap.overrides().len(), 2);
    h.get_by_label("Reset all").click();
    h.run();
    h.get_by_label("Restore defaults").click();
    h.run();

    assert!(h.state().keymap.overrides().is_empty());
    assert_eq!(bindings(&h.state().keymap, "file.save"), ["Mod+S"]);
    assert_eq!(bindings(&h.state().keymap, "edit.undo"), ["Mod+Z"]);
}

#[test]
fn locked_command_cannot_be_edited() {
    let mut h = harness(common::small_keymap());
    h.get_by_label("Quit"); // listed
    assert!(h.query_by_label("Record shortcut for Quit").is_none());
    assert!(h.query_by_label("Remove Ctrl+Q from Quit").is_none());

    // Selecting it and clicking a key on the keyboard changes nothing either.
    h.get_by_label("Quit").click();
    h.run();
    h.get_by_label("Key J").click();
    h.run();

    assert!(!h.state().changed);
    assert_eq!(bindings(&h.state().keymap, "app.quit"), ["Mod+Q"]);
    assert!(h.state().keymap.overrides().is_empty());
}

#[test]
fn search_filters_rows() {
    let mut h = harness(common::small_keymap());
    h.get_by_role(egui::Role::TextInput).focus();
    h.run();
    h.get_by_role(egui::Role::TextInput).type_text("UNDO");
    h.run();

    h.get_by_label("Undo");
    assert!(h.query_by_label("Save").is_none());
    assert!(h.query_by_label("Open").is_none());
}

#[test]
fn search_matches_binding_labels_and_groups() {
    let mut h = harness(common::small_keymap());
    h.get_by_role(egui::Role::TextInput).focus();
    h.run();
    h.get_by_role(egui::Role::TextInput).type_text("ctrl+f");
    h.run();
    h.get_by_label("Find");
    assert!(h.query_by_label("Undo").is_none());
}

#[test]
fn click_to_assign_uses_the_toggled_modifier_layer() {
    let mut h = harness(common::small_keymap());
    h.get_by_label("Open").click();
    h.run();

    h.get_by_label("Toggle Ctrl").click();
    h.run();
    h.get_by_label("Toggle Shift").click();
    h.run();
    h.get_by_label("Key J").click();
    h.run();

    assert!(h.state().changed);
    assert_eq!(bindings(&h.state().keymap, "file.open"), ["Mod+O", "Mod+Shift+J"]);
}

#[test]
fn click_on_a_key_with_nothing_selected_filters_the_list() {
    let mut h = harness(common::small_keymap());
    h.get_by_label("Toggle Ctrl").click();
    h.run();
    h.get_by_label("Key S").click();
    h.run();

    assert_eq!(h.get_by_label("Key S").accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    assert_eq!(h.get_by_label("Key O").accesskit_node().toggled(), Some(egui::accesskit::Toggled::False));
    assert!(h.query_by_label_contains("Commands using").is_none());
    h.get_by_label("Save");
    assert!(h.query_by_label("Open").is_none());
    assert!(h.state().keymap.overrides().is_empty());

    h.get_by_label("Clear filter").click();
    h.run();
    h.get_by_label("Open");
    assert_eq!(h.get_by_label("Key S").accesskit_node().toggled(), Some(egui::accesskit::Toggled::False));
}

#[test]
fn clicking_the_highlighted_key_again_clears_the_filter() {
    let mut h = harness(common::small_keymap());
    h.get_by_label("Toggle Ctrl").click();
    h.run();
    h.get_by_label("Key S").click();
    h.run();
    assert_eq!(h.get_by_label("Key S").accesskit_node().toggled(), Some(egui::accesskit::Toggled::True));
    h.get_by_label("Key S").click();
    h.run();
    assert_eq!(h.get_by_label("Key S").accesskit_node().toggled(), Some(egui::accesskit::Toggled::False));
    h.get_by_label("Open");
}

#[test]
fn click_assign_on_a_clashing_key_asks_first() {
    let mut h = harness(common::small_keymap());
    h.get_by_label("Open").click();
    h.run();
    h.get_by_label("Toggle Ctrl").click();
    h.run();
    h.get_by_label("Key F").click();
    h.run();

    h.get_by_label_contains("is already used by Find");
    assert_eq!(bindings(&h.state().keymap, "file.open"), ["Mod+O"]);
}

#[test]
fn conflicts_are_counted() {
    let mut h = harness(common::demo_keymap());
    h.run();
    h.get_by_label("1 conflict");
}

#[test]
fn conflict_counter_filters_to_the_commands_involved() {
    let mut h = harness(common::demo_keymap());
    h.get_by_label("1 conflict").click();
    h.run();
    h.get_by_label("Duplicate Line");
    h.get_by_label("Duplicate");
    assert!(h.query_by_label("Save").is_none());
    h.get_by_label("1 conflict").click();
    h.run();
    h.get_by_label("Save");
}

#[test]
fn clearing_search_restores_the_list() {
    let mut h = harness(common::small_keymap());
    h.get_by_role(egui::Role::TextInput).focus();
    h.run();
    h.get_by_role(egui::Role::TextInput).type_text("not a command");
    h.run();
    h.get_by_label("No matching commands");
    h.get_by_label("Clear search").click();
    h.run();
    h.get_by_label("Save");
    h.get_by_label("Open");
}
