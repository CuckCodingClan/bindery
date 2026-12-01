//! Drawing the on-screen keyboard and reporting what the user clicked.

use crate::layout::{KeyboardLayout, WIDTH};
use bindery::{Chord, Key, Modifiers, Platform};
use egui::{vec2, FontId, Rect, Role, Sense, StrokeKind, TextStyle, WidgetInfo};
use std::collections::{HashMap, HashSet};

/// Extra vertical space between the function row and the rest, in key units.
const ROW_GAP: f32 = 0.4;

/// What the keyboard needs to know to colour its keys for the current layer.
/// All chords are concrete (`Mod` already resolved for the platform).
pub(crate) struct KeyboardView<'a> {
    pub platform: Platform,
    pub layout: KeyboardLayout,
    /// The modifier layer shown, as concrete modifiers.
    pub layer: Modifiers,
    /// First chord of every binding, with the names of the commands that use it.
    pub bound: &'a HashMap<Chord, Vec<String>>,
    /// First chords of the selected command.
    pub selected: &'a HashSet<Chord>,
    /// The clicked chord used to filter the command list.
    pub filter: Option<Chord>,
    /// First chords that are part of a conflict.
    pub conflicts: &'a HashSet<Chord>,
}

/// A click on the drawn keyboard.
pub(crate) enum KeyAction {
    /// A modifier key: flip it in the layer.
    Toggle(Modifiers),
    /// A normal key.
    Press(Key),
}

fn modifier_cell(name: &str, platform: Platform) -> (Modifiers, &'static str) {
    match name {
        "Shift" => (Modifiers::SHIFT, "Shift"),
        "Ctrl" => (Modifiers::CTRL, "Ctrl"),
        "Alt" => (Modifiers::ALT, "Alt"),
        _ => (Modifiers::META, if platform == Platform::Mac { "Cmd" } else { "Meta" }),
    }
}

/// Draws `text` centred in `rect`, shrinking it until it fits.
fn paint_label(painter: &egui::Painter, rect: Rect, text: &str, size: f32, color: egui::Color32) {
    let mut font = FontId::proportional(size);
    let mut galley = painter.layout_no_wrap(text.to_owned(), font.clone(), color);
    let max = rect.width() * 0.88;
    if galley.size().x > max {
        font.size *= max / galley.size().x;
        galley = painter.layout_no_wrap(text.to_owned(), font, color);
    }
    painter.galley(rect.center() - galley.size() / 2.0, galley, color);
}

