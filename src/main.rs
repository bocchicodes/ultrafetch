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
                eprintln!("  • Debian / Ubuntu:  sudo apt install ./ultrafetch_<version>_amd64.deb");
                eprintln!("  • Fedora / RHEL:    sudo dnf install ./ultrafetch-<version>-1.x86_64.rpm");
            }
            eprintln!("Manual downloads: https://github.com/bocchicodes/ultrafetch/releases/latest");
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
  -f, --fullscreen    Display centered in fullscreen alternate screen\n  \
  -l, --live          Fullscreen dashboard with 1-second live CPU/RAM refresh\n      \
      --fast          Skip the ~200ms CPU usage sample for instant one-shot startup\n      \
      --logo <NAME>   Force OS logo ({logos})\n      \
      --ascii-icons   Use color-coded ASCII badges instead of Nerd Font glyphs\n      \
      --update        Check GitHub Releases and self-update to the latest version\n  \
  -v, --version       Print version information\n  \
  -h, --help          Show this help message",
        ver = env!("CARGO_PKG_VERSION"),
        logos = SUPPORTED_LOGOS.join(", ")
    );
}

fn parse_args() -> CliArgs {
    let mut args = CliArgs {
        fullscreen: false,
        live: false,
        fast: false,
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
            "--fast" => args.fast = true,
            "--ascii-icons" => args.ascii_icons = true,
            "--logo" => match it.next() {
                Some(name) if !name.starts_with('-') => args.logo_override = Some(name),
                _ => {
                    eprintln!("Error: --logo requires a logo name. Run 'ultrafetch --help' for options.");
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
                eprintln!("Unknown option: {}\nRun 'ultrafetch --help' for usage.", unknown);
                std::process::exit(2);
            }
        }
    }
    args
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

fn build_frame(info: &SysInfo, ic: &IconEngine, logo: &[String], zoom: i32) -> Vec<String> {
    let (acc, dim, rst) = ("\x1b[1;38;2;0;235;210m", "\x1b[38;2;130;140;160m", "\x1b[0m");
    let bar_w = (10 + zoom * 3).clamp(6, 28) as usize;
    let gap = " ".repeat((4 + zoom * 2).clamp(2, 16) as usize);
    let sep_len = info.user_host.chars().count().max(24) + zoom.max(0) as usize * 3;
    let sep = "─".repeat(sep_len);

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

    let cpu_str = match info.cpu_usage {
        Some(pct) => format!("{} ({}t) [{:.1}%]", info.cpu_brand, info.cpu_cores, pct),
        None => format!("{} ({}t)", info.cpu_brand, info.cpu_cores),
    };

    let info_lines = vec![
        format!("\x1b[1;38;2;0;255;200m{}\x1b[0m", info.user_host),
        format!("{}{}{}", dim, sep, rst),
        format!("{}{}OS{}       {}", ic.os_icon(&info.distro_id), acc, rst, info.os_name),
        format!("{}{}Kernel{}   {}", ic.render("", "KRN", (160, 175, 255)), acc, rst, info.kernel),
        format!("{}{}Uptime{}   {}", ic.render("󰅐", "UP ", (255, 210, 90)), acc, rst, info.uptime),
        format!("{}{}Shell{}    {}", ic.shell_icon(&info.shell), acc, rst, info.shell),
        format!("{}{}Term{}     {}", ic.terminal_icon(&info.terminal), acc, rst, info.terminal),
        format!("{}{}DE/WM{}    {}", ic.render("", "DE ", (210, 130, 255)), acc, rst, info.de_wm),
        format!("{}{}CPU{}      {}", ic.cpu_icon(&info.cpu_brand), acc, rst, cpu_str),
        format!("{}{}GPU{}      {}", ic.gpu_icon(&info.gpu), acc, rst, info.gpu),
        format!(
            "{}{}Memory{}   {:.2} / {:.2} GiB ({:.0}%) {}",
            ic.render("", "RAM", (0, 230, 160)),
            acc,
            rst,
            info.mem_used_gib,
            info.mem_total_gib,
            info.mem_pct,
            progress_bar(info.mem_pct, bar_w)
        ),
        format!(
            "{}{}Disk{}     {:.1} / {:.1} GiB ({:.0}%) {}",
            ic.render("󰋊", "DSK", (255, 140, 80)),
            acc,
            rst,
            info.disk_used_gib,
            info.disk_total_gib,
            info.disk_pct,
            progress_bar(info.disk_pct, bar_w)
        ),
        String::new(),
        palette,
    ];

    let logo_w = logo.iter().map(|l| visible_width(l)).max().unwrap_or(0);
    (0..logo.len().max(info_lines.len()))
        .map(|i| {
            let left = logo.get(i).map_or_else(
                || " ".repeat(logo_w),
                |l| format!("{}{}", l, " ".repeat(logo_w.saturating_sub(visible_width(l)))),
            );
            format!("  {}{}{}", left, gap, info_lines.get(i).map_or("", String::as_str))
        })
        .collect()
}

fn draw_fullscreen(
    stdout: &mut io::Stdout,
    lines: &[String],
    live: bool,
    zoom: i32,
    full_clear: bool,
) -> io::Result<()> {
    let (cols, rows) = terminal::size()?;
    let (cols, rows) = (cols as usize, rows as usize);
    let max_w = lines.iter().map(|l| visible_width(l)).max().unwrap_or(0);
    let top_pad = rows.saturating_sub(lines.len() + 2) / 2;
    let left_pad = cols.saturating_sub(max_w) / 2;

    // Begin synchronized update to prevent partial-frame tearing
    write!(stdout, "\x1b[?2026h")?;

    if full_clear {
        queue!(stdout, Clear(ClearType::All))?;
    }

    if zoom >= 1 && left_pad >= 2 && top_pad >= 1 {
        let box_w = (max_w + zoom.min(4) as usize * 2).min(cols.saturating_sub(2));
        let (bx, by) = (cols.saturating_sub(box_w + 2) / 2, top_pad.saturating_sub(1));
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
                write!(stdout, "{}", line)?;
            } else {
                // Erase trailing leftover characters if a value gets shorter
                write!(stdout, "{}\x1b[K", line)?;
            }
        }
    }

    let mode = if live { "LIVE" } else { "FULLSCREEN" };
    let footer = format!(
        " ULTRAFETCH {} • Zoom {:+} • [Ctrl+↑/↓] Resize • [Ctrl+0] Reset • [q/Esc] Exit ",
        mode, zoom
    );
    let footer_x = cols.saturating_sub(visible_width(&footer)) / 2;
    queue!(stdout, MoveTo(footer_x as u16, rows.saturating_sub(1) as u16))?;
    write!(stdout, "\x1b[38;2;120;130;150m{}\x1b[0m\x1b[?2026l", footer)?;
    stdout.flush()
}

