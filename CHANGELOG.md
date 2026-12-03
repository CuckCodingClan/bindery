# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Release versions use `YYMM.#`, with the counter starting at 1 each month. The API can change between releases; pin a Git tag to keep your dependency stable.

## [Unreleased]

## [2612.1]

### Added

- Pick a US ANSI QWERTY, German/Austrian ISO QWERTZ, or French ISO AZERTY keyboard in the editor without changing saved bindings.
- Filter the command list to conflicts, see the other commands involved, and clear the search in one click.

### Changed

- Resetting all shortcuts requires confirmation. Unbound commands are labeled explicitly.

## [0.1.0]

### Added

- `bindery` core crate with no GUI or windowing dependency.
- Command registry: `Command` with a stable string id, name, group, scope, default bindings and a `locked` flag.
- User overrides kept separate from defaults. An override replaces the defaults of one command. An empty override means unbound. Setting the defaults again removes the override.
- Conflict detection: `Keymap::conflicts()` for the whole keymap and `Keymap::clashes()` for a key being recorded. `Keymap::unbind_clashes()` takes a key away from the commands that hold it.
- JSON persistence behind the `json` feature (`to_json`, `load_json`). Only overrides are stored. The file has a version number. Ids that are no longer registered are skipped and returned.
- Scopes: two commands conflict only if their scopes can be active together. `global` overlaps every scope. `Keymap::lookup` prefers the active scope over `global`.
- Key sequences as data (`Mod+K, Mod+C`): they are parsed, stored, saved and conflict-checked. A sequence that starts with another binding is reported as a conflict. Runtime dispatch of multi-chord sequences is not implemented yet.
- Key labels for display (`Ctrl+Shift+S`, or `⇧⌘S` on macOS) and W3C `KeyboardEvent.code` names for keys.
- Portable chords: `Mod` stands for Cmd on macOS and Ctrl elsewhere. `Chord::resolve` and `Chord::portable` convert in both directions.

- `bindery-egui`: an embeddable egui 0.37 shortcut editor with a visual keyboard, modifier layers, search, key recording, conflict resolution, and a runnable demo.

### Not covered yet

- Numpad and media keys, mouse bindings, modifier-only bindings, tap/hold behaviour.
