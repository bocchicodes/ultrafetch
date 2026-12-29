mod icons;
mod logos;
mod sys_probe;

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute, queue,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use icons::IconEngine;
use logos::{get_logo, visible_width, SUPPORTED_LOGOS};
use std::env;
use std::io::{self, Write};
use std::time::{Duration, Instant};
use sys_probe::SysInfo;
use sysinfo::System;

struct CliArgs {
    fullscreen: bool,
    live: bool,
    fast: bool,
    video: bool,
    logo_override: Option<String>,
    ascii_icons: bool,
}

fn run_update() -> i32 {
    let current = env!("CARGO_PKG_VERSION");
    println!("Checking GitHub for updates (current: v{})...", current);

    let status = self_update::backends::github::Update::configure()
        .repo_owner("bocchicodes")
        .repo_name("ultrafetch")
        .bin_name("ultrafetch")
        .show_download_progress(true)
        .current_version(current)
        .build()
        .and_then(|u| u.update());

    match status {
        Ok(s) if s.is_updated() => {
            println!("Updated ultrafetch to v{}!", s.version());
            0
        }
        Ok(_) => {
            println!("ultrafetch is already up to date (v{}).", current);
            0
        }
        Err(e) => {
            eprintln!("Update failed: {}", e);
            let lower = e.to_string().to_lowercase();
            if lower.contains("permission") || lower.contains("access is denied") {
                eprintln!("Hint: If installed via a package manager, update using:");
                eprintln!("  • Windows (WinGet): winget upgrade bocchicodes.ultrafetch");
                eprintln!(
                    "  • Debian / Ubuntu:  sudo apt install ./ultrafetch_<version>_amd64.deb"
                );
                eprintln!(
                    "  • Fedora / RHEL:    sudo dnf install ./ultrafetch-<version>-1.x86_64.rpm"
                );
            }
            eprintln!(
                "Manual downloads: https://github.com/bocchicodes/ultrafetch/releases/latest"
            );
            1
        }
    }
}

fn print_help() {
    println!(
        "ultrafetch v{ver}\n\n\
USAGE:\n  \
  ultrafetch [OPTIONS]\n\n\
OPTIONS:\n  \
  -f, --fullscreen       Display centered in fullscreen alternate screen\n  \
  -l, --live             Fullscreen dashboard with 1-second live CPU/RAM refresh\n  \
  -p, --video, --privacy Hide username, hostname, and local IP for videos/screenshots\n      \
      --fast             Skip the ~180ms CPU usage sample for instant one-shot startup\n      \
      --logo <NAME>      Force OS logo ({logos})\n      \
      --ascii-icons      Use color-coded ASCII badges instead of Nerd Font glyphs\n      \
      --update           Check GitHub Releases and self-update to the latest version\n  \
  -v, --version          Print version information\n  \
  -h, --help             Show this help message",
        ver = env!("CARGO_PKG_VERSION"),
        logos = SUPPORTED_LOGOS.join(", ")
    );
}

fn parse_args() -> CliArgs {
    let mut args = CliArgs {
        fullscreen: false,
        live: false,
        fast: false,
        video: false,
        logo_override: None,
        ascii_icons: false,
    };

    let mut it = env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "-f" | "--fullscreen" => args.fullscreen = true,
            "-l" | "--live" => {
                args.fullscreen = true;
                args.live = true;
            }
            "-p" | "--video" | "--privacy" => args.video = true,
            "--fast" => args.fast = true,
            "--ascii-icons" => args.ascii_icons = true,
            "--logo" => match it.next() {
                Some(name) if !name.starts_with('-') => args.logo_override = Some(name),
                _ => {
                    eprintln!(
                        "Error: --logo requires a logo name. Run 'ultrafetch --help' for options."
                    );
                    std::process::exit(2);
                }
            },
            "--update" => std::process::exit(run_update()),
            "-v" | "--version" => {
                println!("ultrafetch v{}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            unknown => {
                eprintln!(
                    "Unknown option: {}\nRun 'ultrafetch --help' for usage.",
                    unknown
                );
                std::process::exit(2);
            }
        }
    }
    args
}

