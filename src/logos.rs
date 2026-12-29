use std::fmt::Write;

type Rgb = (u8, u8, u8);

pub const SUPPORTED_LOGOS: &[&str] = &[
    "windows",
    "macos",
    "arch",
    "ubuntu",
    "fedora",
    "debian",
    "mint",
    "manjaro",
    "pop",
    "nixos",
    "endeavouros",
    "opensuse",
    "kali",
    "gentoo",
    "alpine",
    "void",
    "freebsd",
    "linux",
];

pub fn visible_width(s: &str) -> usize {
    let mut width = 0usize;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for seq_c in chars.by_ref() {
                    if ('@'..='~').contains(&seq_c) {
                        break;
                    }
                }
            }
        } else {
            width += 1;
        }
    }
    width
}

pub fn get_logo(distro: &str) -> Vec<String> {
    match distro.trim().to_lowercase().as_str() {
        "windows" | "win" | "win10" | "win11" | "msys" | "cygwin" => windows_logo(),
        "macos" | "darwin" | "apple" | "osx" => macos_logo(),
        "arch" | "archlinux" | "arch-linux" | "artix" | "garuda" | "cachyos" | "archcraft" => {
            arch_logo()
        }
        "ubuntu" | "kubuntu" | "xubuntu" | "lubuntu" | "ubuntu-budgie" | "zorin" | "elementary" => {
            ubuntu_logo()
        }
        "fedora" | "nobara" | "bazzite" | "silverblue" | "kinoite" | "rhel" | "centos"
        | "rocky" | "almalinux" => fedora_logo(),
        "debian" | "raspbian" | "mx" | "antix" | "devuan" => debian_logo(),
        "mint" | "linuxmint" | "linux-mint" => mint_logo(),
        "manjaro" => manjaro_logo(),
        "pop" | "popos" | "pop_os" | "pop-os" => pop_logo(),
        "nixos" | "nix" => nixos_logo(),
        "endeavouros" | "endeavour" | "eos" => endeavouros_logo(),
        s if s.starts_with("opensuse") || s == "suse" || s == "sled" || s == "sles" => {
            opensuse_logo()
        }
        "kali" | "kali-linux" => kali_logo(),
        "gentoo" | "funtoo" => gentoo_logo(),
        "alpine" | "postmarketos" => alpine_logo(),
        "void" | "voidlinux" => void_logo(),
        "freebsd" | "openbsd" | "netbsd" | "dragonfly" | "bsd" => freebsd_logo(),
        _ => linux_logo(),
    }
}

fn lerp_u8(a: u8, b: u8, t: f64) -> u8 {
    let v = a as f64 + (b as f64 - a as f64) * t;
    v.round().clamp(0.0, 255.0) as u8
}

fn sample_stops(stops: &[Rgb], t: f64) -> Rgb {
    match stops.len() {
        0 => (255, 255, 255),
        1 => stops[0],
        n => {
            let clamped = t.clamp(0.0, 1.0);
            let scaled = clamped * (n - 1) as f64;
            let idx = (scaled.floor() as usize).min(n - 2);
            let frac = scaled - idx as f64;
            let a = stops[idx];
            let b = stops[idx + 1];
            (
                lerp_u8(a.0, b.0, frac),
                lerp_u8(a.1, b.1, frac),
                lerp_u8(a.2, b.2, frac),
            )
        }
    }
}

fn emit_colored_line<I>(items: I) -> String
where
    I: Iterator<Item = (char, Option<Rgb>)>,
{
    let mut out = String::new();
    let mut last_color: Option<Rgb> = None;
    let mut any_colored = false;

    for (ch, color) in items {
        if ch == ' ' {
            out.push(' ');
            continue;
        }
        if let Some(rgb) = color {
            if last_color != Some(rgb) {
                let _ = write!(out, "\x1b[38;2;{};{};{}m", rgb.0, rgb.1, rgb.2);
                last_color = Some(rgb);
                any_colored = true;
            }
        }
        out.push(ch);
    }

    if any_colored {
        out.push_str("\x1b[0m");
    }
    out
}

