# Related crates

This page compares Bindery with other Rust crates and one Qt component that deal with keyboard shortcuts. It was written on 2026-11-29 from the source code and official docs of each project, not from crate listings. Where a point could not be confirmed, the cell says "not verified".

The projects solve different problems. Some match key events at runtime. Some give you one widget to record a single key. Bindery stores a user-editable keymap: commands, defaults, overrides, conflicts and saving. Several of them can be used together.

## Projects and versions

| Project | What it is | Licence | egui version | Latest release (crates.io) |
|---|---|---|---|---|
| [`kbd`](https://crates.io/crates/kbd) | Hotkey engine with no platform dependencies: key types, dispatcher, layers, sequences, tap-hold, introspection. [1][2] | MIT (`LICENSE` file) [3] | none | 0.2.1, 2026-09-20 [4] |
| [`kbd-egui`](https://crates.io/crates/kbd-egui) | Bridge that converts egui key events and modifiers into `kbd` types. Not a UI. [5] | MIT (workspace `LICENSE` file) [3] | `egui ^0.34` [6] | 0.2.1, 2026-09-20 [4] |
| [`egui-command`](https://crates.io/crates/egui-command) | Command model: ids, labels, enabled/disabled state, registry. No egui dependency. [7] | MIT OR Apache-2.0 [8] | none | 0.2.1, 2026-03-26 [9] |
| [`egui-command-binding`](https://crates.io/crates/egui-command-binding) | Matches egui key events against shortcut maps and returns triggered command ids. [10] | MIT OR Apache-2.0 [11] | `egui 0.34` [11] | 0.3.0, 2026-03-27 [9] |
| [`egui-keybind`](https://crates.io/crates/egui-keybind) | One egui widget that records a key (or mouse button) with modifiers. [12] | Unlicense OR MIT OR BSL-1.0 [13] | `egui 0.33` [13] | 0.8.0, 2025-11-06 [9] |
| [`egui-keybinds`](https://crates.io/crates/egui-keybinds) | One egui widget that records a key with modifiers. Reads key state with `device_query`. [14] | GPL-3.0 [15] | `egui 0.24.1` [15] | 3.3.8, 2023-03-18 [9] |
| [`egui-bind`](https://crates.io/crates/egui-bind) | Widget and popup to record a key or pointer button with modifiers. [16] | MIT [17] | `egui 0.36` [17] | 0.18.0, 2026-09-04 [9] |
| KDE `KShortcutsEditor` / `KShortcutsDialog` (KXmlGui) | Qt widget and dialog to edit the shortcuts of all actions in an application. [18][19] | LGPL-2.0-or-later (SPDX header of `kshortcutseditor.h`) [20] | not applicable (Qt widgets) | not verified |
| Bindery (`bindery`, this repository) | Toolkit-neutral keymap: command registry, overrides, conflicts, optional JSON. | MIT | none in the core crate. The editor in `bindery-egui` targets egui 0.37. | not published on crates.io (the crates.io API reports no crate `bindery`) |

## Capabilities

Numbers match the questions: (1) command registry with stable ids, (2) user overrides kept separate from defaults, (3) conflict detection, (4) persistence, (5) scopes or contexts, (6) key sequences, (7) ready-made rebinding UI, (8) visual on-screen keyboard.

| Project | (1) Registry, stable ids | (2) Overrides | (3) Conflicts | (4) Persistence | (5) Scopes | (6) Sequences | (7) Rebinding UI | (8) On-screen keyboard |
|---|---|---|---|---|---|---|---|---|
| `kbd` | No. `BindingId` is a number from a counter assigned at registration. [21] | Partial. Bindings carry a source (`Default`, `User`, `Custom`) that sets precedence. There is no stored override set. [22] | Yes. `Dispatcher::conflicts()` lists shadowed bindings, and `register` returns `AlreadyRegistered` for a duplicate in the same tier. [23][24] | Partial. Key and hotkey types derive serde behind the `serde` feature. No keymap file format found in the source. [25] | Yes, as layers (stackable, oneshot, swallow, timeout). [2] | Yes, with runtime matching (`Pending` / `Matched`). [2] | No | No |
| `kbd-egui` | Not applicable | Not applicable | Not applicable | Not applicable | Not applicable | Not applicable | No. Conversion functions only. [5] | No |
| `egui-command` | Yes, with a caveat. `CommandId` is a hash of an app value. Its docs say to be careful when persisting ids across binary upgrades. [26] | No (not found in source) | No (not found in source) | No (not found in source) | No | No | No | No |
| `egui-command-binding` | Uses `egui-command` ids. [10] | No. The app builds the shortcut maps. `register_global` inserts or replaces. [27] | No detection found in source. At dispatch, the shortcut with more modifiers wins. [28] | No (not found in source) | Yes. A stack of named scopes, optionally consuming. [28] | No (not found in source) | No | No |
| `egui-keybind` | No | Partial. The widget can show a reset button that restores a previous value. [29] | No (not found in source) | Optional serde on the bind value (`serde` feature). [13][30] | No | No | Yes, but for one binding at a time. [12] | No |
| `egui-keybinds` | No | No (not found in source) | No (not found in source) | The bind value has `serialize` / `deserialize` to a string. [31] | No | No | Yes, but for one binding at a time. [14] | No |
| `egui-bind` | No | No (not found in source) | No (not found in source) | Optional serde on the bind value (`serde` feature). [17][32] | No | No | Yes, but for one binding at a time. [16] | No |
| KDE `KShortcutsEditor` | Actions live in a `KActionCollection`. Whether ids are stable: not verified. [19] | Not verified | Yes. The docs say it handles key conflicts internally. [18] | Yes. `save()` exists, and the factory docs say changes are saved to the `*ui.rc` file by default. [18][33] | Yes. Widget, window, application and global action types. [18] | Not verified | Yes (Qt only) | Not mentioned in the class docs I read |
| Bindery | Yes. Commands have stable string ids. | Yes. Overrides are a separate map. Setting the defaults again removes the override. | Yes. `Keymap::conflicts()` and `Keymap::clashes()` resolve `Mod`, check scope overlap, and also catch a sequence that starts with another binding. | Yes, as JSON behind the `json` feature. Only overrides are stored. The file has a version. | Yes. Two commands conflict only if their scopes can be active together. | Stored, parsed and conflict-checked. Runtime dispatch of multi-chord sequences is not implemented. `Keymap::lookup` takes one complete binding. | In progress in `bindery-egui` | In progress in `bindery-egui` |

Rows for Bindery come from `crates/bindery/src/*.rs` at commit 18ca8d3 and the root `README.md`.

## When to use another crate instead

Use `kbd` if you need to react to key presses at runtime: multi-key sequences, layers or modes, tap-hold keys, device filtering, or system-wide hotkeys on Linux through `kbd-global`. Bindery does none of that yet, and its runtime lookup only answers "what does this complete binding mean in this scope". Use `egui-command` and `egui-command-binding` if you want a small egui-only setup where the app defines its shortcut maps in code and users do not edit them. Use `egui-keybind` or `egui-bind` if all you need is one "click and press a key" widget for a single setting, such as a push-to-talk key, and you do not need a command list, conflicts or a saved keymap. Use KDE's `KShortcutsEditor` if your program is built on Qt and KDE Frameworks; Bindery is not a Qt component. Choose Bindery when your program has many commands, the user should be able to change any of them, and you need conflict warnings and a saved keymap that survives upgrades of your program. Bindery's editor UI is not finished, so today that choice means using the core crate and writing your own UI.

## Could Bindery build on `kbd`?

Not now. It is possible later for the runtime part. This is a judgement from reading both sources; I did not write or compile any adapter.

Reasons against replacing Bindery's key types with `kbd`'s:

- **egui version.** `kbd-egui` 0.2.1 depends on `egui ^0.34` [6]. `bindery-egui` uses egui 0.37. Two egui versions in one build do not share types, so `kbd-egui` cannot convert 0.37 events. The conversion itself is small, but Bindery would have to write it against `kbd` types, and it would not use `kbd-egui`.
- **Ids.** Bindery needs string ids that are written to user files and never change. `kbd` identifies a binding by a number handed out at registration [21], which differs between runs and cannot be saved.
- **Registry shape.** `kbd` maps hotkeys to actions and callbacks. Bindery maps command ids to lists of bindings, with defaults, overrides and scope overlap. The editor needs the second shape. Using `kbd` would mean keeping Bindery's registry and converting into a `Dispatcher` anyway.
- **`Mod`.** Bindery treats `Mod` (Cmd on macOS, Ctrl elsewhere) as part of a chord, in the JSON file and in conflict checks. `kbd` has a similar `Primary` alias, but only in a separate configuration type that must be resolved explicitly before registering [34]. This is workable, but it is a different API.
- **Weight and stability.** `kbd` depends on `keyboard-types`, `serde_json` (not optional in its manifest) and `thiserror` [35]. Bindery's core has no dependencies without the `json` feature. `kbd` is pre-1.0 and its 0.2.0 release listed several breaking changes [36].

Reasons for:

- `kbd` covers the full W3C key set, including numpad, media keys and F1 to F35 [37]. Bindery's `Key` does not cover numpad or media keys.
- `kbd` already has tested runtime sequence matching, layers and tap-hold [2]. Bindery has none of this.
- Both use W3C physical key positions and the same comma syntax for sequences (`Ctrl+K, Ctrl+C`) [2], so an adapter between `Chord` and `kbd::Hotkey` looks feasible. This is an inference, not tested.

Suggested direction: keep Bindery's own key types and registry. If runtime sequence dispatch is wanted, consider an optional adapter crate that feeds Bindery's resolved bindings into a `kbd` `Dispatcher`, rather than rewriting the core on top of `kbd`.

## Sources

Repositories were cloned and read at these commits: `kbd` dd62f61, `egui-command-binding` 7b5525d, `egui-command` afa42a2, `egui-keybind` 16376b3, `egui-keybinds` 420b8cb, `egui-bind` 93d4864. Version, licence and release dates come from the crates.io API (`https://crates.io/api/v1/crates/<name>`).

1. kbd crate docs: <https://docs.rs/kbd/0.2.1/kbd/>
2. kbd README: <https://github.com/joshuadavidthomas/kbd/blob/dd62f61/README.md>
3. kbd licence file: <https://github.com/joshuadavidthomas/kbd/blob/dd62f61/LICENSE>
4. kbd and kbd-egui on crates.io: <https://crates.io/api/v1/crates/kbd>, <https://crates.io/api/v1/crates/kbd-egui>
5. kbd-egui crate docs: <https://docs.rs/kbd-egui/0.2.1/kbd_egui/>
6. kbd-egui 0.2.1 dependencies (`egui ^0.34`, `kbd ^0.2.1`): <https://crates.io/api/v1/crates/kbd-egui/0.2.1/dependencies>
7. egui-command README and manifest: <https://github.com/Keivry/egui-command/blob/afa42a2/README.md>
8. egui-command manifest: <https://github.com/Keivry/egui-command/blob/afa42a2/Cargo.toml>
9. crates.io API: <https://crates.io/api/v1/crates/egui-command>, <https://crates.io/api/v1/crates/egui-command-binding>, <https://crates.io/api/v1/crates/egui-keybind>, <https://crates.io/api/v1/crates/egui-keybinds>, <https://crates.io/api/v1/crates/egui-bind>
10. egui-command-binding README: <https://github.com/Keivry/egui-command-binding/blob/7b5525d/README.md>
11. egui-command-binding manifest: <https://github.com/Keivry/egui-command-binding/blob/7b5525d/Cargo.toml>
12. egui-keybind README: <https://github.com/zeozeozeo/egui-keybind/blob/16376b3/README.md>
13. egui-keybind manifest: <https://github.com/zeozeozeo/egui-keybind/blob/16376b3/Cargo.toml>
14. egui-keybinds README: <https://github.com/TheRacc2/egui-keybinds/blob/420b8cb/README.md>
15. egui-keybinds manifest: <https://github.com/TheRacc2/egui-keybinds/blob/420b8cb/Cargo.toml>
16. egui-bind README: <https://github.com/ItsEthra/egui-bind/blob/93d4864/README.md>
17. egui-bind manifest: <https://github.com/ItsEthra/egui-bind/blob/93d4864/Cargo.toml>
18. KShortcutsEditor class docs: <https://api.kde.org/kshortcutseditor.html>
19. KXmlGui class list: <https://api.kde.org/kxmlgui-module.html>
20. KShortcutsEditor header (SPDX line): <https://invent.kde.org/frameworks/kxmlgui/-/raw/master/src/kshortcutseditor.h>
21. kbd `BindingId`: <https://github.com/joshuadavidthomas/kbd/blob/dd62f61/crates/kbd/src/binding.rs>
22. kbd `BindingSource`: same file as 21.
23. kbd `Dispatcher::conflicts`: <https://github.com/joshuadavidthomas/kbd/blob/dd62f61/crates/kbd/src/dispatcher/query.rs>
24. kbd `register` and `AlreadyRegistered`: <https://github.com/joshuadavidthomas/kbd/blob/dd62f61/crates/kbd/src/dispatcher/registry.rs>, <https://github.com/joshuadavidthomas/kbd/blob/dd62f61/crates/kbd/src/error.rs>
25. kbd serde feature: <https://github.com/joshuadavidthomas/kbd/blob/dd62f61/crates/kbd/Cargo.toml>
26. egui-command `CommandId`: <https://github.com/Keivry/egui-command/blob/afa42a2/src/lib.rs>
27. egui-command-binding `register_global`: <https://github.com/Keivry/egui-command-binding/blob/7b5525d/src/lib.rs>
28. egui-command-binding dispatch order and scopes: README (10) and the source (27).
29. egui-keybind `with_reset`: <https://github.com/zeozeozeo/egui-keybind/blob/16376b3/src/keybind.rs>
30. egui-keybind serde on `Shortcut`: <https://github.com/zeozeozeo/egui-keybind/blob/16376b3/src/bind.rs>
31. egui-keybinds `serialize` / `deserialize`: <https://github.com/TheRacc2/egui-keybinds/blob/420b8cb/src/lib.rs>
32. egui-bind serde on `KeyOrPointer`: <https://github.com/ItsEthra/egui-bind/blob/93d4864/src/either.rs>
33. KXMLGUIFactory docs (`showConfigureShortcutsDialog`): <https://api.kde.org/kxmlguifactory.html>
34. kbd `PrimaryModifier` and `ConfiguredPattern`: <https://github.com/joshuadavidthomas/kbd/blob/dd62f61/crates/kbd/src/observation.rs>, <https://github.com/joshuadavidthomas/kbd/blob/dd62f61/crates/kbd/src/policy.rs>
35. kbd manifest: <https://github.com/joshuadavidthomas/kbd/blob/dd62f61/crates/kbd/Cargo.toml>
36. kbd changelog: <https://github.com/joshuadavidthomas/kbd/blob/dd62f61/CHANGELOG.md>
37. kbd key constants: <https://github.com/joshuadavidthomas/kbd/blob/dd62f61/crates/kbd/src/key.rs>
