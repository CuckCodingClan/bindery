//! The shortcut editor widget: search, command list, keyboard and conflict prompt.

use crate::convert::{chord_from_egui, modifiers_from_egui};
use crate::keyboard::{self, KeyAction, KeyboardView};
use crate::layout::KeyboardLayout;
use bindery::{Binding, Chord, Keymap, Modifiers, Platform};
use egui::{Align, Button, Frame, Label, Layout, Margin, RichText, Role, TextEdit, WidgetInfo};
use std::collections::{HashMap, HashSet};

/// What happened in one frame of [`KeymapEditor::show`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditorResponse {
    /// True in a frame where the editor modified the keymap. Save the
    /// overrides (for example with `Keymap::to_json`) when you see it.
    pub changed: bool,
    /// True when the user selected a different keyboard layout.
    pub layout_changed: bool,
}


/// A binding waiting for the user to choose between replacing and cancelling.
struct Pending {
    command: String,
    binding: Binding,
}

/// Something the user did in the command list, applied after the list is drawn.
enum ListAction {
    Select(String),
    Record(String),
    Remove(String, usize),
    Reset(String),
}

/// A keyboard shortcut editor with a visual keyboard and a searchable command list.
///
/// Keep one value across frames and call [`show`](KeymapEditor::show) every frame.
/// The editor keeps its own state (search text, selection, recording); the
/// bindings themselves live in the [`Keymap`] you pass in.
#[derive(Default)]
pub struct KeymapEditor {
    layout: KeyboardLayout,
    search: String,
    conflicts_only: bool,
    confirm_reset: bool,
    selected: Option<String>,
    recording: Option<String>,
    /// Modifiers toggled on the drawn keyboard, always concrete (never `Mod`).
    layer: Modifiers,
    /// Show only commands bound to this chord (resolved for the platform).
    key_filter: Option<Chord>,
    pending: Option<Pending>,
}

impl KeymapEditor {
    /// Currently displayed physical layout.
    pub fn keyboard_layout(&self) -> KeyboardLayout { self.layout }

    /// Sets the display layout without changing any bindings.
    pub fn set_keyboard_layout(&mut self, layout: KeyboardLayout) { self.layout = layout; }

    /// True while the editor waits for the user to press a shortcut. Do not call
    /// [`triggered`](crate::triggered) in that time, or the key will run a command.
    pub fn is_recording(&self) -> bool {
        self.recording.is_some()
    }

    /// Draws the editor into `ui`, using all the width and height available,
    /// and applies the user's edits to `keymap`.
    pub fn show(&mut self, ui: &mut egui::Ui, keymap: &mut Keymap) -> EditorResponse {
        let platform = keymap.platform();
        let mut changed = false;
        self.forget_removed_commands(keymap);

        match self.poll_recording(ui.ctx()) {
            Some(Recorded::Cancel) => self.recording = None,
            Some(Recorded::Chord(chord)) => {
                if let Some(id) = self.recording.take() {
                    changed |= self.assign(keymap, &id, chord.portable(platform));
                }
            }
            None => {}
        }

        let conflicts = keymap.conflicts();
        let conflict_chords: HashSet<Chord> = conflicts.iter().map(|c| c.binding.chords()[0]).collect();
        let conflict_ids: HashSet<&str> = conflicts.iter().flat_map(|c| c.commands.iter().map(String::as_str)).collect();

        changed |= self.toolbar(ui, keymap, conflicts.len());
        ui.add_space(ui.spacing().item_spacing.y);
        let layout_changed = self.layout_controls(ui);
        self.keyboard(ui, keymap, &conflict_chords, &mut changed);
        let hint = match self.selected.as_deref().and_then(|id| keymap.command(id)) {
            Some(c) if c.locked => format!("{} is locked", c.name),
            Some(c) => format!("Click a key to add it to {}, or use + to record it", c.name),
            None => "Select a command to assign keys, or click a key to list its commands".to_owned(),
        };
        ui.weak(hint);
        changed |= self.prompt(ui, keymap);
        ui.separator();
        changed |= self.command_list(ui, keymap, &conflict_ids);

        EditorResponse { changed, layout_changed }
    }