fn diag_t(x: usize, max_x: usize, y: usize, max_y: usize) -> f64 {
    let xn = if max_x > 0 {
        x as f64 / max_x as f64
    } else {
        0.0
    };
    let yn = if max_y > 0 {
        y as f64 / max_y as f64
    } else {
        0.0
    };
    (xn * 0.42 + yn * 0.58).clamp(0.0, 1.0)
}

fn render_gradient(lines: &[&str], stops: &[Rgb]) -> Vec<String> {
    let max_y = lines.len().saturating_sub(1);
    let max_x = lines
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(1)
        .saturating_sub(1);

    lines
        .iter()
        .enumerate()
        .map(|(y, line)| {
            emit_colored_line(line.chars().enumerate().map(|(x, ch)| {
                let t = diag_t(x, max_x, y, max_y);
                (ch, Some(sample_stops(stops, t)))
            }))
        })
        .collect()
}

fn render_banded(lines: &[&str], row_colors: &[Rgb]) -> Vec<String> {
    let max_x = lines
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(1)
        .saturating_sub(1);

    lines
        .iter()
        .enumerate()
        .map(|(y, line)| {
            let base = row_colors.get(y).copied().unwrap_or((255, 255, 255));
            let highlight = (
                base.0.saturating_add(24),
                base.1.saturating_add(24),
                base.2.saturating_add(24),
            );
            let shade = (
                (base.0 as f64 * 0.84) as u8,
                (base.1 as f64 * 0.84) as u8,
                (base.2 as f64 * 0.84) as u8,
            );
            let stops = [highlight, base, shade];
            emit_colored_line(line.chars().enumerate().map(|(x, ch)| {
                let t = if max_x > 0 {
                    x as f64 / max_x as f64
                } else {
                    0.5
                };
                (ch, Some(sample_stops(&stops, t)))
            }))
        })
        .collect()
}

fn render_char_map(
    lines: &[&str],
    default_stops: &[Rgb],
    overrides: &[(char, &[Rgb])],
) -> Vec<String> {
    let max_y = lines.len().saturating_sub(1);
    let max_x = lines
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(1)
        .saturating_sub(1);

    lines
        .iter()
        .enumerate()
        .map(|(y, line)| {
            emit_colored_line(line.chars().enumerate().map(|(x, ch)| {
                let t = diag_t(x, max_x, y, max_y);
                let stops = overrides
                    .iter()
                    .find(|(k, _)| *k == ch)
                    .map(|(_, s)| *s)
                    .unwrap_or(default_stops);
                (ch, Some(sample_stops(stops, t)))
            }))
        })
        .collect()
}

fn render_masked(lines: &[&str], mask: &[&str], channels: &[(char, &[Rgb])]) -> Vec<String> {
    debug_assert_eq!(lines.len(), mask.len(), "Art and mask line counts differ");

    let max_y = lines.len().saturating_sub(1);
    let max_x = lines
        .iter()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(1)
        .saturating_sub(1);

    lines
        .iter()
        .enumerate()
        .map(|(y, line)| {
            let mask_chars: Vec<char> =
                mask.get(y).map(|m| m.chars().collect()).unwrap_or_default();
            debug_assert_eq!(
                line.chars().count(),
                mask_chars.len(),
                "Art and mask width mismatch on row {}",
                y
            );
            emit_colored_line(line.chars().enumerate().map(|(x, ch)| {
                let t = diag_t(x, max_x, y, max_y);
                let key = mask_chars.get(x).copied().unwrap_or('1');
                let stops = channels
                    .iter()
                    .find(|(k, _)| *k == key)
                    .or_else(|| channels.first())
                    .map(|(_, s)| *s)
                    .unwrap_or(&[(255, 255, 255)]);
                (ch, Some(sample_stops(stops, t)))
            }))
        })
        .collect()
}

