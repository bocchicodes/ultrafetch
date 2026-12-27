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
use std::time::Duration;
use sys_probe::SysInfo;
use sysinfo::System;

struct CliArgs {
    fullscreen: bool,
    live: bool,
    logo_override: Option<String>,
    ascii_icons: bool,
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
            "--logo" => {
                if let Some(val) = it.next() {
                    args.logo_override = Some(val);
                }
            }
            "-h" | "--help" => {
                println!(
                    "ultrafetch v1.0.0\n\nUSAGE:\n  ultrafetch [OPTIONS]\n\nOPTIONS:\n  -f, --fullscreen    Display centered in fullscreen alternate screen\n  -l, --live          Fullscreen dashboard with 1-second live CPU/RAM refresh\n      --logo <NAME>   Force logo (ultrafetch, arch, ubuntu, fedora, macos, windows)\n      --ascii-icons   Use color-coded ASCII badges instead of Nerd Font glyphs\n  -h, --help          Show this help message"
                );
                std::process::exit(0);
            }
            _ => {}
        }
    }
    args
}

fn progress_bar(pct: f64, width: usize) -> String {
    let filled = ((pct / 100.0) * width as f64).round() as usize;
    let filled = filled.min(width);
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

fn build_frame(info: &SysInfo, icon_engine: &IconEngine, logo_lines: &[String]) -> Vec<String> {
    let accent = "\x1b[1;38;2;0;235;210m";
    let dim = "\x1b[38;2;130;140;160m";
    let reset = "\x1b[0m";

    let os_ic = icon_engine.os_icon(&info.distro_id);
    let kern_ic = icon_engine.render("", "KRN", (160, 175, 255));
    let up_ic = icon_engine.render("󰅐", "UP ", (255, 210, 90));
    let sh_ic = icon_engine.shell_icon(&info.shell);
    let term_ic = icon_engine.terminal_icon(&info.terminal);
    let de_ic = icon_engine.render("", "DE ", (210, 130, 255));
    let cpu_ic = icon_engine.cpu_icon(&info.cpu_brand);
    let gpu_ic = icon_engine.gpu_icon(&info.gpu);
    let mem_ic = icon_engine.render("", "RAM", (0, 230, 160));
    let disk_ic = icon_engine.render("󰋊", "DSK", (255, 140, 80));

    let sep = "─".repeat(info.user_host.len().max(24));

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

    let info_lines = vec![
        format!("\x1b[1;38;2;0;255;200m{}\x1b[0m", info.user_host),
        format!("{}{}{}", dim, sep, reset),
        format!("{}{}OS{}       {}", os_ic, accent, reset, info.os_name),
        format!("{}{}Kernel{}   {}", kern_ic, accent, reset, info.kernel),
        format!("{}{}Uptime{}   {}", up_ic, accent, reset, info.uptime),
        format!("{}{}Shell{}    {}", sh_ic, accent, reset, info.shell),
        format!("{}{}Term{}     {}", term_ic, accent, reset, info.terminal),
        format!("{}{}DE/WM{}    {}", de_ic, accent, reset, info.de_wm),
        format!(
            "{}{}CPU{}      {} ({}t) [{:.1}%]",
            cpu_ic, accent, reset, info.cpu_brand, info.cpu_cores, info.cpu_usage
        ),
        format!("{}{}GPU{}      {}", gpu_ic, accent, reset, info.gpu),
        format!(
            "{}{}Memory{}   {:.2} / {:.2} GiB ({:.0}%) {}",
            mem_ic,
            accent,
            reset,
            info.mem_used_gib,
            info.mem_total_gib,
            info.mem_pct,
            progress_bar(info.mem_pct, 10)
        ),
        format!(
            "{}{}Disk{}     {:.1} / {:.1} GiB ({:.0}%) {}",
            disk_ic,
            accent,
            reset,
            info.disk_used_gib,
            info.disk_total_gib,
            info.disk_pct,
            progress_bar(info.disk_pct, 10)
        ),
        String::new(),
        palette,
    ];

    let logo_width = logo_lines.iter().map(|l| visible_width(l)).max().unwrap_or(0);
    let total_rows = logo_lines.len().max(info_lines.len());
    let mut combined = Vec::with_capacity(total_rows);

    for i in 0..total_rows {
        let left = if i < logo_lines.len() {
            let w = visible_width(&logo_lines[i]);
            format!("{}{}", logo_lines[i], " ".repeat(logo_width.saturating_sub(w)))
        } else {
            " ".repeat(logo_width)
        };
        let right = info_lines.get(i).map(|s| s.as_str()).unwrap_or("");
        combined.push(format!("  {}    {}", left, right));
    }

    combined
}

fn draw_fullscreen(stdout: &mut io::Stdout, lines: &[String], live: bool) -> io::Result<()> {
    let (cols, rows) = terminal::size()?;
    let cols = cols as usize;
    let rows = rows as usize;

    let max_line_width = lines.iter().map(|l| visible_width(l)).max().unwrap_or(0);
    let top_pad = rows.saturating_sub(lines.len() + 2) / 2;
    let left_pad = cols.saturating_sub(max_line_width) / 2;

    execute!(stdout, Clear(ClearType::All))?;
    for (idx, line) in lines.iter().enumerate() {
        let y = (top_pad + idx) as u16;
        if (y as usize) < rows.saturating_sub(1) {
            execute!(stdout, MoveTo(left_pad as u16, y))?;
            write!(stdout, "{}", line)?;
        }
    }

    let footer = if live {
        " ULTRAFETCH LIVE • Press [q] or [Esc] to exit "
    } else {
        " ULTRAFETCH • Press [q], [Enter], or [Esc] to exit "
    };
    let footer_x = cols.saturating_sub(footer.len()) / 2;
    execute!(stdout, MoveTo(footer_x as u16, rows.saturating_sub(1) as u16))?;
    write!(stdout, "\x1b[38;2;120;130;150m{}\x1b[0m", footer)?;
    stdout.flush()
}

fn run_fullscreen(
    sys: &mut System,
    info: &mut SysInfo,
    icon_engine: &IconEngine,
    logo_lines: &[String],
    live: bool,
) -> io::Result<()> {
    let mut stdout = io::stdout();
    terminal::enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen, Hide)?;

    let result = (|| -> io::Result<()> {
        let mut frame = build_frame(info, icon_engine, logo_lines);
        draw_fullscreen(&mut stdout, &frame, live)?;

        loop {
            let timeout = if live {
                Duration::from_millis(1000)
            } else {
                Duration::from_millis(250)
            };

            if event::poll(timeout)? {
                match event::read()? {
                    Event::Key(k) if k.kind == KeyEventKind::Press => match k.code {
                        KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc | KeyCode::Enter => {
                            break;
                        }
                        KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => break,
                        _ => {}
                    },
                    Event::Resize(_, _) => {
                        draw_fullscreen(&mut stdout, &frame, live)?;
                    }
                    _ => {}
                }
            } else if live {
                info.refresh_live(sys);
                frame = build_frame(info, icon_engine, logo_lines);
                draw_fullscreen(&mut stdout, &frame, live)?;
            }
        }
        Ok(())
    })();

    let _ = execute!(stdout, Show, LeaveAlternateScreen);
    let _ = terminal::disable_raw_mode();
    result
}

fn main() -> io::Result<()> {
    let args = parse_args();
    let mut sys = System::new_all();
    let mut info = SysInfo::collect(&mut sys);
    let icon_engine = IconEngine::new(args.ascii_icons);

    let logo_key = args.logo_override.as_deref().unwrap_or(&info.distro_id);
    let logo_lines = get_logo(logo_key);

    if args.fullscreen {
        run_fullscreen(&mut sys, &mut info, &icon_engine, &logo_lines, args.live)?;
    } else {
        let frame = build_frame(&info, &icon_engine, &logo_lines);
        println!();
        for line in frame {
            println!("{}", line);
        }
        println!();
    }

    Ok(())
}