fn run_fullscreen(
    sys: &mut System,
    info: &mut SysInfo,
    ic: &IconEngine,
    logo: &[String],
    live: bool,
) -> io::Result<()> {
    let mut stdout = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, Hide)?;

    let res = (|| -> io::Result<()> {
        let mut zoom = 0i32;
        let mut frame = build_frame(info, ic, logo, zoom);
        draw_fullscreen(&mut stdout, &frame, live, zoom, true)?;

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
                            frame = build_frame(info, ic, logo, zoom);
                            draw_fullscreen(&mut stdout, &frame, live, zoom, true)?;
                        }
                        KeyCode::Down if k.modifiers.contains(KeyModifiers::CONTROL) => {
                            zoom = (zoom - 1).max(-2);
                            frame = build_frame(info, ic, logo, zoom);
                            draw_fullscreen(&mut stdout, &frame, live, zoom, true)?;
                        }
                        KeyCode::Char('0') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                            zoom = 0;
                            frame = build_frame(info, ic, logo, zoom);
                            draw_fullscreen(&mut stdout, &frame, live, zoom, true)?;
                        }
                        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc | KeyCode::Enter => {
                            break
                        }
                        KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => break,
                        _ => {}
                    },
                    Event::Resize(_, _) => draw_fullscreen(&mut stdout, &frame, live, zoom, true)?,
                    _ => {}
                }
            }

            if live && last_refresh.elapsed() >= refresh_interval {
                info.refresh_live(sys);
                last_refresh = Instant::now();
                frame = build_frame(info, ic, logo, zoom);
                draw_fullscreen(&mut stdout, &frame, live, zoom, false)?;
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
        run_fullscreen(&mut sys, &mut info, &ic, &logo, args.live)?;
    } else {
        println!();
        for line in build_frame(&info, &ic, &logo, 0) {
            println!("{}", line);
        }
        println!();
    }
    Ok(())
}