fn windows_logo() -> Vec<String> {
    const ART: &[&str] = &[
        "██████████████  ██████████████",
        "██████████████  ██████████████",
        "██████████████  ██████████████",
        "██████████████  ██████████████",
        "██████████████  ██████████████",
        "██████████████  ██████████████",
        "",
        "██████████████  ██████████████",
        "██████████████  ██████████████",
        "██████████████  ██████████████",
        "██████████████  ██████████████",
        "██████████████  ██████████████",
        "██████████████  ██████████████",
    ];
    render_gradient(ART, &[(125, 235, 255), (28, 172, 255), (0, 108, 212)])
}

fn macos_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r"                .:##.",
        r"               :####'",
        r"              :###'",
        r"     .:#####:. .:#####:.",
        r"   .#####################.",
        r"  :#######################'",
        r" :######################:'",
        r" #####################:",
        r" #####################:",
        r" :######################:.",
        r"  :#######################'",
        r"  '#######################'",
        r"   '#####################'",
        r"    '###################'",
        r"      '######':'######'",
        r"        ':::'   ':::'",
    ];
    const GREEN: Rgb = (97, 187, 70);
    const YELLOW: Rgb = (253, 184, 39);
    const ORANGE: Rgb = (245, 130, 31);
    const RED: Rgb = (224, 58, 62);
    const PURPLE: Rgb = (150, 61, 151);
    const BLUE: Rgb = (0, 157, 220);

    const BANDS: &[Rgb] = &[
        GREEN, GREEN, GREEN, GREEN, GREEN, GREEN, YELLOW, YELLOW, ORANGE, ORANGE, RED, RED, PURPLE,
        PURPLE, BLUE, BLUE,
    ];
    render_banded(ART, BANDS)
}

fn arch_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"                 ."#,
        r#"                .o."#,
        r#"               .ooo."#,
        r#"              .ooooo:"#,
        r#"             .+oooooo:"#,
        r#"            ./:-:+oooo:"#,
        r#"           ./++++/+++++:"#,
        r#"          ./++++++++++++:"#,
        r#"         ./++oooooooooooo:"#,
        r#"        ./ooossss+++ssssso:"#,
        r#"       .oossssss/   \ssssso."#,
        r#"      -osssssss:     :ssssso-"#,
        r#"     :osssssss/       \ssssso:"#,
        r#"    /osssssss/         \ssssso\"#,
        r#"  `/ossssso+:-         -:+osssso`"#,
        r#" `+sso+:-`                 `-:+ss`"#,
    ];
    render_gradient(ART, &[(110, 238, 255), (23, 147, 209), (14, 96, 178)])
}

fn ubuntu_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"          .###########."#,
        r#"      .###################."#,
        r#"    .#######################."#,
        r#"   .#########################."#,
        r#"  .###########################."#,
        r#" .#############################."#,
        r#" ###############################"#,
        r#" ###############################"#,
        r#" ###############################"#,
        r#" '#############################'"#,
        r#"  '###########################'"#,
        r#"   '#########################'"#,
        r#"    '#######################'"#,
        r#"      '###################'"#,
        r#"          '###########'"#,
    ];
    const MASK: &[&str] = &[
        r#"          1111111111111"#,
        r#"      111111111111111111111"#,
        r#"    1111111111111111111www111"#,
        r#"   11111111111wwwwww111www1111"#,
        r#"  111111111111111111www11111111"#,
        r#" 111111111www111111111ww11111111"#,
        r#" 111www11ww111111111111ww1111111"#,
        r#" 11wwww11ww111111111111111111111"#,
        r#" 111www11ww111111111111ww1111111"#,
        r#" 111111111www111111111ww11111111"#,
        r#"  111111111111111111www11111111"#,
        r#"   11111111111wwwwww111www1111"#,
        r#"    1111111111111111111www111"#,
        r#"      111111111111111111111"#,
        r#"          1111111111111"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('1', &[(255, 138, 60), (233, 84, 32), (195, 48, 56)]),
            ('w', &[(255, 255, 255)]),
        ],
    )
}

