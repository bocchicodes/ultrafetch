<div align="center">

# ultrafetch

**A fast, zero-dependency, cross-platform system fetch tool written in 100% Rust.**

24-bit TrueColor gradient OS logos • Brand-colored hardware icons • Zoomable fullscreen & 1-second live dashboard

[![Latest Release](https://img.shields.io/github/v/release/bocchicodes/ultrafetch?style=flat-square&color=00ebd2)](https://github.com/bocchicodes/ultrafetch/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-8769ff?style=flat-square)](LICENSE)
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust-ff5573?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS-00c8ff?style=flat-square)](https://github.com/bocchicodes/ultrafetch/releases/latest)

<br />

![ultrafetch demo](demo-alpha.gif)

</div>

---

## Features

- **Blazing Fast & Native:** Written in pure Rust using targeted `sysinfo` refreshes (no unnecessary process-list scanning) and direct Windows Registry GPU detection (`winreg`) for sub-millisecond hardware lookups.
- **Zero-Dependency Binaries:** Ships as a single self-contained executable with static CRT linking on Windows and static `musl` builds on Linux—no Rust toolchain or external runtime libraries required.
- **24-Bit TrueColor Gradient Logos:** Smooth vertical RGB gradients across 16 built-in OS & distro logos, with automatic detection via `/etc/os-release` (`ID` and `ID_LIKE`).
- **Brand-Colored Hardware Icons:** Automatically tints icons to match your vendor (NVIDIA green, AMD red, Intel blue, Apple white, ARM cyan) with both **Nerd Font** glyphs and a zero-setup **`--ascii-icons`** badge mode.
- **Interactive Fullscreen & Live Modes:** Launch a centered alternate-screen layout with dynamic `Ctrl+↑/↓` zooming (including a rounded border frame when zoomed in) or watch CPU, RAM, and uptime update every second in `--live` mode.
- **Instant `--fast` Mode:** Need sub-20ms shell startup? Pass `--fast` to skip the ~200ms CPU delta measurement window.
- **Built-In Self-Updater:** Keep standalone binaries current with a single `ultrafetch --update` command powered by GitHub Releases.

---

## What It Displays

| Field | Details |
| :--- | :--- |
| **OS & Kernel** | Full OS version string, auto-detected distro logo, and kernel release |
| **Uptime** | Formatted system uptime (`d h m`), updated automatically in live mode |
| **Shell & Term** | Detects PowerShell, PowerShell 7, CMD, Git Bash, Bash, Zsh, Fish, Nushell, Windows Terminal, Kitty, WezTerm, Ghostty, Alacritty, VS Code, and more |
| **DE / WM** | Desktop environment or window manager (`Explorer (DWM)`, `Aqua (Quartz)`, `XDG_CURRENT_DESKTOP`, etc.) |
| **CPU** | Processor model, logical thread count, and accurately sampled real-time utilization `%` |
| **GPU** | Dedicated & integrated GPU names via Windows Registry, `system_profiler` (macOS), or `lspci` (Linux) |
| **Memory & Disk** | Used / Total GiB, percentage, and dynamic color-coded progress bars (green → yellow → red) |

---

##  Installation

### Windows (WinGet)
```powershell
winget install bocchicodes.ultrafetch
```

### Debian / Ubuntu / Linux Mint (`.deb`)
Download the latest `.deb` from [GitHub Releases](https://github.com/bocchicodes/ultrafetch/releases/latest) and install it with `apt`:
```bash
sudo apt install ./ultrafetch_<version>_amd64.deb
```

### Fedora / Nobara / Bazzite / RHEL (`.rpm`)
Download the latest `.rpm` from [GitHub Releases](https://github.com/bocchicodes/ultrafetch/releases/latest) and install it with `dnf`:
```bash
sudo dnf install ./ultrafetch-<version>-1.x86_64.rpm
```

### Portable Binaries (Windows, Linux, macOS)
No Rust or package manager needed:
1. Download the archive for your platform from [GitHub Releases](https://github.com/bocchicodes/ultrafetch/releases/latest):
   - **Windows:** `ultrafetch-vX.Y.Z-x86_64-pc-windows-msvc.zip`
   - **Linux (static musl — works on any distro):** `ultrafetch-vX.Y.Z-x86_64-unknown-linux-musl.tar.gz`
   - **Linux (glibc):** `ultrafetch-vX.Y.Z-x86_64-unknown-linux-gnu.tar.gz`
   - **macOS (Apple Silicon / Intel):** `ultrafetch-vX.Y.Z-aarch64-apple-darwin.tar.gz` / `x86_64-apple-darwin.tar.gz`
2. Extract the archive and place `ultrafetch` (`ultrafetch.exe` on Windows) in a directory on your `PATH`.

### Build from Source (Cargo)
Requires [Rust & Cargo](https://rust-lang.org/tools/install):
```bash
git clone [https://github.com/bocchicodes/ultrafetch.git](https://github.com/bocchicodes/ultrafetch.git)
cd ultrafetch
cargo install --path .
```

---

## Usage

```bash
ultrafetch                   # Standard inline fetch with accurate CPU%
ultrafetch --fast            # Instant one-shot fetch (skips ~200ms CPU% sample)
ultrafetch --fullscreen      # Centered fullscreen view with live resizing
ultrafetch --live            # Fullscreen dashboard with 1-second live CPU/RAM refresh
ultrafetch --logo arch       # Override the auto-detected OS logo
ultrafetch --ascii-icons     # Use color-coded ASCII tags ([WIN], [AMD], [NV ]) instead of Nerd Font glyphs
ultrafetch --update          # Check GitHub Releases and update in place
ultrafetch --version         # Print installed version
```

### CLI Options

| Flag | Short | Description |
| :--- | :---: | :--- |
| `--fullscreen` | `-f` | Display centered inside an alternate fullscreen buffer |
| `--live` | `-l` | Fullscreen dashboard with 1-second live CPU, RAM, and uptime refresh |
| `--fast` | — | Skip the ~200ms CPU usage sampling window for instant startup |
| `--logo <NAME>` | — | Force a specific OS or custom logo regardless of host OS |
| `--ascii-icons` | — | Render color-coded ASCII badges instead of Nerd Font icons |
| `--update` | — | Download and install the latest release directly from GitHub |
| `--version` | `-v` | Show the current `ultrafetch` version and exit |
| `--help` | `-h` | Show the help message and exit |

---

## Fullscreen & Live Controls

When running with `--fullscreen` or `--live`:

| Shortcut | Action |
| :--- | :--- |
| `Ctrl` + `↑` | Zoom in (expands spacing, progress bars, and adds a rounded frame) |
| `Ctrl` + `↓` | Zoom out (compact layout) |
| `Ctrl` + `0` | Reset zoom to default (`+0`) |
| `q` / `Esc` / `Enter` / `Ctrl+C` | Exit cleanly and restore terminal |

---

## Supported Logos

Use any of the following names with `--logo <NAME>`:

`arch` • `ubuntu` • `debian` • `fedora` • `linuxmint` • `manjaro` • `nixos` • `opensuse` • `kali` • `alpine` • `gentoo` • `freebsd` • `linux` • `macos` • `windows` • `ultrafetch`

> Derivative distros such as **CachyOS**, **EndeavourOS**, **Garuda**, **Pop!_OS**, **Zorin**, **Nobara**, **Bazzite**, and **Raspberry Pi OS** are automatically mapped to their parent family logo.

---

## Icons & Nerd Fonts

By default, `ultrafetch` renders crisp hardware and OS icons using [Nerd Fonts](https://www.nerdfonts.com/) (such as *JetBrainsMono Nerd Font* or *CaskaydiaCove Nerd Font*).

If you see placeholder diamonds (`◆` / `□`) next to the labels, either:
1. Switch your terminal font to any **Nerd Font**, **or**
2. Run `ultrafetch --ascii-icons` to display clean, color-coded text badges (`[OS]`, `[AMD]`, `[NV ]`, `[RAM]`, `[DSK]`) that work in every terminal font out of the box.

---

## Updating

- **Standalone / Cargo installs:**
  ```bash
  ultrafetch --update
  ```
- **WinGet installs:**
  ```powershell
  winget upgrade bocchicodes.ultrafetch
  ```
- **Debian / Ubuntu `.deb` installs:** Download the new `.deb` from [Releases](https://github.com/bocchicodes/ultrafetch/releases/latest) and run `sudo apt install ./ultrafetch_<version>_amd64.deb`.

---

## Building & Contributing

Contributions, bug reports, and new OS logos are welcome!

```bash
git clone [https://github.com/bocchicodes/ultrafetch.git](https://github.com/bocchicodes/ultrafetch.git)
cd ultrafetch
cargo build --release
```

Release binaries are compiled with `opt-level = 3`, `lto = true`, `codegen-units = 1`, and `strip = true` for minimal binary size and fast startup.

---

## 📄 License

Distributed under the [MIT License](LICENSE). Copyright © 2026 Hitori Gotoh.