    fn forget_removed_commands(&mut self, keymap: &Keymap) {
        for slot in [&mut self.selected, &mut self.recording] {
            if slot.as_deref().is_some_and(|id| keymap.command(id).is_none()) {
                *slot = None;
            }
        }
        if self.pending.as_ref().is_some_and(|p| keymap.command(&p.command).is_none()) {
            self.pending = None;
        }
    }

    /// Takes the pending key press out of the input while recording, so it
    /// reaches neither the host app nor a text field.
    fn poll_recording(&self, ctx: &egui::Context) -> Option<Recorded> {
        self.recording.as_ref()?;
        ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
        ctx.input_mut(|input| {
            let mut found = None;
            input.events.retain(|event| match event {
                egui::Event::Key { key, physical_key, pressed, repeat, modifiers } => {
                    let Some(chord) = chord_from_egui(*key, *physical_key, *modifiers) else {
                        return true;
                    };
                    if *pressed && !*repeat && found.is_none() {
                        found = Some(if chord.key.name() == "Escape" { Recorded::Cancel } else { Recorded::Chord(chord) });
                    }
                    false
                }
                egui::Event::Text(_) | egui::Event::Copy | egui::Event::Cut | egui::Event::Paste(_) => false,
                _ => true,
            });
            found
        })
    }

    fn toolbar(&mut self, ui: &mut egui::Ui, keymap: &mut Keymap, conflict_count: usize) -> bool {
        let mut changed = false;
        let width = (ui.available_width() * 0.48).min(360.0);
        let customized = keymap.overrides().len();
        self.confirm_reset &= customized > 0;
        ui.horizontal_wrapped(|ui| {
            if ui.add(TextEdit::singleline(&mut self.search).hint_text("Search commands").desired_width(width)).changed() {
                self.selected = None;
                self.pending = None;
            }
            if !self.search.is_empty() {
                let clear = ui.small_button("×").on_hover_text("Clear search");
                clear.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Clear search"));
                if clear.clicked() {
                    self.search.clear();
                }
            }
            if conflict_count > 0 || self.conflicts_only {
                let text = if conflict_count == 1 { "1 conflict".to_owned() } else { format!("{conflict_count} conflicts") };
                let text = RichText::new(text).color(if conflict_count > 0 { ui.visuals().error_fg_color } else { ui.visuals().text_color() });
                if ui.add(Button::selectable(self.conflicts_only, text)).on_hover_text("Show only commands with conflicting shortcuts").clicked() {
                    self.conflicts_only = !self.conflicts_only;
                    if self.conflicts_only {
                        self.key_filter = None;
                        self.search.clear();
                        self.selected = None;
                    }
                }
            }
            if ui.add_enabled(customized > 0, Button::new("Reset all")).clicked() {
                self.confirm_reset = !self.confirm_reset;
                self.pending = None;
                self.recording = None;
            }
        });
        if self.confirm_reset {
            ui.horizontal_wrapped(|ui| {
                let noun = if customized == 1 { "command" } else { "commands" };
                ui.label(format!("Restore default shortcuts for {customized} customized {noun}?"));
                if ui.button("Restore defaults").clicked() {
                    keymap.reset_all();
                    self.confirm_reset = false;
                    changed = true;
                } else if ui.button("Cancel").clicked() {
                    self.confirm_reset = false;
                }
            });
        }
        changed
    }

    fn layout_controls(&mut self, ui: &mut egui::Ui) -> bool {
        let before = self.layout;
        ui.horizontal_wrapped(|ui| {
            ui.label("Keyboard layout:");
            ui.selectable_value(&mut self.layout, KeyboardLayout::UsAnsi, "US ANSI");
            ui.selectable_value(&mut self.layout, KeyboardLayout::GermanIso, "German ISO");
            ui.selectable_value(&mut self.layout, KeyboardLayout::FrenchIso, "French ISO");
        });
        before != self.layout
    }