fn scrub_user_path(text: &str, user: &str) -> String {
    if user.is_empty() || user == "user" {
        return text.to_string();
    }
    let mut out = text.to_string();
    for prefix in ["\\Users\\", "/Users/", "/home/"] {
        let needle = format!("{}{}", prefix, user);
        let replacement = format!("{}user", prefix);
        if out.contains(&needle) {
            out = out.replace(&needle, &replacement);
        }
    }
    if out.eq_ignore_ascii_case(user) {
        return "user".to_string();
    }
    out
}

fn progress_bar(pct: f64, width: usize) -> String {
    let clamped = pct.clamp(0.0, 100.0);
    let filled = ((clamped / 100.0) * width as f64).round().min(width as f64) as usize;
    let color = if clamped > 85.0 {
        "\x1b[38;2;255;75;95m"
    } else if clamped > 60.0 {
        "\x1b[38;2;255;200;70m"
    } else {
        "\x1b[38;2;0;240;170m"
    };
    format!(
        "{}{}\x1b[38;2;70;75;90m{}\x1b[0m",
        color,
        "█".repeat(filled),
        "░".repeat(width.saturating_sub(filled))
    )
}

fn build_frame(
    info: &SysInfo,
    ic: &IconEngine,
    logo: &[String],
    zoom: i32,
    video: bool,
) -> Vec<String> {
    let (acc, dim, rst) = (
        "\x1b[1;38;2;0;235;210m",
        "\x1b[38;2;130;140;160m",
        "\x1b[0m",
    );
    let bar_w = (10 + zoom * 3).clamp(6, 28) as usize;
    let gap = " ".repeat((4 + zoom * 2).clamp(2, 16) as usize);

    let header = if video {
        "user@ultrafetch".to_string()
    } else {
        info.user_host.clone()
    };
    let sep = "─".repeat(header.chars().count().max(32) + zoom.max(0) as usize * 3);

    let palette = [
        (255, 85, 115),
        (255, 160, 70),
        (255, 225, 85),
        (0, 240, 170),
        (0, 200, 255),
        (135, 105, 255),
        (240, 115, 255),
    ]
    .iter()
    .map(|(r, g, b)| format!("\x1b[38;2;{};{};{}m███\x1b[0m", r, g, b))
    .collect::<Vec<_>>()
    .join(" ");

    let core_label = match info.cpu_physical_cores {
        Some(phys) => format!("{}c/{}t", phys, info.cpu_logical_cores),
        None => format!("{}t", info.cpu_logical_cores),
    };
    let mut cpu_str = format!("{} ({})", info.cpu_brand, core_label);
    if let Some(ghz) = info.cpu_freq_ghz {
        cpu_str.push_str(&format!(" @ {:.2} GHz", ghz));
    }
    if let Some(pct) = info.cpu_usage {
        cpu_str.push_str(&format!(" [{:.1}%]", pct));
    }

    let shell = if video {
        scrub_user_path(&info.shell, &info.user)
    } else {
        info.shell.clone()
    };
    let terminal = if video {
        scrub_user_path(&info.terminal, &info.user)
    } else {
        info.terminal.clone()
    };
    let de_wm = if video {
        scrub_user_path(&info.de_wm, &info.user)
    } else {
        info.de_wm.clone()
    };
    let local_ip = if video {
        format!("{}Hidden{}", dim, rst)
    } else {
        info.local_ip.clone()
    };

    let mut info_lines = vec![
        format!("\x1b[1;38;2;0;255;200m{}\x1b[0m", header),
        format!("{}{}{}", dim, sep, rst),
        format!(
            "{}{}OS        {}{}",
            ic.os_icon(&info.distro_id),
            acc,
            rst,
            info.os_name
        ),
        format!(
            "{}{}Arch      {}{}",
            ic.render("󰘚", "ARC", (110, 210, 255)),
            acc,
            rst,
            info.arch
        ),
    ];

    if let Some(ref model) = info.host_model {
        info_lines.push(format!(
            "{}{}Host      {}{}",
            ic.render("󰌢", "HST", (120, 200, 255)),
            acc,
            rst,
            model
        ));
    }
    if let Some(ref bios) = info.bios_info {
        info_lines.push(format!(
            "{}{}BIOS      {}{}",
            ic.render("󰍛", "BIO", (150, 170, 220)),
            acc,
            rst,
            bios
        ));
    }

    info_lines.push(format!(
        "{}{}Kernel    {}{}",
        ic.render("", "KRN", (160, 175, 255)),
        acc,
        rst,
        info.kernel
    ));
    info_lines.push(format!(
        "{}{}Uptime    {}{}",
        ic.render("󰅐", "UP ", (255, 210, 90)),
        acc,
        rst,
        info.uptime
    ));

    if let Some(ref pkg) = info.packages {
        info_lines.push(format!(
            "{}{}Packages  {}{}",
            ic.render("󰏖", "PKG", (255, 180, 90)),
            acc,
            rst,
            pkg
        ));
    }
    info_lines.push(format!(
        "{}{}Shell     {}{}",
        ic.shell_icon(&shell),
        acc,
        rst,
        shell
    ));
    info_lines.push(format!(
        "{}{}Term      {}{}",
        ic.terminal_icon(&terminal),
        acc,
        rst,
        terminal
    ));
    info_lines.push(format!(
        "{}{}DE/WM     {}{}",
        ic.render("", "DE ", (210, 130, 255)),
        acc,
        rst,
        de_wm
    ));
    if let Some(ref theme) = info.theme {
        info_lines.push(format!(
            "{}{}Theme     {}{}",
            ic.render("󰏘", "THM", (240, 140, 215)),
            acc,
            rst,
            theme
        ));
    }
    if let Some(ref disp) = info.display {
        info_lines.push(format!(
            "{}{}Display   {}{}",
            ic.render("󰍹", "DSP", (125, 215, 255)),
            acc,
            rst,
            disp
        ));
    }

    info_lines.push(format!(
        "{}{}CPU       {}{}",
        ic.cpu_icon(&info.cpu_brand),
        acc,
        rst,
        cpu_str
    ));
    info_lines.push(format!(
        "{}{}GPU       {}{}",
        ic.gpu_icon(&info.gpu),
        acc,
        rst,
        info.gpu
    ));
    info_lines.push(format!(
        "{}{}Memory    {}{:.2} / {:.2} GiB ({:.0}%) {}",
        ic.render("", "RAM", (0, 230, 160)),
        acc,
        rst,
        info.mem_used_gib,
        info.mem_total_gib,
        info.mem_pct,
        progress_bar(info.mem_pct, bar_w)
    ));
    info_lines.push(format!(
        "{}{}Mem Free  {}{:.2} GiB available",
        ic.render("󰾆", "AVL", (80, 220, 185)),
        acc,
        rst,
        info.mem_avail_gib
    ));

    if info.swap_total_gib > 0.01 {
        info_lines.push(format!(
            "{}{}Swap      {}{:.2} / {:.2} GiB ({:.0}%) {}",
            ic.render("󰓡", "SWP", (100, 210, 255)),
            acc,
            rst,
            info.swap_used_gib,
            info.swap_total_gib,
            info.swap_pct,
            progress_bar(info.swap_pct, bar_w)
        ));
    }

    let disk_tag = if info.disk.fs_type.is_empty() {
        format!("[{}]", info.disk.mount)
    } else {
        format!("[{} {}]", info.disk.mount, info.disk.fs_type)
    };
    info_lines.push(format!(
        "{}{}Disk      {}{:.1} / {:.1} GiB ({:.0}%) {} {}",
        ic.render("󰋊", "DSK", (255, 140, 80)),
        acc,
        rst,
        info.disk.used_gib,
        info.disk.total_gib,
        info.disk.pct,
        disk_tag,
        progress_bar(info.disk.pct, bar_w)
    ));
    if info.disk.total_drives > 1 {
        info_lines.push(format!(
            "{}{}Storage   {}{} drives ({:.1} GiB total)",
            ic.render("󰋊", "STR", (235, 165, 100)),
            acc,
            rst,
            info.disk.total_drives,
            info.disk.combined_total_gib
        ));
    }
    if let Some(ref bat) = info.battery {
        info_lines.push(format!(
            "{}{}Battery   {}{}",
            ic.render("󰁹", "BAT", (120, 240, 140)),
            acc,
            rst,
            bat
        ));
    }
    if let Some(ref loc) = info.locale {
        info_lines.push(format!(
            "{}{}Locale    {}{}",
            ic.render("󰗊", "LOC", (165, 195, 255)),
            acc,
            rst,
            loc
        ));
    }
    if let Some(ref tz) = info.timezone {
        info_lines.push(format!(
            "{}{}Timezone  {}{}",
            ic.render("󰥔", "TZ ", (180, 185, 225)),
            acc,
            rst,
            tz
        ));
    }
    info_lines.push(format!(
        "{}{}Local IP  {}{}",
        ic.render("󰩟", "IP ", (255, 175, 95)),
        acc,
        rst,
        local_ip
    ));
    info_lines.push(String::new());
    info_lines.push(palette);

    let logo_w = logo.iter().map(|l| visible_width(l)).max().unwrap_or(0);
    let total_rows = logo.len().max(info_lines.len());
    let logo_top_pad = total_rows.saturating_sub(logo.len()) / 2;

    (0..total_rows)
        .map(|i| {
            let left = i
                .checked_sub(logo_top_pad)
                .and_then(|li| logo.get(li))
                .map_or_else(
                    || " ".repeat(logo_w),
                    |l| {
                        format!(
                            "{}{}",
                            l,
                            " ".repeat(logo_w.saturating_sub(visible_width(l)))
                        )
                    },
                );
            format!(
                "  {}{}{}",
                left,
                gap,
                info_lines.get(i).map_or("", String::as_str)
            )
        })
        .collect()
}