fn fedora_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r"          .#########.",
        r"      .#################.",
        r"    .############@@@@#####.",
        r"  .############@@####@@#####.",
        r" .#############@@####@@######.",
        r".##############@@#############.",
        r".##############@@#############.",
        r".##########@@@@@@@@@@#########.",
        r".##############@@#############.",
        r".########@@@@@#@@#############.",
        r".######@@#####@@@#############.",
        r".######@@######@@#############.",
        r".#######@@####@@############'",
        r"'#########@@@@############'",
        r" '######################'",
    ];
    render_char_map(
        ART,
        &[(95, 180, 238), (60, 110, 180), (35, 62, 118)],
        &[('@', &[(255, 255, 255)])],
    )
}

fn debian_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"        _,met#####gg."#,
        r#"     ,g###############P."#,
        r#"   ,g##P"        """Y##."."#,
        r#"  ,##P'              `###."#,
        r#" ',##P       ,ggs.     `##b:"#,
        r#" `d##'     ,##"'   .    ###"#,
        r#"  ##P      d#'     ,    ##P"#,
        r#"  ##:      ##.   -    ,d##'"#,
        r#"  ##;      Y#b._   _,d#P'"#,
        r#"  Y##.    `.`"Y####P"'"#,
        r#"  `##b      "-.__"#,
        r#"   `Y##b"#,
        r#"    `Y##."#,
        r#"      `##b."#,
        r#"        `"Y#b._"#,
    ];
    render_gradient(ART, &[(255, 85, 130), (215, 10, 83), (150, 0, 50)])
}

fn mint_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"#######################."#,
        r#"##########################."#,
        r#"############################."#,
        r#"##############################"#,
        r#"##############################"#,
        r#"##############################"#,
        r#"##############################"#,
        r#"##############################"#,
        r#"##############################"#,
        r#"##############################"#,
        r#"##############################"#,
        r#" '##########################'"#,
        r#"  '########################'"#,
        r#"    '####################'"#,
    ];
    const MASK: &[&str] = &[
        r#"wwwwwwwwwwwwwwwwwwwwwwww"#,
        r#"wwgggggggggggggggggggggwwww"#,
        r#"wwggggggggggggggggggggggggwww"#,
        r#"wwgggggwwgggggggggggggggggggww"#,
        r#"wwgggggwwgggwwwwggwwwwggggggww"#,
        r#"wwgggggwwggwwgggwwgggwwgggggww"#,
        r#"wwgggggwwggwwgggwwgggwwgggggww"#,
        r#"wwgggggwwggwwgggwwgggwwgggggww"#,
        r#"wwgggggwwggwwgggwwgggwwgggggww"#,
        r#"wwgggggwwgggggggggggggggggggww"#,
        r#"wwggggggwwwwwwwwwwwwwwwgggggww"#,
        r#" wwggggggggggggggggggggggggww"#,
        r#"  wwwggggggggggggggggggggwww"#,
        r#"    wwwwwwwwwwwwwwwwwwwwww"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('g', &[(108, 186, 68), (74, 142, 38), (38, 92, 24)]),
            ('w', &[(232, 242, 236)]),
        ],
    )
}

fn manjaro_logo() -> Vec<String> {
    const ART: &[&str] = &[
        "██████████████████  ████████",
        "██████████████████  ████████",
        "██████████████████  ████████",
        "██████████████████  ████████",
        "████████            ████████",
        "████████  ████████  ████████",
        "████████  ████████  ████████",
        "████████  ████████  ████████",
        "████████  ████████  ████████",
        "████████  ████████  ████████",
        "████████  ████████  ████████",
        "████████  ████████  ████████",
        "████████  ████████  ████████",
        "████████  ████████  ████████",
    ];
    render_gradient(ART, &[(78, 242, 178), (53, 191, 92), (24, 132, 74)])
}