    fn keyboard(&mut self, ui: &mut egui::Ui, keymap: &mut Keymap, conflict_chords: &HashSet<Chord>, changed: &mut bool) {
        let platform = keymap.platform();
        let held = modifiers_from_egui(ui.input(|i| i.modifiers));
        let layer = self.layer | held;

        let mut bound: HashMap<Chord, Vec<String>> = HashMap::new();
        for command in keymap.commands() {
            for binding in keymap.bindings(&command.id) {
                let names = bound.entry(binding.resolve(platform).chords()[0]).or_default();
                if !names.contains(&command.name) {
                    names.push(command.name.clone());
                }
            }
        }
        let selected: HashSet<Chord> = self
            .selected
            .as_deref()
            .map(|id| keymap.bindings(id).iter().map(|b| b.resolve(platform).chords()[0]).collect())
            .unwrap_or_default();

        let view = KeyboardView { platform, layout: self.layout, layer, bound: &bound, selected: &selected, conflicts: conflict_chords };
        match keyboard::show(ui, &view) {
            Some(KeyAction::Toggle(flag)) => self.toggle_layer(flag),
            Some(KeyAction::Press(key)) => *changed |= self.press_key(keymap, Chord::new(layer, key), platform),
            None => {}
        }
    }

    fn toggle_layer(&mut self, flag: Modifiers) {
        self.layer = if self.layer.contains(flag) { self.layer.without(flag) } else { self.layer | flag };
    }

    /// A click on a key of the drawn keyboard, with the layer's modifiers.
    fn press_key(&mut self, keymap: &mut Keymap, chord: Chord, platform: Platform) -> bool {
        match self.selected.clone() {
            Some(id) => self.assign(keymap, &id, chord.portable(platform)),
            None => {
                let chord = chord.resolve(platform);
                self.key_filter = if self.key_filter == Some(chord) { None } else { Some(chord) };
                false
            }
        }
    }

    /// Adds `chord` to a command, or asks what to do if another command uses it.
    /// Returns true if the keymap changed.
    fn assign(&mut self, keymap: &mut Keymap, id: &str, chord: Chord) -> bool {
        self.confirm_reset = false;
        let platform = keymap.platform();
        let Some(command) = keymap.command(id) else { return false };
        if command.locked {
            return false;
        }
        let binding = Binding::single(chord);
        let wanted = binding.resolve(platform);
        if keymap.bindings(id).iter().any(|b| b.resolve(platform) == wanted) {
            return false;
        }
        if keymap.clashes(&binding, &command.scope, Some(id)).is_empty() {
            self.pending = None;
            return add_binding(keymap, id, binding);
        }
        self.pending = Some(Pending { command: id.to_owned(), binding });
        false
    }

