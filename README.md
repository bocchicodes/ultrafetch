<div align="center">

# ultrafetch

**A high-performance, TrueColor system information utility and live terminal dashboard written in Rust.**

[![Release](https://img.shields.io/github/v/release/bocchicodes/ultrafetch?include_prereleases&style=flat-square&color=00ebd2)](https://github.com/bocchicodes/ultrafetch/releases)
[![Platforms](https://img.shields.io/badge/platform-Windows%20%7C%20Linux%20%7C%20macOS-1f6feb?style=flat-square)](#installation)
[![Language](https://img.shields.io/badge/language-Rust-d97706?style=flat-square)](https://www.rust-lang.org/)
[![Status](https://img.shields.io/badge/status-v0.5.0--beta-00c8a0?style=flat-square)](#beta-release-notes-v050-beta)

<br />

<img src="demo-beta.gif" alt="ultrafetch v0.5.0-beta terminal demonstration" width="840" />

</div>

---

## Table of Contents

- [Overview](#overview)
- [Key Features](#key-features)
- [Complete System Telemetry Reference](#complete-system-telemetry-reference)
- [Installation](#installation)
- [Usage and CLI Reference](#usage-and-cli-reference)
- [Fullscreen and Live Dashboard Mode](#fullscreen-and-live-dashboard-mode)
- [Privacy and Streamer Mode](#privacy-and-streamer-mode)
- [Supported Logos and Distro Aliases](#supported-logos-and-distro-aliases)
- [Architecture and Performance](#architecture-and-performance)
- [Troubleshooting and Common Fixes](#troubleshooting-and-common-fixes)
- [Frequently Asked Questions](#frequently-asked-questions)
- [Building, Testing, and Contributing](#building-testing-and-contributing)
- [Beta Release Notes (v0.5.0-beta)](#beta-release-notes-v050-beta)

---

## Overview

`ultrafetch` is a zero-configuration, cross-platform system information tool and real-time terminal monitor built in Rust for Windows, Linux, and macOS. It is designed to look sharp out of the box on dark-mode terminals without requiring manual JSON or shell configuration files, while delivering comprehensive hardware, OS, display, storage, and session telemetry at native binary speed.

Unlike traditional one-shot fetch scripts that run probes sequentially and spawn slow subprocesses, `ultrafetch` executes independent system probes concurrently during its CPU sampling window, reads OS metadata directly from native interfaces (Windows Registry, Win32 FFI, Linux `/sys` and `/etc`), and includes built-in fullscreen live monitoring, one-flag privacy masking, and GitHub self-updating in a single executable.

---

## Key Features

### Parallel Hardware and OS Probing
- Uses `std::thread::scope` to execute OS/BIOS, disk, GPU/VRAM, display, network, package, battery, and session probes in parallel.
- Overlaps all hardware and filesystem queries with the CPU usage sample interval (~180 ms) so total startup time stays tight without pulling in an async runtime like Tokio.
- Includes `--fast` mode to bypass the CPU usage sleep interval completely for near-instant one-shot output.

### Real-Time Interactive Live Dashboard (`--live`)
- Runs inside the terminal alternate screen buffer with 1-second live updates for CPU usage, peak CPU frequency, used/available RAM, swap usage, progress bars, and system uptime.
- Uses DEC Synchronized Output (`\x1b[?2026h` / `\x1b[?2026l`) to eliminate frame tearing and flicker during redraws.
- Supports live interactive zoom (`Ctrl+Up`, `Ctrl+Down`, `Ctrl+0`) that dynamically scales column gaps, separator length, progress bar widths, and adds a rounded TrueColor border frame when zoomed in (`+1` to `+5`).
- Uses targeted refreshes (`refresh_cpu_usage`, `refresh_cpu_frequency`, `refresh_memory`) during live loops rather than re-querying static hardware strings every second.

### One-Flag Privacy and Streamer Mode (`--video` / `--privacy`)
- Masks `user@hostname` to `user@ultrafetch`.
- Replaces `Local IP` with a dimmed `Hidden` indicator.
- Scrubs the local username out of detected shell, terminal, and DE/WM paths (`\Users\<name>`, `/Users/<name>`, `/home/<name>`).
- Works identically in one-shot mode, `--fullscreen`, and `--live` (showing a `PRIVACY` indicator in the dashboard footer).

### 18 Enlarged, Dark-Mode-Tuned TrueColor ASCII Logos
- Every supported OS logo is rendered at 16 to 19 lines tall (~28 to 44 columns wide) so it vertically balances against the expanded telemetry block.
- Vertically centers the logo automatically alongside the system info stack regardless of how many optional fields (BIOS, Battery, Swap, Storage, Packages) are present on a given machine.
- Uses 24-bit TrueColor RGB palettes tuned specifically for dark terminal backgrounds via diagonal gradients, horizontal color bands, and multi-channel masking (no harsh neon washout or raw placeholder characters).
- Pre-allocates ANSI output buffers and elides redundant escape codes when consecutive characters share the same RGB color.

### Comprehensive Cross-Platform Telemetry
- Collects up to 24 distinct system fields across OS, firmware, display, compute, memory, storage, power, locale, and network categories.
- Automatically hides irrelevant or empty fields (for example, `Battery` is omitted on desktops, `Swap` is omitted when disabled, `Storage` is omitted on single-drive systems, and OEM placeholder strings like `To be filled by O.E.M.` or `Default string` are filtered out).
- Color-coded Unicode progress bars for `Memory`, `Swap`, and `Disk` that dynamically shift from emerald green (`<= 60%`) to amber (`> 60%`) to crimson (`> 85%`).

### Dual Icon Engine (Nerd Font and Pure ASCII)
- Renders crisp Nerd Font glyphs by default with per-vendor OS, CPU, GPU, shell, and terminal matching.
- Provides `--ascii-icons` to switch every icon to fixed-width, color-coded 3-letter ASCII badges (`OS`, `ARC`, `HST`, `BIO`, `KRN`, `PKG`, `RAM`, `SWP`, `DSK`, `BAT`, `IP`, etc.) for terminals without Nerd Fonts installed.

### Built-In Self-Updater (`--update`)
- Checks GitHub Releases directly via `self_update` and replaces the running binary in place with download progress reporting.
- Detects permission errors on package-managed installations and prints the exact native upgrade commands for WinGet, Debian/Ubuntu (`apt`), and Fedora/RHEL (`dnf`).

---

## Complete System Telemetry Reference

Every field below is collected natively with zero external CLI wrappers wherever possible.

| Field | Format / Example | Windows Probe | Linux Probe | macOS Probe | Live Refresh |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **Header** | `user@host` (or `user@ultrafetch` in `--video`) | `USERNAME` + `System::host_name()` | `USER` + `System::host_name()` | `USER` + `System::host_name()` | Static |
| **OS** | `Windows 11 Home 26H2 (x86_64)` | Registry `ProductName`, `CurrentBuildNumber` (>=22000 maps to Windows 11), `DisplayVersion` | `/etc/os-release` (`PRETTY_NAME`, `ID`) | `System::os_version()` | Static |
| **Arch** | `x86_64`, `aarch64` | `std::env::consts::ARCH` | `std::env::consts::ARCH` | `std::env::consts::ARCH` | Static |
| **Host** | `Micro-Star International Co., Ltd. MS-7C95` | Registry `HARDWARE\DESCRIPTION\System\BIOS` (`SystemManufacturer` + `SystemProductName`) | `/sys/devices/virtual/dmi/id/{sys_vendor,product_name}` or `/proc/device-tree/model` | `sysctl -n hw.model` | Static |
| **BIOS** | `2.80 (06/22/2021)` | Registry `BIOSVersion` + `BIOSReleaseDate` | `/sys/devices/virtual/dmi/id/{bios_version,bios_date}` | Hidden if unavailable | Static |
| **Kernel** | `WIN32_NT 10.0.26300.10251` | Registry `CurrentBuildNumber` + `UBR` | `System::kernel_version()` | `System::kernel_version()` | Static |
| **Uptime** | `1h 24m 30s` / `4d 2h 15m` | `System::uptime()` | `System::uptime()` | `System::uptime()` | Yes (1s) |
| **Packages** | `2 (scoop), 15 (cargo), 1 (winget)` | Directory counts in `scoop\apps`, `.cargo\bin`, `WinGet\Packages` | `/var/lib/pacman/local`, `/var/lib/dpkg/status`, `/var/lib/flatpak/app` | `/opt/homebrew/Cellar`, `/usr/local/Cellar` | Static |
| **Shell** | `PowerShell`, `bash`, `zsh`, `fish` | `SHELL`, `PSModulePath`/`PROMPT`, `COMSPEC` | `SHELL` basename | `SHELL` basename | Static |
| **Term** | `Windows Terminal`, `Kitty`, `iTerm2`, `Alacritty` | `WT_SESSION`, `TERM_PROGRAM`, `TERM`, fallback `Windows Console` | `TERM_PROGRAM`, `KITTY_WINDOW_ID`, `ALACRITTY_*`, `KONSOLE_VERSION`, `GNOME_TERMINAL_SCREEN`, `TERM` | `TERM_PROGRAM` + `TERM_PROGRAM_VERSION` | Static |
| **DE/WM** | `Desktop Window Manager (Fluent)` | Built-in `Desktop Window Manager (Fluent)` | `XDG_CURRENT_DESKTOP` / `DESKTOP_SESSION` + `XDG_SESSION_TYPE` (Wayland/X11/TTY) | Built-in `Aqua / Quartz` | Static |
| **Theme** | `System: Dark, Apps: Dark` | Registry `Themes\Personalize` (`AppsUseLightTheme`, `SystemUsesLightTheme`) | `GTK_THEME` environment variable | `defaults read -g AppleInterfaceStyle` | Static |
| **Display** | `3840x2160 @ 60 Hz` | Native Win32 FFI `EnumDisplaySettingsW` (`user32.dll`) | `/sys/class/drm/*/status` (`connected`) + `modes` | `system_profiler SPDisplaysDataType` (`Resolution:`) | Static |
| **CPU** | `AMD Ryzen 7 3700X (8c/16t) @ 3.60 GHz [9.1%]` | `sysinfo` brand (cleaned), physical/logical cores, peak MHz, avg usage | `sysinfo` brand (cleaned), physical/logical cores, peak MHz, avg usage | `sysinfo` brand (cleaned), physical/logical cores, peak MHz, avg usage | Yes (usage + GHz) |
| **GPU** | `NVIDIA GeForce RTX 3070 (8.00 GiB)` | Registry Display Class `{4d36e968-...}` (`DriverDesc` + `qwMemorySize`/`MemorySize`), filters Microsoft Basic Display | `lspci` VGA / 3D / Display controllers | `system_profiler SPDisplaysDataType` (`Chipset Model:`) | Static |
| **Memory** | `11.16 / 31.93 GiB (35%) [bar]` | `sysinfo` used / total memory (GiB) | `sysinfo` used / total memory (GiB) | `sysinfo` used / total memory (GiB) | Yes (1s) |
| **Mem Free** | `20.76 GiB available` | `sysinfo` available memory (GiB) | `sysinfo` available memory (GiB) | `sysinfo` available memory (GiB) | Yes (1s) |
| **Swap** | `0.00 / 5.00 GiB (0%) [bar]` | `sysinfo` used / total swap (hidden if `<= 0.01 GiB`) | `sysinfo` used / total swap (hidden if `<= 0.01 GiB`) | `sysinfo` used / total swap (hidden if `<= 0.01 GiB`) | Yes (1s) |
| **Disk** | `150.3 / 931.3 GiB (16%) [C: NTFS] [bar]` | `sysinfo::Disks` pinned to `C:\` | `sysinfo::Disks` pinned to `/` | `sysinfo::Disks` pinned to `/` | Static |
| **Storage** | `2 drives (938.9 GiB total)` | Deduplicated mounted volumes with `total_space > 0` (shown if `> 1` drive) | Deduplicated block devices (skips duplicate bind mounts) | Deduplicated volumes | Static |
| **Battery** | `82% [Charging]` | Native Win32 FFI `GetSystemPowerStatus` (`kernel32.dll`, hidden on desktops) | `/sys/class/power_supply/BAT*/{capacity,status}` | `pmset -g batt` | Static |
| **Locale** | `it-IT`, `en_US.UTF-8` | Registry `Control Panel\International` (`LocaleName`) | `LC_ALL`, `LC_CTYPE`, `LANG` | `LC_ALL`, `LC_CTYPE`, `LANG` | Static |
| **Timezone** | `W. Europe Standard Time`, `Europe/Rome` | `TZ` or Registry `TimeZoneInformation` (`TimeZoneKeyName`) | `TZ` or `/etc/timezone` | `TZ` | Static |
| **Local IP** | `192.168.1.104` (or `Hidden` in `--video`) | Non-blocking UDP route socket (`8.8.8.8:80`) | Non-blocking UDP route socket (`8.8.8.8:80`) | Non-blocking UDP route socket (`8.8.8.8:80`) | Static |
| **Palette** | 7-color TrueColor swatch strip | ANSI 24-bit RGB blocks | ANSI 24-bit RGB blocks | ANSI 24-bit RGB blocks | Static |

---

## Installation

### Pre-Built Binaries (Recommended for `v0.5.0-beta`)

Download the archive or native package matching your OS and CPU architecture from the [GitHub Releases](https://github.com/bocchicodes/ultrafetch/releases) page:

- **Windows (`x86_64`)**: `.zip` archive containing `ultrafetch.exe`
- **Linux (`x86_64` / `aarch64`)**: `.tar.gz` archive, `.deb` package, and `.rpm` package
- **macOS (`x86_64` / `aarch64`)**: `.tar.gz` archive

#### Windows (PowerShell Installer)
Run this in PowerShell on 64-bit Windows 10/11 to download the latest release, install `ultrafetch.exe` to `%LOCALAPPDATA%\Programs\ultrafetch`, and add that folder to your user `PATH` (no Administrator rights needed):
```powershell
irm https://raw.githubusercontent.com/bocchicodes/ultrafetch/main/install.ps1 | iex
```
Or download `install.ps1` from this repository and run it with optional arguments:
```powershell
powershell -ExecutionPolicy Bypass -File .\install.ps1
powershell -ExecutionPolicy Bypass -File .\install.ps1 -Version v0.5.0-beta
powershell -ExecutionPolicy Bypass -File .\install.ps1 -InstallDir C:\Tools\ultrafetch
```
Restart your terminal after the installer finishes, then run `ultrafetch --version`.

#### Windows (Manual Archive)
1. Download the Windows `.zip` from GitHub Releases and extract `ultrafetch.exe`.
2. Move `ultrafetch.exe` into a folder on your `PATH` (for example, `C:\Users\<you>\bin` or `%USERPROFILE%\.cargo\bin`).
3. Open a new terminal window and run `ultrafetch --version`.

#### Debian / Ubuntu (`.deb`)
```bash
sudo apt install ./ultrafetch_<version>_amd64.deb
```

#### Fedora / RHEL / Rocky / AlmaLinux (`.rpm`)
```bash
sudo dnf install ./ultrafetch-<version>-1.x86_64.rpm
```
*(Note: RPM pre-release versions use a tilde separator, such as `0.5.0~beta`, to satisfy RPM version sorting.)*

#### Linux / macOS (`.tar.gz`)
```bash
tar -xzf ultrafetch-*.tar.gz
sudo mv ultrafetch /usr/local/bin/ultrafetch
chmod +x /usr/local/bin/ultrafetch
```

### Windows via WinGet (Stable Releases)
WinGet tracks stable releases (beta pre-releases are published on GitHub Releases first):
```powershell
winget install bocchicodes.ultrafetch
```
To upgrade a WinGet installation when a new stable release ships:
```powershell
winget upgrade bocchicodes.ultrafetch
```

### Build and Install from Source (Cargo)
Requires Rust (stable toolchain, 1.80+ recommended):
```bash
git clone https://github.com/bocchicodes/ultrafetch.git
cd ultrafetch
cargo install --path . --force
```

### Verify Your Installation
Confirm which binary your shell is executing and check the version:

**PowerShell (Windows):**
```powershell
Get-Command ultrafetch -All
ultrafetch --version
```

**Bash / Zsh (Linux / macOS):**
```bash
which -a ultrafetch
ultrafetch --version
```

---

## Usage and CLI Reference

### Common Examples
```bash
# Standard fetch with live CPU usage measurement
ultrafetch

# Instant one-shot startup (skips the ~180ms CPU sample window)
ultrafetch --fast

# Privacy mode for recordings, streams, or public screenshots
ultrafetch --video

# Centered fullscreen view (static)
ultrafetch --fullscreen

# Real-time 1-second live monitoring dashboard
ultrafetch --live

# Combine flags freely: live dashboard + privacy mode + custom logo
ultrafetch --live --video --logo kali

# Pure ASCII badge mode for terminals without Nerd Fonts
ultrafetch --ascii-icons

# Check GitHub Releases and self-update
ultrafetch --update
```

### Complete CLI Options Table

| Short Flag | Long Flag | Argument | Description |
| :--- | :--- | :--- | :--- |
| `-f` | `--fullscreen` | None | Render centered inside the terminal alternate screen buffer. |
| `-l` | `--live` | None | Implies `--fullscreen` and enables 1-second live updates for CPU usage, CPU frequency, Memory, Mem Free, Swap, and Uptime. |
| `-p` | `--video`, `--privacy` | None | Mask `user@host`, hide `Local IP`, and scrub the current username from displayed paths. |
| | `--fast` | None | Skip the ~180 ms CPU usage sample for instant one-shot execution (omits `[X.X%]` from the CPU line). Ignored when `--live` is active. |
| | `--logo` | `<NAME>` | Override the auto-detected OS logo with any supported logo name or distro alias. |
| | `--ascii-icons` | None | Replace Nerd Font icons with color-coded 3-character ASCII badges. |
| | `--update` | None | Query GitHub Releases for `bocchicodes/ultrafetch` and self-update the executable. |
| `-v` | `--version` | None | Print `ultrafetch v<version>` and exit with code `0`. |
| `-h` | `--help` | None | Print CLI usage summary and supported logo names, then exit with code `0`. |

### Exit Codes

| Code | Meaning |
| :--- | :--- |
| `0` | Normal execution, `--help`, `--version`, or successful `--update`. |
| `1` | Runtime or `--update` failure (network error, permission denied, or I/O failure). |
| `2` | Invalid CLI argument or missing value for `--logo`. |

---

## Fullscreen and Live Dashboard Mode

Running `ultrafetch --fullscreen` or `ultrafetch --live` switches your terminal into raw mode and enters the alternate screen buffer so your previous command history stays untouched when you exit.

### Interactive Keybindings

| Key Combination | Action |
| :--- | :--- |
| `Ctrl + Up` | Zoom in (up to `+5`): widens progress bars, increases column spacing, and enables a rounded cyan border frame at zoom `+1` and above. |
| `Ctrl + Down` | Zoom out (down to `-2`): compacts progress bars and spacing for smaller terminal windows. |
| `Ctrl + 0` | Reset zoom level back to `0`. |
| `q` or `Q` | Exit dashboard and restore terminal state. |
| `Esc` | Exit dashboard and restore terminal state. |
| `Enter` | Exit dashboard and restore terminal state. |
| `Ctrl + C` | Exit dashboard and restore terminal state. |

### How Dynamic Zoom Scaling Works
- **Zoom `-2` to `0`:** Compact frameless centered layout; progress bars scale from 6 to 10 characters wide and the gap between the logo and telemetry scales from 2 to 4 columns.
- **Zoom `+1` to `+5`:** Automatically draws a rounded Unicode box frame (`╭─╮`, `│`, `╰─╯`) around the entire logo + telemetry block (whenever terminal dimensions allow), widens progress bars up to 28 characters, expands the header separator, and automatically performs a full clear only if line width changes across live refreshes.
- **Window Resize Events:** Resizing the terminal window immediately re-centers both the content and the box frame without needing to restart.

---

## Privacy and Streamer Mode

Passing `-p`, `--video`, or `--privacy` sanitizes personally identifying output before it ever reaches `stdout`:

| Field | Normal Mode | Privacy Mode (`--video`) |
| :--- | :--- | :--- |
| **Header** | `actualuser@actualhost` | `user@ultrafetch` |
| **Local IP** | `192.168.1.104` | `Hidden` (dimmed) |
| **Shell / Term / DE/WM** | Raw detected values | Any `\Users\<user>`, `/Users/<user>`, or `/home/<user>` segments replaced with `user` |
| **Live Footer** | `ULTRAFETCH LIVE ...` | `ULTRAFETCH LIVE · PRIVACY ...` |

What remains visible in privacy mode: hardware specs (CPU, GPU, RAM, Disk, Display), OS/kernel/BIOS versions, uptime, packages, theme, locale, and timezone.

---

## Supported Logos and Distro Aliases

All 18 logos are built directly into the binary with zero external asset files required. Pass any primary name or alias to `--logo <NAME>` (matching is case-insensitive).

| Primary Logo | Accepted Aliases (`--logo` and `/etc/os-release` `ID`) | Rendering Engine |
| :--- | :--- | :--- |
| `windows` | `win`, `win10`, `win11`, `msys`, `cygwin` | 4-pane diagonal cyan-to-blue gradient |
| `macos` | `darwin`, `apple`, `osx` | 6-band shaded rainbow stripes |
| `arch` | `archlinux`, `arch-linux`, `artix`, `garuda`, `cachyos`, `archcraft` | Diagonal ice-cyan to deep-blue gradient |
| `ubuntu` | `kubuntu`, `xubuntu`, `lubuntu`, `ubuntu-budgie`, `zorin`, `elementary` | Multi-channel masked orange-crimson circle + white ring |
| `fedora` | `nobara`, `bazzite`, `silverblue`, `kinoite`, `rhel`, `centos`, `rocky`, `almalinux` | Multi-channel masked royal blue badge + white infinity-f |
| `debian` | `raspbian`, `mx`, `antix`, `devuan` | Diagonal rose-to-crimson swirl gradient |
| `mint` | `linuxmint`, `linux-mint` | Multi-channel masked white-bordered emerald leaf + `lm` |
| `manjaro` | `manjaro` | Diagonal mint-to-forest geometric blocks |
| `pop` | `popos`, `pop_os`, `pop-os` | Multi-channel masked dark-teal circle + crisp white `P!` |
| `nixos` | `nix` | Multi-channel masked dual-tone ice/cobalt lambda snowflake |
| `endeavouros` | `endeavour`, `eos` | 3-channel masked purple, coral-red, and periwinkle sails |
| `opensuse` | `opensuse*`, `suse`, `sled`, `sles` | 3-channel masked emerald Geeko profile + eye socket & pupil |
| `kali` | `kali-linux` | 19-line density-shaded dragon with arctic-to-cobalt gradient |
| `gentoo` | `funtoo` | 2-channel masked lavender-to-indigo swirl + silver hollow eye |
| `alpine` | `postmarketos` | 3-channel masked alpine blue diamond + snow/ice peaks |
| `void` | `voidlinux` | 3-channel masked dual-tone sage/emerald ring + inner core |
| `freebsd` | `openbsd`, `netbsd`, `dragonfly`, `bsd` | 2-channel masked horned daemon emblem + specular highlight |
| `linux` | Any unrecognized distro ID (fallback) | 4-channel masked Tux penguin (slate, white, pupil, gold beak/feet) |

---

## Architecture and Performance

`ultrafetch` is engineered for low latency, predictable memory usage, and minimal dependencies:

1. **Zero-Overhead Scoped Threading:** `SysInfo::collect()` spawns scoped worker threads via `std::thread::scope` for the OS/BIOS bundle, disk enumeration, GPU/display detection, UDP route IP lookup, package counting, battery status, and environment inspection. While the main thread executes the 180 ms CPU sample wait required to compute accurate CPU utilization deltas, all background threads finish in parallel—so total wall-clock startup time in normal mode is dominated only by the CPU sample window itself.
2. **Direct Native OS APIs:**
   - On Windows, `ultrafetch` reads OS build/UBR, BIOS, host model, Dark/Light theme, GPU names, GPU VRAM, locale, and timezone directly from the Windows Registry via `winreg`, and calls `EnumDisplaySettingsW` (`user32.dll`) and `GetSystemPowerStatus` (`kernel32.dll`) directly over Rust FFI. It never spawns `powershell.exe`, `wmic`, or `cmd.exe`.
   - On Linux, `ultrafetch` reads directly from `/etc/os-release`, `/sys/devices/virtual/dmi/id/*`, `/sys/class/drm/*/modes`, `/sys/class/power_supply/BAT*`, `/etc/timezone`, and package database directories/files instead of shelling out to `dpkg -l`, `pacman -Q`, or `flatpak list`.
   - On macOS, `system_profiler SPDisplaysDataType` is invoked once and parsed in a single pass for both `GPU` and `Display`.
3. **Directory-Entry Package Counting:** Counting entries in `scoop\apps`, `.cargo\bin`, `WinGet\Packages`, `/var/lib/pacman/local`, `/var/lib/flatpak/app`, and Homebrew's `Cellar` completes in single-digit milliseconds, avoiding the 500 ms to 3,000 ms stalls typical of package manager CLI queries.
4. **ANSI Emission Optimization:** `emit_colored_line` pre-allocates each output string based on line length and only writes `\x1b[38;2;R;G;Bm` when the RGB triple changes from the previous non-space character, significantly reducing bytes written to the terminal in `--live` mode.

---

## Troubleshooting and Common Fixes

### 1. Running `ultrafetch` still shows an old version or old logos after `cargo install`
**Cause:** Multiple `ultrafetch` executables exist on your `PATH` (for example, an older WinGet install in `%LOCALAPPDATA%\Microsoft\WinGet\Links` or `/usr/local/bin/ultrafetch` appearing ahead of `~/.cargo/bin`).

**Fix (Windows PowerShell):**
```powershell
Get-Command ultrafetch -All
```
If more than one binary is listed:
- Uninstall the older WinGet package (`winget uninstall bocchicodes.ultrafetch`) if you are testing beta builds from source, or
- Reorder your user `PATH` so `%USERPROFILE%\.cargo\bin` comes first, then run `cargo install --path . --force` and open a new terminal.

**Fix (Linux / macOS):**
```bash
which -a ultrafetch
```
Remove the stale binary (for example, `sudo rm /usr/local/bin/ultrafetch`) or overwrite it with your newly built release binary (`target/release/ultrafetch`).

---

### 2. Icons appear as blank boxes, question marks, or tofu characters
**Cause:** Your terminal is using a standard font (such as Consolas, Cascadia Mono without NF, Menlo, or DejaVu Sans Mono) that does not include Nerd Font Private Use Area glyphs.

**Fix (two options):**
- **Instant workaround (no font install required):** Run with ASCII badges:
  ```bash
  ultrafetch --ascii-icons
  ```
- **Permanent fix:** Install a Nerd Font (such as `JetBrainsMono Nerd Font`, `CaskaydiaCove Nerd Font`, or `FiraCode Nerd Font` from [nerdfonts.com](https://www.nerdfonts.com/)) and select it in your terminal profile settings.

---

### 3. `ultrafetch --update` fails with "Permission denied" or "Access is denied"
**Cause:** `ultrafetch` was installed into a system-protected or package-manager-owned directory (`/usr/bin`, `/usr/local/bin`, or WinGet's managed packages folder), which cannot be overwritten by an unprivileged self-updater.

**Fix:**
- **Windows (WinGet):** Run `winget upgrade bocchicodes.ultrafetch`
- **Debian / Ubuntu (`.deb`):** Download the latest `.deb` from GitHub Releases and run `sudo apt install ./ultrafetch_<version>_amd64.deb`
- **Fedora / RHEL (`.rpm`):** Download the latest `.rpm` from GitHub Releases and run `sudo dnf install ./ultrafetch-<version>-1.x86_64.rpm`
- **Manual `/usr/local/bin` install on Linux/macOS:** Run `sudo ultrafetch --update` or reinstall into a user-writable directory such as `~/.local/bin` or `~/.cargo/bin`.

---

### 4. `ultrafetch --update` says "already up to date" even though a beta release exists
**Cause:** Beta releases (such as `v0.5.0-beta`) are marked as GitHub **Pre-releases**. The GitHub Releases API `latest` endpoint only returns stable releases, so `--update` will not force stable users onto pre-release builds automatically.

**Fix:** To install or upgrade a beta release, download the pre-release binary manually from the [GitHub Releases](https://github.com/bocchicodes/ultrafetch/releases) page or build from the `main` branch via `cargo install --path . --force`.

---

### 5. Colors look flat, broken, or raw escape codes (`[38;2;...m`) print on screen
**Cause:** The terminal emulator does not support 24-bit TrueColor ANSI sequences (most commonly seen in legacy Windows `conhost.exe` on older Windows 10 builds, `tmux`/`screen` without TrueColor passthrough, or redirected pipe output).

**Fix:**
- **Windows:** Use **Windows Terminal** (recommended) instead of legacy Command Prompt (`conhost.exe`).
- **tmux:** Add TrueColor support to `~/.tmux.conf`:
  ```tmux
  set -g default-terminal "tmux-256color"
  set -ga terminal-overrides ",*256col*:Tc"
  ```
- **macOS:** Use **iTerm2**, **Kitty**, **Alacritty**, **WezTerm**, or **Ghostty** instead of the default macOS `Terminal.app` (which is limited to 256 colors and approximates TrueColor).

---

### 6. `Term` shows `Windows Console` or `Unknown` inside custom terminal emulators
**Cause:** `ultrafetch` identifies terminals via standard environment variables (`WT_SESSION`, `TERM_PROGRAM`, `KITTY_WINDOW_ID`, `ALACRITTY_SOCKET`, `KONSOLE_VERSION`, `GNOME_TERMINAL_SCREEN`, `TERM`) to avoid slow process-tree walks. Some third-party Windows terminals or integrated shells do not export `TERM_PROGRAM` or `WT_SESSION`.

**Fix:** This is a known limitation in `v0.5.0-beta`. If your terminal allows setting custom environment variables in its profile, set `TERM_PROGRAM=<YourTerminalName>` and `ultrafetch` will display it immediately. Parent-process terminal detection is planned for a future release.

---

### 7. `Ctrl+Up` / `Ctrl+Down` / `Ctrl+0` zoom keys do not respond in `--fullscreen` or `--live`
**Cause:** Some terminal emulators or desktop environments intercept `Ctrl+Up`, `Ctrl+Down`, or `Ctrl+0` globally (for example, to scroll terminal history, switch workspaces, or reset terminal font size) before the key event reaches `ultrafetch`.

**Fix:**
- In **Windows Terminal**, check `Settings -> Actions` to ensure `Ctrl+0` (Reset font size) or `Ctrl+Up/Down` are not bound globally if you want `ultrafetch` to receive them.
- In **macOS**, `Ctrl+Up` / `Ctrl+Down` are bound by default to Mission Control and Application Windows (`System Settings -> Keyboard -> Keyboard Shortcuts -> Mission Control`). Disable or rebind those shortcuts if you want to use interactive zoom.
- If a terminal blocks `Ctrl` arrow keys, `q`, `Esc`, and `Enter` will always exit cleanly.

---

### 8. `Display` or `Battery` or `BIOS` or `Packages` does not appear in the output
**Cause:** `ultrafetch` intentionally hides optional fields rather than printing `Unknown` or `N/A`:
- **Battery:** Automatically hidden on desktop PCs or VMs without a battery controller.
- **BIOS / Host:** Hidden if firmware reports OEM placeholder values (such as `To be filled by O.E.M.` or `Default string`) or inside containers/VMs without DMI tables.
- **Display on Linux:** Reads `/sys/class/drm/*/modes` for `connected` outputs. Headless servers, WSL, and some virtual GPU drivers do not expose DRM connector modes.
- **Packages:** Only shows package managers that actually have at least 1 installed package in their standard local directory/database.

---

### 9. `Disk` capacity looks slightly smaller than the advertised drive size (e.g., `931.3 GiB` for a "1 TB" SSD)
**Cause:** This is not a bug—it is binary GiB (`1024^3` bytes) vs. decimal GB (`1000^3` bytes). A `1,000,000,000,000`-byte drive equals `931.32 GiB` (`1000^4 / 1024^3`), which matches `fastfetch` and Windows Properties.

---

### 10. `Local IP` shows `Offline` even though the machine has local network access
**Cause:** `ultrafetch` determines the primary outbound interface IP by binding a local UDP socket and calling `connect("8.8.8.8:80")` (no packets are transmitted over the wire; the OS routing table simply picks the default route). On completely air-gapped LANs with no default gateway route, the OS cannot resolve a route to `8.8.8.8` and falls back to `Offline`.

---

### 11. Windows SmartScreen warns "Windows protected your PC" on downloaded `.exe`
**Cause:** Open-source pre-release binaries built via GitHub Actions are not signed with a paid commercial Authenticode code-signing certificate.

**Fix:** Click **More info** -> **Run anyway**, or verify the binary by building directly from source with `cargo install --path . --force`.

---

### 12. Compiling from source fails with `sysinfo` or `link.exe` errors
- **Windows (`linker 'link.exe' not found`):** Install the **Visual Studio Build Tools** with the **Desktop development with C++** workload (required by the `x86_64-pc-windows-msvc` Rust target).
- **Linux (`pkg-config` / OpenSSL missing for `self_update`):** Install your distro's OpenSSL development headers and `pkg-config`:
  - Debian / Ubuntu: `sudo apt install build-essential pkg-config libssl-dev`
  - Fedora / RHEL: `sudo dnf install gcc pkg-config openssl-devel`
  - Arch Linux: `sudo pacman -S base-devel pkgconf openssl`
- **Outdated Rust compiler:** Run `rustup update stable` and retry `cargo build --release`.

---

### 13. Terminal looks stuck in raw mode or cursor is hidden after a hard crash or `kill -9`
**Cause:** Under normal exits (`q`, `Esc`, `Enter`, `Ctrl+C`), `ultrafetch` always leaves the alternate screen, restores the cursor, and disables raw mode. Only an uncatchable signal like `SIGKILL` (`kill -9`) can bypass cleanup.

**Fix:** Run `reset` (Linux/macOS) or `printf '\033[?25h\033[?1049l'` to restore your terminal immediately.

---

## Frequently Asked Questions

### How is `ultrafetch` different from `fastfetch` and `neofetch`?
- **`neofetch`** is written in Bash, is archived/unmaintained, and takes hundreds of milliseconds to seconds to run due to heavy shell subprocessing.
- **`fastfetch`** is a mature C tool with an extensive JSONC configuration system and dozens of specialized modules, built primarily as a one-shot CLI tool.
- **`ultrafetch`** is a modern Rust alternative focused on **zero-config polish** and features built straight into the binary: an interactive **1-second `--live` fullscreen dashboard** with dynamic zoom and framed borders, **one-flag `--video` privacy masking**, **dark-mode-tuned 16–19 line TrueColor logos**, color-coded live progress bars, and a built-in **`--update`** self-updater.

### Why does normal `ultrafetch` take ~180–220 ms while `ultrafetch --fast` is nearly instant?
CPU usage percentage cannot be read from a single instant—it requires measuring active vs. idle CPU ticks across two points in time. `ultrafetch` sleeps for `180 ms` (or `sysinfo::MINIMUM_CPU_UPDATE_INTERVAL`, whichever is larger) to produce an accurate CPU usage reading, and runs all other hardware probes concurrently during that exact window. Passing `--fast` skips the sleep interval and omits the CPU usage percentage for instant startup.

### Does `ultrafetch` collect analytics, phone home, or send system data anywhere?
No. `ultrafetch` is 100% offline during normal, `--fast`, `--fullscreen`, `--live`, and `--video` execution.
- The UDP call used to detect `Local IP` (`connect("8.8.8.8:80")`) only queries the OS kernel routing table locally and does not wait for or send internet telemetry.
- The **only** time `ultrafetch` makes an outbound HTTPS request is when you explicitly run `ultrafetch --update` to query GitHub Releases.

### Why does `CPU` frequency sometimes differ between `ultrafetch` and `fastfetch`?
`fastfetch` often reports the CPU's advertised maximum boost clock (e.g., `4.40 GHz` on a Ryzen 7 3700X), whereas `ultrafetch` reports the current peak core frequency reported by the OS via `sysinfo` (e.g., `3.60 GHz` base/current clock) and refreshes it live in `--live` mode.

### Why does `GPU` VRAM show `8.00 GiB` in `ultrafetch` vs `7.83 GiB` in other tools?
On Windows, `ultrafetch` reads the total physical framebuffer size (`HardwareInformation.qwMemorySize`) reported by the display driver in the registry (`8,589,934,592` bytes = `8.00 GiB`), whereas DirectX/DXGI-based queries report *dedicated usable* memory minus driver-reserved overhead (~`7.83 GiB`).

### How much CPU and RAM does `--live` mode use while running?
In `--live` mode, `ultrafetch` sleeps between 1-second ticks via `crossterm::event::poll`, performs targeted CPU usage/frequency and memory refreshes only (skipping disk, GPU, registry, and package probes), and writes a single synchronized ANSI frame. Typical idle overhead is under 0.5% CPU and a few megabytes of RAM.

### Can I run `ultrafetch` automatically every time I open a terminal?
Yes. For the fastest shell startup, use `--fast`:
- **PowerShell (`$PROFILE`):** Add `ultrafetch --fast`
- **Bash (`~/.bashrc`):** Add `ultrafetch --fast`
- **Zsh (`~/.zshrc`):** Add `ultrafetch --fast`
- **Fish (`~/.config/fish/config.fish`):** Add `ultrafetch --fast` inside `if status is-interactive`

### Why is my Linux distribution showing the Arch, Ubuntu, Fedora, Debian, or Tux logo?
`ultrafetch` reads `ID=` from `/etc/os-release` and maps well-known derivative distributions to their parent emblem (for example, `cachyos` and `garuda` map to `arch`; `nobara` and `bazzite` map to `fedora`; `zorin` and `elementary` map to `ubuntu`; unrecognized distros fall back to `linux` Tux). You can override the logo at any time with `ultrafetch --logo <name>`.

### Can I use a custom config file or custom ASCII art?
Not yet. `ultrafetch` currently prioritizes zero-config simplicity so everything looks cohesive with zero setup. User-defined config support and custom ASCII art files are under consideration for post-beta releases.

### Why is `v0.5.0-beta` not on WinGet yet?
WinGet manifests are reserved for stable releases so users running `winget upgrade` do not unexpectedly land on beta software. Once `v0.5.0` stabilizes, the WinGet manifest will be updated to match.

### Does `ultrafetch` work inside WSL (Windows Subsystem for Linux)?
Yes. Inside WSL, `ultrafetch` runs as a native Linux binary, detects your installed WSL Linux distribution from `/etc/os-release`, and reports Linux kernel, memory, CPU, disk, and packages. Note that `Display`, `BIOS`, and `Battery` may be omitted under WSL since Microsoft's WSL2 virtual machine does not expose physical DRM displays or host DMI tables to the Linux guest.

### How can I report a bug or request a new distro logo?
Open an issue on [GitHub Issues](https://github.com/bocchicodes/ultrafetch/issues) and include:
1. Output of `ultrafetch --version`
2. Your OS, terminal emulator, and font
3. A screenshot (run with `ultrafetch --video` if you want to keep your username and IP private)

---

## Building, Testing, and Contributing

### Repository Layout

```text
ultrafetch/
├── Cargo.toml          # Crate manifest, version, and minimal dependencies
├── Cargo.lock          # Reproducible dependency lockfile
├── install.ps1         # PowerShell installer for 64-bit Windows
├── assets/
│   └── demo-beta.gif   # Animated README preview
└── src/
    ├── main.rs         # CLI parser, layout engine, progress bars, fullscreen & live TUI loop, self-updater
    ├── sys_probe.rs    # Parallel scoped-thread system telemetry probes & unit tests
    ├── logos.rs        # 18 TrueColor ASCII logos (gradient, banded, masked) & alignment tests
    └── icons.rs        # Nerd Font glyph and color-coded ASCII badge renderer
```

### Local Development Commands

```bash
# Run all unit tests (validates every logo's art/mask row widths, ANSI width math, CPU brand cleanup, and mount labels)
cargo test

# Build optimized release binary
cargo build --release

# Install release binary globally into ~/.cargo/bin
cargo install --path . --force
```

```powershell
# Preview every supported logo rapidly in PowerShell
foreach ($l in @("windows","macos","arch","ubuntu","fedora","debian","mint","manjaro","pop","nixos","endeavouros","opensuse","kali","gentoo","alpine","void","freebsd","linux")) {
    Write-Host "`n=== $l ==="
    ultrafetch --fast --video --logo $l
}
```

### Contributing Guidelines
1. Keep external crate dependencies minimal—prefer Rust `std` and native OS APIs over heavy third-party crates.
2. Any new logo added to `src/logos.rs` must pass `cargo test` (`all_supported_logos_render_cleanly`), match dark-mode contrast expectations, and maintain exact row-by-row art/mask width parity when using `render_masked`.
3. Never spawn slow subprocesses for probes that can be read directly from the registry, `/sys`, `/proc`, or filesystem directories.

---

## Beta Release Notes (`v0.5.0-beta`)

`v0.5.0-beta` is a major pre-release overhaul focused on performance, telemetry accuracy, and dark-mode visual polish:

- **Parallel Probing Engine:** Rebuilt `SysInfo::collect()` around `std::thread::scope` so OS, BIOS, disk, GPU, display, network, package, and battery probes run concurrently during the CPU sample window.
- **3x Expanded Telemetry:** Added `Arch`, `Host`, `BIOS`, full Windows `WIN32_NT 10.0.<build>.<ubr>` kernel version, `Packages`, `Theme` (Dark/Light), native `Display` resolution & refresh rate (Win32 `EnumDisplaySettingsW`, Linux DRM, macOS `system_profiler`), `GPU` VRAM on Windows, `Mem Free`, `Swap`, `[Mount FS]` disk tagging, multi-drive `Storage` summary, `Battery`, `Locale`, `Timezone`, and `Local IP`.
- **Enlarged Dark-Mode Logos:** Scaled all 18 built-in OS logos up to 16–19 lines with multi-channel masked rendering, a remade 19-line density-shaded Kali dragon, vertical centering beside the telemetry stack, and pre-allocated ANSI builders.
- **Accuracy and Alignment Fixes:** Fixed CPU brand cleanup (`8-Core Processor`, trademarks), standardized 10-column label alignment across all rows including `Disk`, preserved Unix `/` mount labels, and deduplicated multi-drive storage totals.
- **Leaner Live Mode:** Switched `refresh_live()` to targeted CPU usage, CPU frequency, and memory updates while retaining flicker-free synchronized rendering and interactive `Ctrl+Up/Down/0` zoom.
- **Privacy Mode (`--video` / `--privacy`):** Added one-flag masking for `user@host`, `Local IP`, and username path segments across all display modes.

---

## License

This project is open source. See the repository's `LICENSE` file for full terms and conditions.