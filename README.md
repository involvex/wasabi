<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/logo-dark.svg">
  <img src="assets/logo.svg" width="120" alt="wasabi">
</picture>

# wasabi

**A fast WhatsApp desktop client for Linux and Windows, written in Rust.**

Native and GPU-drawn. No browser, no Electron.

![Rust 1.95+](https://img.shields.io/badge/rust-1.95%2B-dea584?logo=rust&logoColor=white)
![Linux](https://img.shields.io/badge/linux-X11%20%7C%20Wayland-39d891?logo=linux&logoColor=white)
![Windows](https://img.shields.io/badge/windows-10%20%7C%2011-0078d4?logo=windows&logoColor=white)
![License](https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-blue)

[Features](#features) · [Install](#install) · [Configuration](#configuration) · [Plugins](#plugins)

</div>

> [!WARNING]
> wasabi is unofficial and not affiliated with WhatsApp or Meta. Third-party
> clients can get an account restricted.

## Features

| | |
| --- | --- |
| **Chats** | Replies, edits, deletes, reactions, polls, mentions, forwarding and drafts. Pin, archive, mute, and search every message. |
| **Media** | Photos, stickers, videos and documents. Voice notes recorded and played in the app. |
| **Groups** | Create, join by link, rename, and see members. |
| **Status & Channels** | Post and view Status, following your phone's privacy. Read the Channels you follow. |
| **Desktop** | Notifications you can reply from, a tray icon, a command palette, and light and dark themes. |
| **Plugins** | Sandboxed WebAssembly plugins that get only the permissions you grant. |

wasabi links to your phone like WhatsApp Web does, using
[whatsapp-rust](https://crates.io/crates/whatsapp-rust) for the protocol and
[Rune](https://github.com/anomalyco/rune) for the interface.

## Install

Build from source. You need Rust 1.95+, `cmake` and a Vulkan driver.

```sh
git clone https://github.com/salman0ansari/wasabi
cd wasabi
./packaging/tarball.sh
./target/dist/wasabi-*-linux/install.sh
```

This adds wasabi to your app menu, under `~/.local`. Run `install.sh
--uninstall` to remove it. To try it without installing, use
`cargo run --release`.

### Windows

From PowerShell, with Rust (MSVC), the Visual Studio C++ build tools, and
CMake:

```powershell
.\build.ps1
.\build.ps1 -Run
.\build.ps1 -Release
```

Put `ffmpeg` and `ffprobe` on `PATH` to play videos, other audio, and
incoming video. Voice notes play without them. The tray icon and sending
video from a camera are not on Windows yet; closing the window quits.

Then link it from WhatsApp on your phone: **Settings → Linked devices**, and
scan the QR code (or link with your phone number instead).

## Configuration

| | |
| --- | --- |
| Data | Linux: `~/.local/share/wasabi/`. Windows: `%LOCALAPPDATA%\wasabi\`. Override with `$WASABI_DATA` |
| Settings | Linux: `~/.config/wasabi/settings.toml`. Windows: `%APPDATA%\wasabi\settings.toml` |
| Theme | Linux: `~/.config/wasabi/theme.toml`. Windows: `%APPDATA%\wasabi\theme.toml` |
| Shortcuts | Linux: `~/.config/wasabi/keymap.toml`. Windows: `%APPDATA%\wasabi\keymap.toml` |
| Plugins | Linux: `~/.config/wasabi/plugins/`. Windows: `%APPDATA%\wasabi\plugins\` |

Unlinking deletes everything wasabi stored for that account.

### Shortcuts

| Action | Keys |
| --- | --- |
| Command palette | <kbd>Ctrl</kbd> <kbd>K</kbd> |
| Search | <kbd>Ctrl</kbd> <kbd>F</kbd> |
| Next / previous chat | <kbd>Ctrl</kbd> <kbd>Tab</kbd> / <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>Tab</kbd> |
| Archive | <kbd>Ctrl</kbd> <kbd>E</kbd> |
| Mute | <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>M</kbd> |
| Mark unread | <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>U</kbd> |
| Pin | <kbd>Ctrl</kbd> <kbd>Shift</kbd> <kbd>P</kbd> |

Remap any of them in `keymap.toml`:

```toml
palette = "ctrl-p"
next_chat = ["ctrl-tab", "alt-down"]
archive_chat = []
```

### Theme

Override any colour in `theme.toml`. Changes apply live.

```toml
accent = "#e0a458"
```

## Plugins

Plugins are WebAssembly components. The interface lives in
[`wit/wasabi.wit`](wit/wasabi.wit), and [`plugins/echo`](plugins/echo) is a
complete example.

```toml
id = "echo"
name = "Echo"
version = "0.1.0"
permissions = ["messages", "ui", "send"]
network = ["example.com"]
```

A plugin gets only the permissions you approve, reaches only the hosts it
lists, and can be limited to chosen chats. Install one from the Plugins page,
or drop `plugin.toml` and `plugin.wasm` into the plugins folder:
`~/.config/wasabi/plugins/<id>/` on Linux, `%APPDATA%\wasabi\plugins\<id>\`
on Windows.

```sh
rustup target add wasm32-wasip2
cargo build --release --target wasm32-wasip2
```

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