fn pop_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"         .##########."#,
        r#"      .################."#,
        r#"    .####################."#,
        r#"  .########################."#,
        r#" .##########################."#,
        r#" ############################"#,
        r#"##############################"#,
        r#"##############################"#,
        r#"##############################"#,
        r#" ############################"#,
        r#" '##########################'"#,
        r#"  '########################'"#,
        r#"    '####################'"#,
        r#"      '################'"#,
        r#"         '##########'"#,
    ];
    const MASK: &[&str] = &[
        r#"         tttttttttttt"#,
        r#"      tttttttttttttttttt"#,
        r#"    tttttttttttttttttttttt"#,
        r#"  ttttttwwwwwwwttttwwwtttttt"#,
        r#" tttttttwwttttwwtttwwwttttttt"#,
        r#" tttttttwwttttwwtttwwwttttttt"#,
        r#"ttttttttwwwwwwwttttwwwtttttttt"#,
        r#"ttttttttwwtttttttttwwwtttttttt"#,
        r#"ttttttttwwtttttttttttttttttttt"#,
        r#" tttttttwwtttttttttwwwttttttt"#,
        r#" tttttttttttttttttttttttttttt"#,
        r#"  tttttwwwwwwwwwwwwwwwwttttt"#,
        r#"    tttttttttttttttttttttt"#,
        r#"      tttttttttttttttttt"#,
        r#"         tttttttttttt"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('t', &[(66, 172, 188), (44, 132, 148), (24, 86, 104)]),
            ('w', &[(236, 244, 248)]),
        ],
    )
}

fn nixos_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"        \\\    \\\      ///"#,
        r#"         \\\    \\\    ///"#,
        r#"          \\\    \\\  ///"#,
        r#"  =============== \\\///"#,
        r#"   =============== \\//"#,
        r#"         ///        \\\    \\\"#,
        r#"        ///          \\\  ///\\"#,
        r#"       ///            \\\/// \\\"#,
        r#"  \\\ ///\\\            ///"#,
        r#"   \\///  \\\          ///"#,
        r#"    \\\    \\\        ///"#,
        "           //\\\\ ===============",
        "          ///\\\\\\ ===============",
        r#"         ///  \\\    \\\"#,
        r#"        ///    \\\    \\\"#,
        r#"       ///      \\\    \\\"#,
    ];
    const MASK: &[&str] = &[
        r#"        111    222      222"#,
        r#"         111    222    222"#,
        r#"          111    222  222"#,
        r#"  111111111111111 222222"#,
        r#"   111111111111111 2222"#,
        r#"         222        222    111"#,
        r#"        222          222  11111"#,
        r#"       222            222111 111"#,
        r#"  222 222111            111"#,
        r#"   22222  111          111"#,
        r#"    222    111        111"#,
        r#"           1111 222222222222222"#,
        r#"          111111 222222222222222"#,
        r#"         111  111    222"#,
        r#"        111    111    222"#,
        r#"       111      111    222"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('1', &[(140, 205, 245), (104, 178, 232)]),
            ('2', &[(100, 140, 226), (67, 104, 188)]),
        ],
    )
}

fn endeavouros_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"                ./#\."#,
        r#"               ./###\."#,
        r#"              ./#####\."#,
        r#"             ./#######\."#,
        r#"            ./#########\."#,
        r#"           ./###########\."#,
        r#"          ./#############\."#,
        r#"         ./################."#,
        r#"        ./#################:"#,
        r#"      .:###################:"#,
        r#"     .:###################'"#,
        r#"   .:####################/"#,
        r#"  .:###################/'"#,
        r#"    '##################/'"#,
        r#"       '#############:'"#,
    ];
    const MASK: &[&str] = &[
        r#"                22223"#,
        r#"               1222233"#,
        r#"              112222233"#,
        r#"             11222222233"#,
        r#"            1112222222233"#,
        r#"           111222222222233"#,
        r#"          11122222222222233"#,
        r#"         1112222222222222333"#,
        r#"        11122222222222222333"#,
        r#"      1111222222222222222333"#,
        r#"     1111222222222222222333"#,
        r#"   11111222222222222222333"#,
        r#"  11112222222222222223333"#,
        r#"    333333333333333333333"#,
        r#"       3333333333333333"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('1', &[(165, 102, 248), (124, 62, 198)]),
            ('2', &[(255, 122, 132), (238, 72, 106), (202, 48, 94)]),
            ('3', &[(130, 160, 255), (94, 112, 242)]),
        ],
    )
}