    /// The inline question shown when a new binding clashes with another command.
    fn prompt(&mut self, ui: &mut egui::Ui, keymap: &mut Keymap) -> bool {
        let Some(pending) = &self.pending else { return false };
        let Some(command) = keymap.command(&pending.command).filter(|c| !c.locked) else {
            self.pending = None;
            return false;
        };
        let scope = command.scope.clone();
        let clashes: Vec<_> = keymap.clashes(&pending.binding, &scope, Some(&pending.command));
        let platform = keymap.platform();
        let label = self.layout.binding_label(&pending.binding, platform);
        let names = clashes.iter().map(|c| c.name.as_str()).collect::<Vec<_>>().join(", ");
        let locked = clashes.iter().any(|c| c.locked);
        let message = if locked {
            format!("{label} is used by {names}. A conflicting command is locked.")
        } else if clashes.is_empty() {
            format!("{label} is available for {}.", command.name)
        } else {
            format!("{label} is already used by {names}. Move it to {}?", command.name)
        };

        let (mut replace, mut cancel) = (false, false);
        let visuals = ui.visuals();
        Frame::new()
            .fill(visuals.faint_bg_color)
            .stroke(egui::Stroke::new(1.0, visuals.warn_fg_color))
            .corner_radius(4.0)
            .inner_margin(Margin::symmetric(8, 4))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(message);
                    if !locked {
                        replace = ui.button(if clashes.is_empty() { "Assign" } else { "Replace" }).clicked();
                    }
                    cancel = ui.button("Cancel").clicked();
                });
            });

        if cancel {
            self.pending = None;
        } else if replace {
            if let Some(p) = self.pending.take() {
                if keymap.unbind_clashes(&p.binding, &scope, Some(&p.command)).is_ok() {
                    return add_binding(keymap, &p.command, p.binding);
                }
            }
        }
        false
    }

    fn command_list(&mut self, ui: &mut egui::Ui, keymap: &mut Keymap, conflict_ids: &HashSet<&str>) -> bool {
        let platform = keymap.platform();
        let mut actions = Vec::new();

        if let Some(chord) = self.key_filter {
            ui.horizontal(|ui| {
                ui.label(format!("Commands using {}", self.layout.chord_label(&chord, platform)));
                if ui.small_button("Clear filter").clicked() {
                    self.key_filter = None;
                }
            });
        }

        let needle = self.search.trim().to_lowercase();
        ui.scope(|ui| {
            // A solid bar takes its own space and stays visible, so it is clear the list scrolls.
            ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
        egui::ScrollArea::vertical()
            .id_salt("bindery-commands")
            .auto_shrink(false)
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .show(ui, |ui| {
            let mut groups: Vec<&str> = Vec::new();
            for command in keymap.commands() {
                if !groups.contains(&command.group.as_str()) {
                    groups.push(&command.group);
                }
            }
            let mut any = false;
            for group in groups {
                let visible: Vec<_> = keymap
                    .commands()
                    .iter()
                    .filter(|c| c.group == group
                        && (!self.conflicts_only || conflict_ids.contains(c.id.as_str()))
                        && self.matches(keymap, c, &needle))
                    .collect();
                if visible.is_empty() {
                    continue;
                }
                any = true;
                ui.add_space(ui.spacing().item_spacing.y);
                ui.label(RichText::new(group).strong());
                for command in visible {
                    self.row(ui, keymap, command, conflict_ids.contains(command.id.as_str()), &mut actions);
                }
            }
            if !any {
                ui.weak(if self.conflicts_only && conflict_ids.is_empty() { "No shortcut conflicts" } else { "No matching commands" });
            }
        });
        });

        self.apply(keymap, actions)
    }

    fn matches(&self, keymap: &Keymap, command: &bindery::Command, needle: &str) -> bool {
        let platform = keymap.platform();
        let bindings = keymap.bindings(&command.id);
        if let Some(chord) = self.key_filter {
            if !bindings.iter().any(|b| b.resolve(platform).chords()[0] == chord) {
                return false;
            }
        }
        needle.is_empty()
            || [&command.name, &command.group, &command.id]
                .iter()
                .any(|text| text.to_lowercase().contains(needle))
            || bindings.iter().any(|b| self.layout.binding_label(b, platform).to_lowercase().contains(needle) || b.label(platform).to_lowercase().contains(needle) || b.to_string().to_lowercase().contains(needle))
    }

    fn row(&self, ui: &mut egui::Ui, keymap: &Keymap, command: &bindery::Command, in_conflict: bool, actions: &mut Vec<ListAction>) {
        let platform = keymap.platform();
        let id = &command.id;
        ui.horizontal_top(|ui| {
            let name_width = ui.available_width() * 0.3;
            ui.allocate_ui_with_layout(egui::vec2(name_width, 0.0), Layout::left_to_right(Align::Center), |ui| {
                ui.set_width(name_width);
                if in_conflict {
                    ui.label(RichText::new("!").strong().color(ui.visuals().error_fg_color)).on_hover_ui(|ui| {
                        for binding in keymap.bindings(id) {
                            let names: Vec<_> = keymap.clashes(binding, &command.scope, Some(id)).iter()
                                .map(|other| other.name.as_str()).collect();
                            if !names.is_empty() {
                                ui.label(format!("{} also used by {}", self.layout.binding_label(binding, platform), names.join(", ")));
                            }
                        }
                    });
                }
                let selected = self.selected.as_deref() == Some(id.as_str());
                if ui.add(Button::selectable(selected, &command.name).truncate())
                    .on_hover_text(format!("{} · {}", command.name, command.scope)).clicked() {
                    actions.push(ListAction::Select(id.clone()));
                }
            });
            ui.horizontal_wrapped(|ui| {
                if keymap.bindings(id).is_empty() {
                    ui.weak("Unbound");
                }
                for (index, binding) in keymap.bindings(id).iter().enumerate() {
                    let label = self.layout.binding_label(binding, platform);
                    Frame::new()
                        .fill(ui.visuals().widgets.inactive.weak_bg_fill)
                        .corner_radius(4.0)
                        .inner_margin(Margin::symmetric(5, 1))
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = 3.0;
                            ui.add(Label::new(&label).selectable(false));
                            if !command.locked {
                                let remove = ui.add(Button::new("\u{d7}").small().frame(false));
                                let info = format!("Remove {label} from {}", command.name);
                                remove.widget_info(|| WidgetInfo::labeled(Role::Button, true, info.clone()));
                                if remove.clicked() {
                                    actions.push(ListAction::Remove(id.clone(), index));
                                }
                            }
                        });
                }
                if command.locked {
                    ui.weak("locked");
                    return;
                }
                let recording = self.recording.as_deref() == Some(id.as_str());
                let add = ui.add(Button::selectable(recording, "+").small()).on_hover_text("Record shortcut");
                let info = format!("Record shortcut for {}", command.name);
                add.widget_info(|| WidgetInfo::selected(Role::Button, true, recording, info.clone()));
                if add.clicked() {
                    actions.push(ListAction::Record(id.clone()));
                }
                if recording {
                    ui.weak("Press a shortcut, Esc cancels");
                }
                if keymap.is_customized(id) {
                    let reset = ui.add(Button::new("Reset").small());
                    let info = format!("Reset {}", command.name);
                    reset.widget_info(|| WidgetInfo::labeled(Role::Button, true, info.clone()));
                    if reset.clicked() {
                        actions.push(ListAction::Reset(id.clone()));
                    }
                }
            });
        });
    }

    fn apply(&mut self, keymap: &mut Keymap, actions: Vec<ListAction>) -> bool {
        let mut changed = false;
        for action in actions {
            match action {
                ListAction::Select(id) => {
                    self.selected = if self.selected.as_deref() == Some(id.as_str()) { None } else { Some(id) };
                    self.pending = None;
                }
                ListAction::Record(id) => {
                    self.confirm_reset = false;
                    self.pending = None;
                    if self.recording.as_deref() == Some(id.as_str()) {
                        self.recording = None;
                    } else {
                        self.selected = Some(id.clone());
                        self.recording = Some(id);
                    }
                }
                ListAction::Remove(id, index) => {
                    let mut bindings = keymap.bindings(&id).to_vec();
                    if index < bindings.len() {
                        bindings.remove(index);
                        changed |= keymap.set(&id, bindings).is_ok();
                    }
                }
                ListAction::Reset(id) => {
                    keymap.reset(&id);
                    changed = true;
                }
            }
        }
        changed
    }
}

enum Recorded {
    Cancel,
    Chord(Chord),
}

/// Appends `binding` to a command's bindings.
fn add_binding(keymap: &mut Keymap, id: &str, binding: Binding) -> bool {
    let mut bindings = keymap.bindings(id).to_vec();
    bindings.push(binding);
    keymap.set(id, bindings).is_ok()
}
