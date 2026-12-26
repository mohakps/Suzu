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

## Renderer

Default renderer is wgpu on the Vulkan backend. On the test laptop it was
the only smooth drag-resize path at low memory (75 MB idle, stock minimal);
every glow/OpenGL variant lagged intermittently with RAM/GPU spikes.
Machines without a usable Vulkan adapter fall back automatically to wgpu
DX12 with Mailbox present mode (also smooth, 125 MB).

Override for testing: `SUZU_RENDERER=vulkan|dx12|glow|auto`. Glow is a
development-only cargo feature, not shipped:

```sh
cargo build -p suzu --features glow
```

`SUZU_DEBUG=1` shows a frame-stats overlay with the active renderer.

## Installer

Per-user MSI with the standard Windows Installer wizard, no admin rights.
Installs to `%LOCALAPPDATA%\Programs\Suzu` with a Start Menu shortcut,
Add/Remove Programs entry, and in-place upgrades.

On Windows with WiX v3:

```sh
candle -arch x64 -ext WixUIExtension -dSuzuExe=target\x86_64-pc-windows-msvc\release\suzu.exe installer\Suzu.wxs
light -ext WixUIExtension -cultures:en-us Suzu.wixobj -o Suzu-Setup-0.1.3-prototype.msi
```

On Linux, `installer/build-msi.py` builds the same MSI with wixl plus
the standard WixUI_InstallDir tables injected via msibuild (WiX v5
rejects directory names on Linux, WiX v3 light needs native
winterop.dll, wixl has no UI support). Needs `wixl`, `msitools` and
`cabextract` packages:

```sh
python3 installer/build-msi.py
```

`installer/suzu.nsi` is the retired NSIS script, kept for reference.

## Layout

- `crates/suzu-core`: instance and profile data model, version rules.
- `crates/suzu`: egui interface.
- `crates/suzu-diag`, `crates/suzu-diag-old`: resize diagnostic variants.
- `installer`: WiX MSI source.