fn opensuse_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"           .###########."#,
        r#"       .:#################."#,
        r#"     .######################."#,
        r#"   .##############'    ':#####"#,
        r#"  .#############'  ####  '#####"#,
        r#" .#############'  ##oo##  '####"#,
        r#" .#############'  ##oo##  '####"#,
        r#" .##############'  ####  '####"#,
        r#" .################'    '#####"#,
        r#" .#########################'"#,
        r#" .#################:'"#,
        r#" .###################:.  .:"#,
        r#"  '######################:'"#,
        r#"    '##################'"#,
        r#"       '##########'"#,
    ];
    const MASK: &[&str] = &[
        r#"           ggggggggggggg"#,
        r#"       gggggggggggggggggggg"#,
        r#"     gggggggggggggggggggggggg"#,
        r#"   gggggggggggggggg    ggggggg"#,
        r#"  ggggggggggggggg  wwww  gggggg"#,
        r#" ggggggggggggggg  wwppww  ggggg"#,
        r#" ggggggggggggggg  wwppww  ggggg"#,
        r#" gggggggggggggggg  wwww  ggggg"#,
        r#" gggggggggggggggggg    gggggg"#,
        r#" ggggggggggggggggggggggggggg"#,
        r#" gggggggggggggggggggg"#,
        r#" gggggggggggggggggggggg  gg"#,
        r#"  ggggggggggggggggggggggggg"#,
        r#"    gggggggggggggggggggg"#,
        r#"       gggggggggggg"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('g', &[(104, 186, 62), (68, 148, 42), (28, 108, 76)]),
            ('w', &[(235, 245, 240)]),
            ('p', &[(18, 24, 22)]),
        ],
    )
}

fn kali_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"..,,,;;;::::;;;,,,.."#,
        r#"       `''''''##########;;,."#,
        r#"                `'''#########;,."#,
        r#"           .,;;;,.    `'#########:"#,
        r#"       .:###########:.   `#########'"#,
        r#"     .:###############:.  `######:'"#,
        r#"    .######''   ``'#####:. `####'"#,
        r#"   .#####'         `'#####:..`'"#,
        r#"   #####             `'#########:,"#,
        r#"   #####               `''#######:'"#,
        r#"   '####.             .:####'''"#,
        r#"    '####:.           '###'"#,
        r#"     '#####:.          `#'"#,
        r#"       '######::.."#,
        r#"          `'########::.."#,
        r#"               ``''#####:.."#,
    ];
    render_gradient(ART, &[(120, 225, 255), (54, 123, 240), (24, 65, 190)])
}

fn gentoo_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"        .:::#######:::."#,
        r#"     .:##################:."#,
        r#"   .:########################."#,
        r#"  .##########':::::'##########."#,
        r#" .##########:'       ':########."#,
        r#" '#########:.       .:#########'"#,
        r#"  '#########:.....:'##########'"#,
        r#"    '#######################:'"#,
        r#"      '###################:'"#,
        r#"     .:#################:'"#,
        r#"   .:################:'"#,
        r#"  .###############:'"#,
        r#"  .############:'"#,
        r#"  '#########:'"#,
        r#"   '#####:'"#,
        r#"    '::'"#,
    ];
    const MASK: &[&str] = &[
        r#"        111111111111111"#,
        r#"     1111111111111111111111"#,
        r#"   111111111111111111111111111"#,
        r#"  11111111111hhhhhhh11111111111"#,
        r#" 11111111111hh       hh111111111"#,
        r#" 1111111111hh       hh1111111111"#,
        r#"  1111111111hhhhhhhh11111111111"#,
        r#"    11111111111111111111111111"#,
        r#"      1111111111111111111111"#,
        r#"     111111111111111111111"#,
        r#"   11111111111111111111"#,
        r#"  111111111111111111"#,
        r#"  111111111111111"#,
        r#"  111111111111"#,
        r#"   11111111"#,
        r#"    1111"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('1', &[(168, 152, 232), (112, 92, 198), (68, 56, 118)]),
            ('h', &[(226, 230, 244), (182, 188, 216)]),
        ],
    )
}

