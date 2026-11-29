# Contributing to Bindery

Thanks for helping. This page is short on purpose.

## Build and test

You need a stable Rust toolchain. The egui editor crate (`bindery-egui`) needs Rust 1.95 or newer because egui 0.37 does. The core crate has no such requirement.

```sh
cargo test --locked --workspace --all-features
```

To work on the core crate only:

```sh
cargo test -p bindery
cargo test -p bindery --all-features
```

On Linux, the egui crate's tests render with wgpu. Without a GPU, install a software Vulkan driver (`sudo apt-get install libvulkan1 mesa-vulkan-drivers`). The CI workflow does the same.

## The clippy gate

CI rejects any clippy warning. Run the same command before you push:

```sh
cargo clippy --locked --keep-going --workspace --all-features --all-targets -- -D warnings
```

There is no rustfmt check yet, because the code is not rustfmt-formatted. Do not reformat files you are not otherwise changing.

## Commits

Use a short prefix, then a plain description:

- `feat:` a new feature
- `fix:` a bug fix
- `docs:` documentation only
- `chore:` build, CI or tooling

You can add a scope: `feat(core): ...`. Keep one change per commit. Say how you checked it if that is not obvious.

## Rules that protect users

- **Command ids are stable.** An id such as `file.save` is written to users' files. Never rename or reuse one. To retire a command, remove it. Old files still load, because unknown ids are skipped.
- **The JSON file format is versioned.** It has a `version` field. If you change the format, bump the version, keep reading the old one, and add a test that loads a file of the old version.
- **Do not change what a binding string means.** `Mod+Shift+S` and the key names (W3C `KeyboardEvent.code` names) are part of the file format.
- Update `CHANGELOG.md` under `Unreleased` for changes users can see.

## Licence

Bindery is MIT licensed. By submitting a contribution you agree that it is licensed under the same MIT licence. Do not copy code from projects with an incompatible licence (for example GPL).