/// Draws the keyboard scaled to the available width and returns the click, if any.
pub(crate) fn show(ui: &mut egui::Ui, view: &KeyboardView<'_>) -> Option<KeyAction> {
    let width = ui.available_width();
    let unit = (width / WIDTH).min(ui.text_style_height(&TextStyle::Body) * 2.8);
    let rows = view.layout.rows();
    let height = unit * (rows.len() as f32 + ROW_GAP);
    let (area, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let origin = area.min + vec2((width - unit * WIDTH) / 2.0, 0.0);

    let visuals = ui.visuals();
    let painter = ui.painter();
    let mut action = None;
    let mut seen_modifiers: Vec<Modifiers> = Vec::new();

    for (r, row) in rows.iter().enumerate() {
        let y = (r as f32 + if r > 0 { ROW_GAP } else { 0.0 }) * unit;
        let mut x = 0.0;
        for (c, &(name, cell_width)) in row.iter().enumerate() {
            let cell = Rect::from_min_size(origin + vec2(x * unit, y), vec2(cell_width * unit, unit));
            x += cell_width;
            if name.is_empty() {
                continue;
            }
            let rect = cell.shrink(unit * 0.04);
            let corner = unit * 0.1;
            let id = ui.scope_id().with(("bindery-key", r, c));

            if let Some(text) = name.strip_prefix('#') {
                painter.rect_filled(rect, corner, visuals.widgets.inactive.weak_bg_fill);
                painter.rect_stroke(rect, corner, visuals.widgets.noninteractive.bg_stroke, StrokeKind::Inside);
                paint_label(painter, rect, text, unit * 0.28, visuals.weak_text_color());
                continue;
            }

            let response = ui.interact(rect, id, Sense::click());
            let stroke = if response.hovered() { visuals.widgets.hovered.bg_stroke } else { visuals.widgets.noninteractive.bg_stroke };

            if let Some(modifier) = name.strip_prefix('@') {
                let (flag, text) = modifier_cell(modifier, view.platform);
                let right = seen_modifiers.contains(&flag);
                seen_modifiers.push(flag);
                let on = view.layer.contains(flag) || view.filter.is_some_and(|chord| chord.mods.contains(flag));
                let (fill, text_color) = if on {
                    (visuals.selection.bg_fill, visuals.selection.stroke.color)
                } else {
                    (visuals.widgets.inactive.weak_bg_fill, visuals.text_color())
                };
                painter.rect_filled(rect, corner, fill);
                painter.rect_stroke(rect, corner, stroke, StrokeKind::Inside);
                paint_label(painter, rect, text, unit * 0.3, text_color);
                let label = if right { format!("Toggle {text} (right)") } else { format!("Toggle {text}") };
                response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, label.clone()));
                if response.clicked() {
                    action = Some(KeyAction::Toggle(flag));
                }
                continue;
            }

            let Some(key) = Key::parse(name) else { continue };
            let chord = Chord::new(view.layer, key);
            let is_filtered = view.filter.is_some_and(|filter| filter.key == key);
            let active = view.selected.contains(&chord) || is_filtered;
            let stroke = if active { visuals.selection.stroke } else { stroke };
            let (fill, text_color) = if view.conflicts.contains(&chord) {
                (visuals.error_fg_color.gamma_multiply(0.55), visuals.text_color())
            } else if active {
                (visuals.selection.bg_fill, visuals.selection.stroke.color)
            } else if view.bound.contains_key(&chord) {
                (visuals.selection.bg_fill.gamma_multiply(0.45), visuals.text_color())
            } else {
                (visuals.widgets.inactive.weak_bg_fill, visuals.text_color())
            };
            let legend = view.layout.legend(key);
            if key.name() == "Enter" && view.layout != KeyboardLayout::UsAnsi {
                let top_left = egui::pos2(rect.left() - unit * 0.25, rect.top() - unit);
                let seam = cell.top();
                let top = Rect::from_min_max(top_left, egui::pos2(rect.right(), seam));
                let bottom = Rect::from_min_max(egui::pos2(rect.left(), seam), rect.max);
                let upper = ui.interact(top, id.with("top"), Sense::CLICK);
                upper.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Key Enter (upper)"));
                let stroke = if upper.hovered() && !active { visuals.widgets.hovered.bg_stroke } else { stroke };
                painter.rect_filled(top, 0.0, fill);
                painter.rect_filled(bottom, 0.0, fill);
                painter.add(egui::Shape::closed_line(vec![
                    top.min, egui::pos2(top.right(), top.top()), bottom.max,
                    egui::pos2(bottom.left(), bottom.bottom()), bottom.min,
                    egui::pos2(top.left(), seam),
                ], stroke));
                if upper.clicked() { action = Some(KeyAction::Press(key)); }
            } else {
                painter.rect_filled(rect, corner, fill);
                painter.rect_stroke(rect, corner, stroke, StrokeKind::Inside);
            }
            paint_label(painter, rect, legend, unit * 0.3, text_color);

            let response = response.on_hover_ui(|ui| {
                if is_filtered { ui.label("Filtering commands · click again to clear"); }
                if legend != key.name() { ui.label(format!("Physical key: {}", key.code())); }
                if let Some(names) = view.bound.get(&chord) { for name in names { ui.label(name); } }
            });
            response.widget_info(|| WidgetInfo::selected(Role::Button, true, active, format!("Key {legend}")));
            if response.clicked() {
                action = Some(KeyAction::Press(key));
            }
        }
    }
    action
}