fn alpine_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"               ###"#,
        r#"             #######"#,
        r#"           ###########"#,
        r#"         ###############"#,
        r#"       #####/##\##########"#,
        r#"     ######/####\###########"#,
        r#"   #######/##/\##\##/##\######"#,
        r#"  #######/##/  \##\/####\######"#,
        r#"   #####/##/    \####/\##\####"#,
        r#"     ##/##/      \##/  \##\#"#,
        r#"       ###################"#,
        r#"         ###############"#,
        r#"           ###########"#,
        r#"             #######"#,
        r#"               ###"#,
    ];
    const MASK: &[&str] = &[
        r#"               bbb"#,
        r#"             bbbbbbb"#,
        r#"           bbbbbbbbbbb"#,
        r#"         bbbbbbbbbbbbbbb"#,
        r#"       bbbbbwwiibbbbbbbbbb"#,
        r#"     bbbbbbwwwiiibbbbbbbbbbb"#,
        r#"   bbbbbbbwwwiiiiibbwwiibbbbbb"#,
        r#"  bbbbbbbwwww  iiiiwwwiiibbbbbb"#,
        r#"   bbbbbwwww    iiwwwwiiiibbbb"#,
        r#"     bbwwww      iiii  iiiib"#,
        r#"       bbbbbbbbbbbbbbbbbbb"#,
        r#"         bbbbbbbbbbbbbbb"#,
        r#"           bbbbbbbbbbb"#,
        r#"             bbbbbbb"#,
        r#"               bbb"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('b', &[(48, 152, 210), (20, 106, 158), (13, 72, 114)]),
            ('w', &[(255, 255, 255)]),
            ('i', &[(178, 226, 250), (140, 202, 238)]),
        ],
    )
}

fn void_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"          .###########."#,
        r#"      .###################."#,
        r#"    .#######################."#,
        r#"     '#####'        '########."#,
        r#"  .#.                 '#######."#,
        r#" .#####.     .#####.     ######."#,
        r#" .#####.    #########    ######."#,
        r#" .#####.    #########    ######."#,
        r#" .######    #########    '#####."#,
        r#" .######     '#####'     '#####."#,
        r#"  '#######.                 '#'"#,
        r#"   '########.        .#####'"#,
        r#"    '#######################'"#,
        r#"      '###################'"#,
        r#"          '###########'"#,
    ];
    const MASK: &[&str] = &[
        r#"          1111111111111"#,
        r#"      111111111111111111111"#,
        r#"    1111111111111111111111111"#,
        r#"     1111111        1111111111"#,
        r#"  222                 111111111"#,
        r#" 2222222     3333333     1111111"#,
        r#" 2222222    333333333    1111111"#,
        r#" 2222222    333333333    1111111"#,
        r#" 2222222    333333333    1111111"#,
        r#" 2222222     3333333     1111111"#,
        r#"  222222222                 111"#,
        r#"   2222222222        2222222"#,
        r#"    2222222222222222222222222"#,
        r#"      222222222222222222222"#,
        r#"          2222222222222"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('1', &[(78, 146, 108), (54, 108, 80), (36, 76, 56)]),
            ('2', &[(158, 224, 182), (108, 178, 136), (72, 132, 98)]),
            ('3', &[(128, 218, 160), (74, 152, 106)]),
        ],
    )
}

