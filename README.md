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

Default renderer is glow (OpenGL), chosen for low memory use in a 2D interface.
A wgpu build is available for comparison:

```sh
cargo xwin build --release -p suzu --target x86_64-pc-windows-msvc --no-default-features --features wgpu
```

## Installer

Per-user NSIS installer, no admin rights. Installs to
`%LOCALAPPDATA%\Programs\Suzu` with a Start Menu shortcut and uninstaller.

```sh
makensis -DSUZU_EXE=../target/x86_64-pc-windows-msvc/release/suzu.exe installer/suzu.nsi
```

## Layout

- `crates/suzu-core`: instance and profile data model, version rules.
- `crates/suzu`: egui interface.
