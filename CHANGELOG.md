# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).
Bindery has not had a release yet. Until 1.0, minor versions may change the API.

## [Unreleased]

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

### In progress

- `bindery-egui`: an egui shortcut editor with an on-screen keyboard. Not released.

### Not covered yet

- Numpad and media keys, mouse bindings, modifier-only bindings, tap/hold behaviour.
