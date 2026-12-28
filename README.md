# ultrafetch

A fast, zero-dependency, cross-platform system fetch tool written in 100% Rust — featuring 24-bit TrueColor gradient OS logos, brand-colored hardware icons, a fullscreen mode with live resizing, and a 1-second updating dashboard.

## Features

- **Fast & Native:** Written in Rust with direct Windows Registry GPU detection and targeted `sysinfo` refreshes.
- **Zero Dependencies:** Pre-built static binaries for Windows, Linux (`musl` / `.deb`), and macOS — no Rust or external runtime libraries needed.
- **TrueColor Gradient Logos:** Supports `ultrafetch`, `arch`, `ubuntu`, `debian`, `fedora`, `linuxmint`, `manjaro`, `nixos`, `opensuse`, `kali`, `alpine`, `gentoo`, `freebsd`, `linux`, `macos`, and `windows`.
- **Brand-Colored Icons:** Automatic vendor coloring (NVIDIA green, AMD red, Intel blue, Apple white) with both Nerd Font glyphs and `--ascii-icons` badge mode.
- **Fullscreen & Live Modes:** Centered alternate-screen layout with `Ctrl+↑/↓` resizing, `Ctrl+0` reset, and a 1-second live CPU/RAM dashboard.
- **Built-In Self-Updater:** Run `ultrafetch --update` to check GitHub Releases and update the binary in place.

## Installation

### Pre-built Binaries (No Rust Required)

Download the latest archive or `.deb` package from [GitHub Releases](https://github.com/bocchicodes/ultrafetch/releases/latest).

**Windows (WinGet) (soon approved for winget):**
```powershell
winget install bocchicodes.ultrafetch
```

**Debian / Ubuntu / Linux Mint (`.deb`):**
```bash
sudo apt install ./ultrafetch_<version>_amd64.deb
```

**Windows / Linux / macOS (Portable Binary):**
Extract the `.zip` or `.tar.gz` from GitHub Releases and move `ultrafetch` into a folder on your `PATH`.

### Build from Source (Rust & Cargo)

Make sure [Rust & Cargo](https://rust-lang.org/tools/install) are installed, then run:
```bash
git clone [https://github.com/bocchicodes/ultrafetch.git](https://github.com/bocchicodes/ultrafetch.git)
cd ultrafetch
cargo install --path .
```

## Usage

```bash
ultrafetch                   # Standard inline fetch with accurate CPU%
ultrafetch --fast            # Instant one-shot fetch (skips ~200ms CPU% sample)
ultrafetch --fullscreen      # Centered fullscreen mode (Ctrl+Up/Down to resize)
ultrafetch --live            # Live 1-second updating dashboard
ultrafetch --logo arch       # Override the detected OS logo
ultrafetch --ascii-icons     # Use color-coded ASCII badges instead of Nerd Font glyphs
ultrafetch --update          # Check GitHub Releases and self-update
ultrafetch --version         # Print version information
ultrafetch --help            # Show all options
```

## License

Licensed under the [MIT License](LICENSE).
