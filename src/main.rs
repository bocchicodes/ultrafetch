mod icons;
mod logos;
mod sys_probe;

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use icons::IconEngine;
use logos::{get_logo, visible_width};
use std::env;
use std::io::{self, Write};
use std::process::Command;
use std::time::Duration;
use sys_probe::SysInfo;
use sysinfo::System;

struct CliArgs {
    fullscreen: bool,
    live: bool,
    logo_override: Option<String>,
    ascii_icons: bool,
}

fn run_update() {
    println!("Checking GitHub for updates (current: v{})...", env!("CARGO_PKG_VERSION"));

    let status = self_update::backends::github::Update::configure()
        .repo_owner("bocchicodes")
        .repo_name("ultrafetch")
        .bin_name("ultrafetch")
        .show_download_progress(true)
        .current_version(env!("CARGO_PKG_VERSION"))
        .build()
        .and_then(|u| u.update());

    match status {
        Ok(s) if s.updated() => {
            println!("Updated ultrafetch to v{}!", s.version());
        }
        Ok(_) => {
            println!("ultrafetch is already up to date (v{}).", env!("CARGO_PKG_VERSION"));
        }
        Err(e) => {
            eprintln!("Update failed: {}", e);
            eprintln!("You can also download the latest release at:");
            eprintln!("  https://github.com/bocchicodes/ultrafetch/releases/latest");
        }
    }
}

    println!("Updating ultrafetch from GitHub via Cargo...");
    let status = Command::new("cargo")
        .args([
            "install",
            "--git",
            "https://github.com/bocchicodes/ultrafetch.git",
            "--force",
        ])
        .status();

    match status {
        Ok(s) if s.success() => println!("ultrafetch updated successfully!"),
        Ok(_) => eprintln!("Update failed. Check the output above for details."),
        Err(e) => eprintln!("Could not run cargo ({}).", e),
    }
}

fn parse_args() -> CliArgs {
    let mut args = CliArgs {
        fullscreen: false,
        live: false,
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
            "--ascii-icons" => args.ascii_icons = true,
            "--logo" => args.logo_override = it.next(),
            "--update" => {
                run_update();
                std::process::exit(0);
            }
            "-h" | "--help" => {
                println!(
                    "ultrafetch v1.0.0\n\nUSAGE:\n  ultrafetch [OPTIONS]\n\nOPTIONS:\n  -f, --fullscreen    Display centered in fullscreen alternate screen\n  -l, --live          Fullscreen dashboard with 1-second live CPU/RAM refresh\n      --logo <NAME>   Force logo (arch, ubuntu, debian, fedora, linuxmint, manjaro, nixos, opensuse, kali, alpine, gentoo, freebsd, linux, macos, windows, ultrafetch)\n      --ascii-icons   Use color-coded ASCII badges instead of Nerd Font glyphs\n      --update        Update ultrafetch to the latest version from GitHub\n  -h, --help          Show this help message"
                );
                std::process::exit(0);
            }
            _ => {}
        }
    }
    args
}

fn progress_bar(pct: f64, width: usize) -> String {
    let filled = ((pct / 100.0) * width as f64).round().min(width as f64) as usize;
    let color = if pct > 85.0 {
        "\x1b[38;2;255;75;95m"
    } else if pct > 60.0 {
        "\x1b[38;2;255;200;70m"
    } else {
        "\x1b[38;2;0;240;170m"
    };
    format!(
        "{}{}\x1b[38;2;70;75;90m{}\x1b[0m",
        color,
        "█".repeat(filled),
        "░".repeat(width - filled)
    )
}

