# ultrafetch

A fast, zero-dependency, cross-platform system fetch tool written in 100% Rust — featuring 24-bit TrueColor gradient OS logos, brand-colored hardware icons, a fullscreen mode with live resizing, and a 1-second updating dashboard.

## Features
- **Fast & Native:** Written in Rust with direct Windows Registry GPU detection and targeted `sysinfo` refreshes.
- **Zero Dependencies:** Pre-built static binaries for Windows, Linux (`musl` / `.deb`), and macOS — no Rust or runtime libraries needed.
- **TrueColor Gradient Logos:** Supports `ultrafetch`, `arch`, `ubuntu`, `debian`, `fedora`, `linuxmint`, `manjaro`, `nixos`, `opensuse`, `kali`, `alpine`, `gentoo`, `freebsd`, `linux`, `macos`, and `windows`.
- **Brand-Colored Icons:** Automatic vendor coloring (NVIDIA green, AMD red, Intel blue, Apple white) with both Nerd Font and `--ascii-icons` modes.
- **Fullscreen & Live Modes:** Centered alternate-screen display with `Ctrl+↑/↓` layout resizing, `Ctrl+0` reset, and a 1-second live CPU/RAM refresh dashboard.
- **Built-In Self-Updater:** Run `ultrafetch --update` to check GitHub Releases and upgrade in place.

## Installation

### Pre-built Binaries (No Rust Required)
Download the latest archive or `.deb` package from [GitHub Releases](https://github.com/bocchicodes/ultrafetch/releases/latest):

- **Windows (WinGet):**
  ```powershell
  winget install bocchicodes.ultrafetch