fn freebsd_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#" .#:.                       .:#."#,
        r#" ####:.                   .:####"#,
        r#" '######:.   .#####.   .:######'"#,
        r#"  '#########:#######:#########'"#,
        r#"    '#######################'"#,
        r#"    .#######################."#,
        r#"   .#########################."#,
        r#"   ###########################"#,
        r#"   ###########################"#,
        r#"   ###########################"#,
        r#"   '#########################'"#,
        r#"    '#######################'"#,
        r#"     '#####################'"#,
        r#"       '#################'"#,
        r#"           '#########'"#,
    ];
    const MASK: &[&str] = &[
        r#" rrrr                       rrrr"#,
        r#" rrrrrr                   rrrrrr"#,
        r#" rrrrrrrrr   rrrrrrr   rrrrrrrrr"#,
        r#"  rrrrrrrrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"    rrrrhhhhrrrrrrrrrrrrrrrrr"#,
        r#"    rrrhhhrrrrrrrrrrrrrrrrrrr"#,
        r#"   rrrhhrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"   rrrrrrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"   rrrrrrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"   rrrrrrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"   rrrrrrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"    rrrrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"     rrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"       rrrrrrrrrrrrrrrrrrr"#,
        r#"           rrrrrrrrrrr"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('r', &[(255, 88, 78), (212, 36, 36), (146, 16, 26)]),
            ('h', &[(255, 178, 168), (255, 132, 122)]),
        ],
    )
}

fn linux_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"           .#######."#,
        r#"         .###########."#,
        r#"        .#############."#,
        r#"        .####o###o####."#,
        r#"        .#############."#,
        r#"        ###############"#,
        r#"       #####.#####.#####"#,
        r#"      ###################"#,
        r#"     #####################"#,
        r#"    #######################"#,
        r#"    #######################"#,
        r#"    '#####################'"#,
        r#"     '###################'"#,
        r#"    .#####.#########.#####."#,
        r#"   .########.#####.########."#,
        r#"    '######'       '######'"#,
    ];
    const MASK: &[&str] = &[
        r#"           kkkkkkkkk"#,
        r#"         kkkkkkkkkkkkk"#,
        r#"        kkkkwwwkwwwkkkk"#,
        r#"        kkkkwpwkwpwkkkk"#,
        r#"        kkkkkyyyyykkkkk"#,
        r#"        kkkkyyyyyyykkkk"#,
        r#"       kkkkkkyyyyykkkkkk"#,
        r#"      kkkkkkwwwwwwwkkkkkk"#,
        r#"     kkkkkkwwwwwwwwwkkkkkk"#,
        r#"    kkkkkkwwwwwwwwwwwkkkkkk"#,
        r#"    kkkkkwwwwwwwwwwwwwkkkkk"#,
        r#"    kkkkkwwwwwwwwwwwwwkkkkk"#,
        r#"     kkkkwwwwwwwwwwwwwkkkk"#,
        r#"    yyyyyyywwwwwwwwwyyyyyyy"#,
        r#"   yyyyyyyyyywwwwwyyyyyyyyyy"#,
        r#"    yyyyyyyy       yyyyyyyy"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('k', &[(96, 110, 134), (62, 72, 92), (46, 54, 72)]),
            ('w', &[(255, 255, 255), (225, 232, 244)]),
            ('p', &[(18, 20, 28)]),
            ('y', &[(255, 206, 52), (242, 140, 20)]),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_supported_logos_render_cleanly() {
        for name in SUPPORTED_LOGOS {
            let lines = get_logo(name);
            assert!(
                lines.len() >= 13 && lines.len() <= 17,
                "Logo '{}' has unexpected height: {}",
                name,
                lines.len()
            );
            let max_w = lines.iter().map(|l| visible_width(l)).max().unwrap_or(0);
            assert!(
                max_w >= 20 && max_w <= 38,
                "Logo '{}' has unexpected width: {}",
                name,
                max_w
            );
        }
    }

    #[test]
    fn visible_width_ignores_ansi_sequences() {
        assert_eq!(visible_width("\x1b[38;2;0;255;200mhello\x1b[0m"), 5);
        assert_eq!(visible_width("plain"), 5);
    }
}