fn draw_fullscreen(
    stdout: &mut io::Stdout,
    lines: &[String],
    live: bool,
    video: bool,
    zoom: i32,
    full_clear: bool,
) -> io::Result<()> {
    let (cols, rows) = terminal::size()?;
    let (cols, rows) = (cols as usize, rows as usize);
    let max_w = lines.iter().map(|l| visible_width(l)).max().unwrap_or(0);
    let top_pad = rows.saturating_sub(lines.len() + 2) / 2;
    let left_pad = cols.saturating_sub(max_w) / 2;

    write!(stdout, "\x1b[?2026h")?;
    if full_clear {
        queue!(stdout, Clear(ClearType::All))?;
    }

    if zoom >= 1 && left_pad >= 2 && top_pad >= 1 {
        let box_w = (max_w + zoom.min(4) as usize * 2).min(cols.saturating_sub(2));
        let (bx, by) = (
            cols.saturating_sub(box_w + 2) / 2,
            top_pad.saturating_sub(1),
        );
        let bc = "\x1b[38;2;0;220;200m";

        queue!(stdout, MoveTo(bx as u16, by as u16))?;
        write!(stdout, "{}╭{}╮\x1b[0m", bc, "─".repeat(box_w))?;
        for r in 0..lines.len() {
            let y = by + 1 + r;
            if y < rows.saturating_sub(1) {
                queue!(stdout, MoveTo(bx as u16, y as u16))?;
                write!(stdout, "{}│\x1b[0m", bc)?;
                queue!(stdout, MoveTo((bx + box_w + 1) as u16, y as u16))?;
                write!(stdout, "{}│\x1b[0m", bc)?;
            }
        }
        let bot_y = by + 1 + lines.len();
        if bot_y < rows.saturating_sub(1) {
            queue!(stdout, MoveTo(bx as u16, bot_y as u16))?;
            write!(stdout, "{}╰{}╯\x1b[0m", bc, "─".repeat(box_w))?;
        }
    }

    for (idx, line) in lines.iter().enumerate() {
        let y = top_pad + idx;
        if y < rows.saturating_sub(1) {
            queue!(stdout, MoveTo(left_pad as u16, y as u16))?;
            if zoom >= 1 {
                let pad = max_w.saturating_sub(visible_width(line));
                write!(stdout, "{}{}", line, " ".repeat(pad))?;
            } else {
                write!(stdout, "{}\x1b[K", line)?;
            }
        }
    }

    let mode = if live { "LIVE" } else { "FULLSCREEN" };
    let privacy_tag = if video { " • PRIVACY" } else { "" };
    let footer = format!(
        " ULTRAFETCH {}{} • Zoom {:+} • [Ctrl+↑/↓] Resize • [Ctrl+0] Reset • [q/Esc] Exit ",
        mode, privacy_tag, zoom
    );
    let footer_x = cols.saturating_sub(visible_width(&footer)) / 2;
    queue!(
        stdout,
        MoveTo(footer_x as u16, rows.saturating_sub(1) as u16)
    )?;
    write!(stdout, "\x1b[38;2;120;130;150m{}\x1b[0m\x1b[?2026l", footer)?;
    stdout.flush()
}

