# ultrafetch

A fast, lightweight, cross-platform system fetch tool written in Rust — featuring 24-bit TrueColor gradient OS logos, brand-colored hardware icons, a fullscreen mode with live resizing, and a 1-second updating dashboard.

## Features
- **Fast & Native:** Written in Rust using `sysinfo` and `crossterm`.
- **TrueColor Gradient Logos:** Supports `ultrafetch`, `arch`, `ubuntu`, `debian`, `fedora`, `linuxmint`, `manjaro`, `nixos`, `opensuse`, `kali`, `alpine`, `gentoo`, `freebsd`, `linux`, `macos`, and `windows`.
- **Brand-Colored Icons:** Automatic hardware/vendor coloring (e.g., NVIDIA green, AMD red, Intel blue) with both Nerd Font and color-coded ASCII badge modes.
- **Fullscreen & Live Modes:** Centered alternate-screen display with `Ctrl+↑/↓` layout resizing, `Ctrl+0` reset, and a 1-second live CPU/RAM refresh dashboard.

## Installation
Make sure you have [Rust & Cargo](https://rust-lang.org/install.html) installed, then run:
```bash
git clone [https://github.com/bocchicodes/ultrafetch.git](https://github.com/bocchicodes/ultrafetch.git)
cd ultrafetch
cargo install --path .

USAGE

ultrafetch                   # Standard inline fetch (like fastfetch)
ultrafetch --fullscreen      # Centered fullscreen mode
ultrafetch --live            # Live 1-second updating dashboard
ultrafetch --logo arch       # Override the detected OS logo
ultrafetch --ascii-icons     # Use color-coded ASCII badges instead of Nerd Font glyphs