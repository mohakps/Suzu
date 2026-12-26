# Suzu

Lightweight Minecraft server manager for Windows. Native Rust and egui, no webview.

Status: prototype gate 1, home screen only. Sample data, no server control yet.

## Build

```sh
cargo test
cargo run -p suzu
```

Windows release build from Linux:

```sh
cargo xwin build --release -p suzu --target x86_64-pc-windows-msvc
```

## Layout

- `crates/suzu-core`: instance and profile data model, version rules.
- `crates/suzu`: egui interface.