fn run_fullscreen(
    sys: &mut System,
    info: &mut SysInfo,
    ic: &IconEngine,
    logo: &[String],
    live: bool,
    video: bool,
) -> io::Result<()> {
    let mut stdout = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, Hide)?;

    let res = (|| -> io::Result<()> {
        let mut zoom = 0i32;
        let mut frame = build_frame(info, ic, logo, zoom, video);
        let mut prev_max_w = frame.iter().map(|l| visible_width(l)).max().unwrap_or(0);
        draw_fullscreen(&mut stdout, &frame, live, video, zoom, true)?;

        let refresh_interval = Duration::from_secs(1);
        let mut last_refresh = Instant::now();

        loop {
            let timeout = if live {
                refresh_interval.saturating_sub(last_refresh.elapsed())
            } else {
                Duration::from_millis(250)
            };

            if event::poll(timeout)? {
                match event::read()? {
                    Event::Key(k) if k.kind == KeyEventKind::Press => match k.code {
                        KeyCode::Up if k.modifiers.contains(KeyModifiers::CONTROL) => {
                            zoom = (zoom + 1).min(5);
                            frame = build_frame(info, ic, logo, zoom, video);
                            prev_max_w = frame.iter().map(|l| visible_width(l)).max().unwrap_or(0);
                            draw_fullscreen(&mut stdout, &frame, live, video, zoom, true)?;
                        }
                        KeyCode::Down if k.modifiers.contains(KeyModifiers::CONTROL) => {
                            zoom = (zoom - 1).max(-2);
                            frame = build_frame(info, ic, logo, zoom, video);
                            prev_max_w = frame.iter().map(|l| visible_width(l)).max().unwrap_or(0);
                            draw_fullscreen(&mut stdout, &frame, live, video, zoom, true)?;
                        }
                        KeyCode::Char('0') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                            zoom = 0;
                            frame = build_frame(info, ic, logo, zoom, video);
                            prev_max_w = frame.iter().map(|l| visible_width(l)).max().unwrap_or(0);
                            draw_fullscreen(&mut stdout, &frame, live, video, zoom, true)?;
                        }
                        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc | KeyCode::Enter => {
                            break
                        }
                        KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => break,
                        _ => {}
                    },
                    Event::Resize(_, _) => {
                        draw_fullscreen(&mut stdout, &frame, live, video, zoom, true)?
                    }
                    _ => {}
                }
            }

            if live && last_refresh.elapsed() >= refresh_interval {
                info.refresh_live(sys);
                last_refresh = Instant::now();
                frame = build_frame(info, ic, logo, zoom, video);
                let new_max_w = frame.iter().map(|l| visible_width(l)).max().unwrap_or(0);
                let width_changed_while_zoomed = zoom >= 1 && new_max_w != prev_max_w;
                prev_max_w = new_max_w;
                draw_fullscreen(
                    &mut stdout,
                    &frame,
                    live,
                    video,
                    zoom,
                    width_changed_while_zoomed,
                )?;
            }
        }
        Ok(())
    })();

    let _ = execute!(stdout, Show, LeaveAlternateScreen);
    let _ = terminal::disable_raw_mode();
    res
}

fn main() -> io::Result<()> {
    let args = parse_args();
    let mut sys = System::new();
    let measure_cpu = args.live || !args.fast;
    let mut info = SysInfo::collect(&mut sys, measure_cpu);
    let ic = IconEngine::new(args.ascii_icons);
    let logo = get_logo(args.logo_override.as_deref().unwrap_or(&info.distro_id));

    if args.fullscreen {
        run_fullscreen(&mut sys, &mut info, &ic, &logo, args.live, args.video)?;
    } else {
        println!();
        for line in build_frame(&info, &ic, &logo, 0, args.video) {
            println!("{}", line);
        }
        println!();
    }
    Ok(())
}

