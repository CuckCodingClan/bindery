# Bindery

An embeddable keyboard-shortcut editor for egui apps, with a toolkit-neutral Rust core. Register your app’s commands and defaults; Bindery provides the visual keyboard, searchable command list, key recording, and conflict prompts. Your app still decides what each command does and where to save user preferences.

![Bindery showing the Ctrl layer and a shortcut conflict](docs/editor.png)

## Try the editor

**VS Code:** Open the repository folder and press **Ctrl+Shift+B** (**Cmd+Shift+B** on macOS) to build and launch the demo from your current checkout. Close the preview before rerunning the task. The first build downloads and compiles dependencies; subsequent builds reuse them. On Windows, install stable Rust with the MSVC toolchain and Visual Studio C++ Build Tools with the Windows SDK. The task keeps build output on your local drive at `%LOCALAPPDATA%\Bindery\target`, even if the checkout is on a network share.

If you open the shared Bindery checkout on the NAS, you are using that checkout directly and do not need to pull separately. A separate clone on your computer still needs a pull to pick up changes on GitHub.

With stable Rust 1.95 or newer and a desktop environment:

```sh
cargo run --locked -p bindery-egui --example demo
```

Select a command, then click a key on the visual keyboard, or use the row’s **+** button and press a shortcut. Toggle modifiers on the keyboard to inspect or assign a different layer. The demo displays the last command triggered and saves customizations to `bindery-demo-keymap.json` in the working directory.

Use the keyboard layout picker for **US QWERTY**, **German/Austrian QWERTZ**, or **French AZERTY**. This changes the editor's keycaps and shortcut labels, not your OS input layout or saved bindings. The demo remembers the display layout separately in `bindery-demo-layout.txt`. Click the conflict count to see the commands involved; **Reset all** asks before discarding your customizations.

## Embed it

- **`bindery`**: command registry, defaults, overrides, conflicts, and optional JSON persistence (`json` feature). No GUI dependencies.
- **`bindery-egui`**: the ready-to-use shortcut editor and input adapter for egui 0.37. See the [widget documentation](crates/bindery-egui/src/lib.rs) and [runnable demo](crates/bindery-egui/examples/demo.rs).

Neither crate is published on crates.io. Use a Git dependency pinned to a tag or revision, or a path dependency in a local checkout:

```toml
[dependencies]
bindery = { git = "https://github.com/CuckCodingClan/bindery", tag = "2612.1", features = ["json"] }
bindery-egui = { git = "https://github.com/CuckCodingClan/bindery", tag = "2612.1" }
egui = "0.37"
```

Register commands with stable IDs. Keep a `KeymapEditor` in your app state and call `editor.show(ui, &mut keymap)` where you want the editor. Save overrides when the response reports a change. The demo also shows how to intercept key events and dispatch commands without triggering them during recording.

The core is independently usable:

```rust
use bindery::{Binding, Command, Keymap};

let mut keymap = Keymap::new();
keymap.register(Command::new("file.save", "Save", "File", &["Mod+S"]));
keymap.set_str("file.save", &["Mod+Alt+S"]).unwrap();
let shortcut = Binding::parse("Mod+Alt+S").unwrap();
assert_eq!(keymap.lookup(&shortcut, "global").unwrap().id, "file.save");
```

## Keymap behavior

- **Scopes:** one application scope is active at a time alongside `global`. Its bindings take precedence over `global`.
- **Portability:** `Mod` means Cmd on macOS and Ctrl elsewhere. The egui adapter prefers physical key positions when available. Choose the matching display layout manually; Bindery does not detect it from your OS.
- **Overrides:** each override replaces one command’s defaults; an empty list means unbound. Versioned JSON saves only overrides. The host app supplies the storage location.
- **Limits:** the egui adapter records and dispatches single chords. The core can represent, store and check multi-chord sequences, but the adapter does not dispatch them. There are no system-wide shortcuts, mouse bindings, modifier-only bindings, or numpad support in this preview.

See the [comparison with related crates](docs/related.md) and [contribution guide](CONTRIBUTING.md). Bindery is licensed under the [MIT License](LICENSE).
