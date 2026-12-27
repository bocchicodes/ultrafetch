fn gradient_logo(lines: &[&str], top_rgb: (u8, u8, u8), bot_rgb: (u8, u8, u8)) -> Vec<String> {
    let total = lines.len().max(2) - 1;
    lines
        .iter()
        .enumerate()
        .map(|(i, line)| {
            let t = i as f32 / total as f32;
            let r = (top_rgb.0 as f32 + (bot_rgb.0 as f32 - top_rgb.0 as f32) * t) as u8;
            let g = (top_rgb.1 as f32 + (bot_rgb.1 as f32 - top_rgb.1 as f32) * t) as u8;
            let b = (top_rgb.2 as f32 + (bot_rgb.2 as f32 - top_rgb.2 as f32) * t) as u8;
            format!("\x1b[1;38;2;{};{};{}m{}\x1b[0m", r, g, b, line)
        })
        .collect()
}

pub fn get_logo(name: &str) -> Vec<String> {
    match name.to_lowercase().as_str() {
        "arch" | "cachyos" | "endeavouros" => gradient_logo(
            &[
                "                   -`                 ",
                "                  .o+`                ",
                "                 `ooo/                ",
                "                `+oooo:               ",
                "               `+oooooo:              ",
                "               -+oooooo+:             ",
                "             `/:-:++oooo+:            ",
                "            `/++++/+++++++:           ",
                "           `/++++++++++++++:          ",
                "          `/+++ooooooooooooo/`        ",
                "         ./ooosssso++osssssso+`       ",
                "        .oossssso-````/ossssss+`      ",
                "       -osssssso.      :ssssssso.     ",
                "      :osssssss/        osssso+++.    ",
                "     /ossssssss/        +ssssooo/-    ",
                "   `/ossssso+/:-        -:/+osssso+-  ",
                "  `+sso+:-`                 `.-/+oso: ",
                " `++:.                           `-/+/",
            ],
            (0, 245, 255),
            (30, 110, 255),
        ),
        "ubuntu" | "pop" => gradient_logo(
            &[
                "            .-/+oossssoo+/-.          ",
                "        `:+ssssssssssssssssss+:`      ",
                "      -+ssssssssssssssssssyyssss+-    ",
                "    .ossssssssssssssssssdMMMNysssso.  ",
                "   /ssssssssssshdmmNNmmyNMMMMhssssss/ ",
                "  +ssssssssshmydMMMMMMMNddddyssssssss+",
                " /sssssssshNMMMyhhyyyyhmNMMMNhssssssss/",
                ".ssssssssdMMMNhsssssssssshNMMMdsssssss.",
                "+sssshhhyNMMNyssssssssssssyNMMMyssssss+",
                "ossyNMMMNyMMhsssssssssssssshmmmhsssssso",
                "ossyNMMMNyMMhsssssssssssssshmmmhsssssso",
                "+sssshhhyNMMNyssssssssssssyNMMMyssssss+",
                ".ssssssssdMMMNhsssssssssshNMMMdsssssss.",
                " /sssssssshNMMMyhhyyyyhdNMMMNhssssssss/",
                "  +sssssssssdmydMMMMMMMMddddyssssssss+",
                "   /ssssssssssshdmNNNNmyNMMMMhssssss/ ",
                "    .ossssssssssssssssssdMMMNysssso.  ",
                "      -+sssssssssssssssssyyyssss+-    ",
            ],
            (255, 130, 40),
            (210, 35, 90),
        ),
        "fedora" => gradient_logo(
            &[
                "             .',;::::;,'.             ",
                "         .';:cccccccccccc:;,.         ",
                "      .;cccccccccccccccccccccc;.      ",
                "    .:cccccccccccccccccccccccccc:.    ",
                "  .;ccccccccccccc;.:dddl:.;ccccccc;.  ",
                " .:ccccccccccccc;OWMKOOXMWd;ccccccc:. ",
                ".:ccccccccccccc;KMMc;cc;xMMc;ccccccc:.",
                ",cccccccccccccc;MMM.;cc;;WW:;cccccccc,",
                ":cccccccccccccc;MMM.;cccccccccccccccc:",
                ":ccccccc;oxOOOo;MMM0OOk.;cccccccccccc:",
                "cccccc;0MMKxdd:;MMMkddc.;cccccccccccc;",
                "ccccc;XM0';cccc;MMM.;cccccccccccccccc'",
                "ccccc;MMo;ccccc;MMW.;ccccccccccccccc; ",
                "ccccc;0MNc.ccc.xMMd;ccccccccccccccc;  ",
                "cccccc;dNMWXXXWM0:;cccccccccccccc:,   ",
                "cccccccc;.:odl:.;cccccccccccccc:,.    ",
                ":cccccccccccccccccccccccccccc:'.      ",
                ".:cccccccccccccccccccccc:;,..         ",
            ],
            (90, 175, 255),
            (40, 75, 210),
        ),
        "macos" => gradient_logo(
            &[
                "                    'c.               ",
                "                 ,xNMM.               ",
                "               .OMMMMo                ",
                "               OMMM0,                 ",
                "     .;loddo:' loolloddol;.           ",
                "   cKMMMMMMMMMMNWMMMMMMMMMM0:         ",
                " .KMMMMMMMMMMMMMMMMMMMMMMMWd.         ",
                " XMMMMMMMMMMMMMMMMMMMMMMMX.           ",
                ";MMMMMMMMMMMMMMMMMMMMMMMM:            ",
                ":MMMMMMMMMMMMMMMMMMMMMMMM:            ",
                ".MMMMMMMMMMMMMMMMMMMMMMMMX.           ",
                " kMMMMMMMMMMMMMMMMMMMMMMMMWd.         ",
                " .XMMMMMMMMMMMMMMMMMMMMMMMMMMk        ",
                "  .XMMMMMMMMMMMMMMMMMMMMMMMMK.        ",
                "    kMMMMMMMMMMMMMMMMMMMMMMd          ",
                "     ;KMMMMMMMWXXWMMMMMMMk.           ",
                "       .cooc,.    .,coo:.             ",
            ],
            (255, 110, 199),
            (115, 210, 255),
        ),
        "windows" => gradient_logo(
            &[
                "████████████████  ████████████████",
                "████████████████  ████████████████",
                "████████████████  ████████████████",
                "████████████████  ████████████████",
                "████████████████  ████████████████",
                "████████████████  ████████████████",
                "                                  ",
                "████████████████  ████████████████",
                "████████████████  ████████████████",
                "████████████████  ████████████████",
                "████████████████  ████████████████",
                "████████████████  ████████████████",
                "████████████████  ████████████████",
            ],
            (0, 215, 255),
            (0, 105, 255),
        ),
        _ => gradient_logo(
            &[
                "  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄  ",
                " █▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀█ ",
                " █  ██╗   ██╗██╗  ████████╗██████╗  █ ",
                " █  ██║   ██║██║  ╚══██╔══╝██╔══██╗ █ ",
                " █  ██║   ██║██║     ██║   ██████╔╝ █ ",
                " █  ██║   ██║██║     ██║   ██╔══██╗ █ ",
                " █  ╚██████╔╝███████╗██║   ██║  ██║ █ ",
                " █   ╚═════╝ ╚══════╝╚═╝   ╚═╝  ╚═╝ █ ",
                " █     [ U L T R A F E T C H ]      █ ",
                " █▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄█ ",
                "  ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀  ",
            ],
            (0, 255, 190),
            (130, 80, 255),
        ),
    }
}

/// Calculates visible terminal columns, ignoring ANSI CSI color codes.
pub fn visible_width(s: &str) -> usize {
    let bytes = s.as_bytes();
    let mut i = 0;
    let mut width = 0;

    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            i += 2;
            while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                i += 1;
            }
            i += 1;
        } else {
            let ch = s[i..].chars().next().unwrap();
            i += ch.len_utf8();
            width += 1;
        }
    }
    width
}
