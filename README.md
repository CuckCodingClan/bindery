# Bindery

A toolkit-neutral building block for user-customizable keyboard shortcuts.

You register commands with default bindings. Bindery stores the user's overrides, finds conflicts and saves the result. It has no GUI or windowing dependency. Small adapter crates (planned) translate a toolkit's key events into Bindery's types, and editor widgets sit on top.

**Status:** early. The core crate works and is tested. Adapters and the editor UI are not written yet.

```rust
use bindery::{Binding, Command, Keymap, GLOBAL};

let mut keymap = Keymap::new();
keymap.register(Command::new("file.save", "Save", "File", &["Mod+S"]));
keymap.register(Command::new("view.fit", "Fit", "View", &["Mod+0", "F"]));
keymap.register(Command::new("graph.frame", "Frame all", "Graph", &["F"]).scope("graph"));

// The user rebinds a command.
keymap.set_str("file.save", &["Mod+Alt+S"]).unwrap();

// While recording a key, warn about clashes before accepting it.
let recorded = Binding::parse("F").unwrap();
let clashes = keymap.clashes(&recorded, "graph", Some("graph.frame"));
assert_eq!(clashes[0].id, "view.fit");

// At runtime, ask what a pressed key means in the current scope.
let pressed = Binding::parse("F").unwrap();
assert_eq!(keymap.lookup(&pressed, "graph").unwrap().id, "graph.frame");
```

## Model

- **Keys are physical positions** (W3C `KeyboardEvent.code` names), so bindings keep working on AZERTY, Dvorak and other layouts.
- **`Mod`** means Cmd on macOS and Ctrl elsewhere. Conflicts are checked after resolving it.
- **Bindings** are one chord (`Mod+S`) or a sequence (`Mod+K, Mod+C`). A sequence whose start equals another binding is reported as a conflict, because the longer one could never fire.
- **Scopes** (`global`, `graph`, ...): two commands conflict only if their scopes can be active together. `global` overlaps everything. A more specific scope wins over `global` on lookup.
- **Overrides replace defaults.** Setting a command back to its defaults removes the override. An empty list means "unbound".
- **Locked commands** are listed but cannot be rebound.
- **Command ids are stable strings** (`"file.save"`). Your program keeps its own enum and maps it to ids.

## Saving

Enable the `json` feature to save and load overrides. Only the user's changes are stored, so new defaults in a later version of your program still take effect. Ids that no longer exist are skipped and returned, so an old or newer file still loads.

```toml
bindery = { version = "0.1", features = ["json"] }
```

## Not covered yet

Numpad and media keys, mouse bindings, modifier-only bindings, held-key (tap/hold) behaviour, and the egui adapter and editor UI.

## Related crates

[`kbd`](https://crates.io/crates/kbd) is a hotkey engine with layers and sequences, and has a `kbd-egui` bridge. Bindery is aimed at the part around it: a user-editable command registry with conflict detection and persistence.

## Licence

MIT. See [LICENSE](LICENSE).
