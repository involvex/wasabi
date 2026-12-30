# AGENTS.md

## Commands

- Linux: `cargo build --locked`, `cargo test --locked`, `cargo run --release`
- Linux package: `./packaging/tarball.sh`
- Windows (PowerShell): `.\build.ps1`, `.\build.ps1 -Run`, `.\build.ps1 -Release`
- Windows plugins: `.\build.ps1 -Plugins`
- Format: `cargo fmt --check`
- Linux CI also runs `cargo clippy --locked --all-targets -- -D warnings`

## Layout

- `src/` is the desktop client. `src/ui/` is Rune views.
- `plugins/` are WASM components. `registry/` holds built plugin artifacts.
- `packaging/` is the Linux tarball and installer. Windows uses `build.ps1`.
- Linux-only pieces: `ksni` tray, V4L2 camera, Unix sockets, `xdg-open`.

## Conventions

- Keep Linux behavior behind `cfg(unix)` / `cfg(target_os = "linux")`.
- Put Windows replacements behind `cfg(windows)` / `cfg(not(unix))`.
- Data root is `$WASABI_DATA`, else the OS data-local dir plus `wasabi`.
- One process per data folder. A second start shows the first window.

## Gotchas

- `dirs::state_dir()` is `None` on Windows. Window placement falls back to `dirs::config_dir()`.
- Windows has no `/proc/self/fd`. FFmpeg playback uses a named temp copy.
- `notify_rust::Hint` does not compile on Windows. Linux hints stay on Unix.
- Windows has no tray yet. `tray::start` returns false and closing the window quits.
- Windows camera listing is empty. Video send reports that no camera is available.
- This machine's Cargo `target-dir` is `F:/repos/cargo-target`, so the debug exe is `F:\repos\cargo-target\debug\wasabi.exe`.
- PATH may include MSYS `link.exe`. Windows builds still need the MSVC toolchain.
- Nightly may warn about `Send` recursion in `src/wa.rs`. That warning is pre-existing.
- The window is not borderless. `App::titlebar(Titlebar::new(64.).own_frame(true))` draws caption buttons; keep header rows on `.window_drag()`.

## Current work

Window chrome uses Rune `Titlebar` (64-point header band, native caption buttons). Tray, camera, zip/installer, and bundled FFmpeg are later work.

## Learned preferences

- Verify Windows with `.\build.ps1` and a real window, not only `cargo check`.
- Use a throwaway `$WASABI_DATA` folder when launching a smoke run.

## Learned workspace facts

- `.\build.ps1` and `cargo test --locked` succeeded on this Windows MSVC machine.
- Unlinked Windows launch shows **Link wasabi** with a QR code and phone-number pairing.
- `cargo test --locked` on Windows: 314 passed.
- Unlinked Windows launch with Rune titlebar shows caption buttons over the Link wasabi screen.
- FFmpeg on `PATH` is enough for Windows video/voice playback after the named-temp input change.
- Data: Windows `%LOCALAPPDATA%\wasabi\`. Settings: `%APPDATA%\wasabi\`.