fn build_frame(info: &SysInfo, ic: &IconEngine, logo: &[String], zoom: i32) -> Vec<String> {
    let (acc, dim, rst) = ("\x1b[1;38;2;0;235;210m", "\x1b[38;2;130;140;160m", "\x1b[0m");
    let bar_w = (10 + zoom * 3).clamp(6, 28) as usize;
    let gap = " ".repeat((4 + zoom * 2).clamp(2, 16) as usize);
    let sep = "─".repeat(info.user_host.len().max(24) + zoom.max(0) as usize * 3);

    let palette = [
        (255, 85, 115), (255, 160, 70), (255, 225, 85), (0, 240, 170),
        (0, 200, 255), (135, 105, 255), (240, 115, 255),
    ]
    .iter()
    .map(|(r, g, b)| format!("\x1b[38;2;{};{};{}m███\x1b[0m", r, g, b))
    .collect::<Vec<_>>()
    .join(" ");

    let info_lines = vec![
        format!("\x1b[1;38;2;0;255;200m{}\x1b[0m", info.user_host),
        format!("{}{}{}", dim, sep, rst),
        format!("{}{}OS{}       {}", ic.os_icon(&info.distro_id), acc, rst, info.os_name),
        format!("{}{}Kernel{}   {}", ic.render("", "KRN", (160, 175, 255)), acc, rst, info.kernel),
        format!("{}{}Uptime{}   {}", ic.render("󰅐", "UP ", (255, 210, 90)), acc, rst, info.uptime),
        format!("{}{}Shell{}    {}", ic.shell_icon(&info.shell), acc, rst, info.shell),
        format!("{}{}Term{}     {}", ic.terminal_icon(&info.terminal), acc, rst, info.terminal),
        format!("{}{}DE/WM{}    {}", ic.render("", "DE ", (210, 130, 255)), acc, rst, info.de_wm),
        format!("{}{}CPU{}      {} ({}t) [{:.1}%]", ic.cpu_icon(&info.cpu_brand), acc, rst, info.cpu_brand, info.cpu_cores, info.cpu_usage),
        format!("{}{}GPU{}      {}", ic.gpu_icon(&info.gpu), acc, rst, info.gpu),
        format!("{}{}Memory{}   {:.2} / {:.2} GiB ({:.0}%) {}", ic.render("", "RAM", (0, 230, 160)), acc, rst, info.mem_used_gib, info.mem_total_gib, info.mem_pct, progress_bar(info.mem_pct, bar_w)),
        format!("{}{}Disk{}     {:.1} / {:.1} GiB ({:.0}%) {}", ic.render("󰋊", "DSK", (255, 140, 80)), acc, rst, info.disk_used_gib, info.disk_total_gib, info.disk_pct, progress_bar(info.disk_pct, bar_w)),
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

fn draw_fullscreen(stdout: &mut io::Stdout, lines: &[String], live: bool, zoom: i32) -> io::Result<()> {
    let (cols, rows) = terminal::size()?;
    let (cols, rows) = (cols as usize, rows as usize);
    let max_w = lines.iter().map(|l| visible_width(l)).max().unwrap_or(0);
    let top_pad = rows.saturating_sub(lines.len() + 2) / 2;
    let left_pad = cols.saturating_sub(max_w) / 2;

    execute!(stdout, Clear(ClearType::All))?;

    if zoom >= 1 && left_pad >= 2 && top_pad >= 1 {
        let box_w = (max_w + zoom.min(4) as usize * 2).min(cols.saturating_sub(2));
        let (bx, by) = (cols.saturating_sub(box_w + 2) / 2, top_pad.saturating_sub(1));
        let bc = "\x1b[38;2;0;220;200m";

        execute!(stdout, MoveTo(bx as u16, by as u16))?;
        write!(stdout, "{}╭{}╮\x1b[0m", bc, "─".repeat(box_w))?;
        for r in 0..lines.len() {
            let y = by + 1 + r;
            if y < rows.saturating_sub(1) {
                execute!(stdout, MoveTo(bx as u16, y as u16))?;
                write!(stdout, "{}│\x1b[0m", bc)?;
                execute!(stdout, MoveTo((bx + box_w + 1) as u16, y as u16))?;
                write!(stdout, "{}│\x1b[0m", bc)?;
            }
        }
        let bot_y = by + 1 + lines.len();
        if bot_y < rows.saturating_sub(1) {
            execute!(stdout, MoveTo(bx as u16, bot_y as u16))?;
            write!(stdout, "{}╰{}╯\x1b[0m", bc, "─".repeat(box_w))?;
        }
    }

    for (idx, line) in lines.iter().enumerate() {
        let y = top_pad + idx;
        if y < rows.saturating_sub(1) {
            execute!(stdout, MoveTo(left_pad as u16, y as u16))?;
            write!(stdout, "{}", line)?;
        }
    }

    let mode = if live { "LIVE" } else { "FULLSCREEN" };
    let footer = format!(" ULTRAFETCH {} • Zoom {:+} • [Ctrl+↑/↓] Resize • [Ctrl+0] Reset • [q/Esc] Exit ", mode, zoom);
    execute!(stdout, MoveTo((cols.saturating_sub(footer.len()) / 2) as u16, rows.saturating_sub(1) as u16))?;
    write!(stdout, "\x1b[38;2;120;130;150m{}\x1b[0m", footer)?;
    stdout.flush()
}

fn run_fullscreen(sys: &mut System, info: &mut SysInfo, ic: &IconEngine, logo: &[String], live: bool) -> io::Result<()> {
    let mut stdout = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, Hide)?;

    let res = (|| -> io::Result<()> {
        let mut zoom = 0i32;
        let mut frame = build_frame(info, ic, logo, zoom);
        draw_fullscreen(&mut stdout, &frame, live, zoom)?;

        loop {
            let timeout = Duration::from_millis(if live { 1000 } else { 250 });
            if event::poll(timeout)? {
                match event::read()? {
                    Event::Key(k) if k.kind == KeyEventKind::Press => match k.code {
                        KeyCode::Up if k.modifiers.contains(KeyModifiers::CONTROL) => {
                            zoom = (zoom + 1).min(5);
                            frame = build_frame(info, ic, logo, zoom);
                            draw_fullscreen(&mut stdout, &frame, live, zoom)?;
                        }
                        KeyCode::Down if k.modifiers.contains(KeyModifiers::CONTROL) => {
                            zoom = (zoom - 1).max(-2);
                            frame = build_frame(info, ic, logo, zoom);
                            draw_fullscreen(&mut stdout, &frame, live, zoom)?;
                        }
                        KeyCode::Char('0') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                            zoom = 0;
                            frame = build_frame(info, ic, logo, zoom);
                            draw_fullscreen(&mut stdout, &frame, live, zoom)?;
                        }
                        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc | KeyCode::Enter => break,
                        KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => break,
                        _ => {}
                    },
                    Event::Resize(_, _) => draw_fullscreen(&mut stdout, &frame, live, zoom)?,
                    _ => {}
                }
            } else if live {
                info.refresh_live(sys);
                frame = build_frame(info, ic, logo, zoom);
                draw_fullscreen(&mut stdout, &frame, live, zoom)?;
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
    let mut info = SysInfo::collect(&mut sys);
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
