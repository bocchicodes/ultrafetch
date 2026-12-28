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
Debian / Ubuntu / Linux Mint:

Bash
sudo apt install ./ultrafetch_<version>_amd64.deb
Linux / macOS / Windows Portable: Extract the .tar.gz or .zip and place ultrafetch in your PATH.

Build from Source (Rust & Cargo)
Bash
git clone https://github.com/bocchicodes/ultrafetch.git
cd ultrafetch
cargo install --path .
Usage
Bash
ultrafetch                   # Standard inline fetch with accurate CPU%
ultrafetch --fast            # Instant one-shot fetch (skips ~200ms CPU% sample)
ultrafetch --fullscreen      # Centered fullscreen mode (Ctrl+Up/Down to resize)
ultrafetch --live            # Live 1-second updating dashboard
ultrafetch --logo arch       # Override the detected OS logo
ultrafetch --ascii-icons     # Use color-coded ASCII badges instead of Nerd Font glyphs
ultrafetch --update          # Update to the latest GitHub Release
ultrafetch --version         # Show installed version

---

### Apply & Verify Inside `ultrafetch-main`
After saving those files inside `C:\Users\aless\Documents\ultrafetch-main`:

```powershell
cargo install --path . --force
ultrafetch --version
ultrafetch --fast
ultrafetch
ultrafetch --update
