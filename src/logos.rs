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

#[inline]
fn lerp_u8(a: u8, b: u8, t: f64) -> u8 {
    (a as f64 + (b as f64 - a as f64) * t)
        .round()
        .clamp(0.0, 255.0) as u8
}

#[inline]
fn sample_stops(stops: &[Rgb], t: f64) -> Rgb {
    match stops.len() {
        0 => (255, 255, 255),
        1 => stops[0],
        n => {
            let scaled = t.clamp(0.0, 1.0) * (n - 1) as f64;
            let idx = (scaled.floor() as usize).min(n - 2);
            let frac = scaled - idx as f64;
            let (a, b) = (stops[idx], stops[idx + 1]);
            (
                lerp_u8(a.0, b.0, frac),
                lerp_u8(a.1, b.1, frac),
                lerp_u8(a.2, b.2, frac),
            )
        }
    }
}

fn emit_colored_line<I>(cap: usize, items: I) -> String
where
    I: Iterator<Item = (char, Rgb)>,
{
    let mut out = String::with_capacity(cap * 8 + 8);
    let mut last: Option<Rgb> = None;
    let mut any = false;

    for (ch, rgb) in items {
        if ch == ' ' {
            out.push(' ');
            continue;
        }
        if last != Some(rgb) {
            let _ = write!(out, "\x1b[38;2;{};{};{}m", rgb.0, rgb.1, rgb.2);
            last = Some(rgb);
            any = true;
        }
        out.push(ch);
    }
    if any {
        out.push_str("\x1b[0m");
    }
    out
}

#[inline]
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
            emit_colored_line(
                line.len(),
                line.chars()
                    .enumerate()
                    .map(|(x, ch)| (ch, sample_stops(stops, diag_t(x, max_x, y, max_y)))),
            )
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
            let hi = (
                base.0.saturating_add(22),
                base.1.saturating_add(22),
                base.2.saturating_add(22),
            );
            let sh = (
                (base.0 as f64 * 0.82) as u8,
                (base.1 as f64 * 0.82) as u8,
                (base.2 as f64 * 0.82) as u8,
            );
            let stops = [hi, base, sh];
            emit_colored_line(
                line.len(),
                line.chars().enumerate().map(|(x, ch)| {
                    let t = if max_x > 0 {
                        x as f64 / max_x as f64
                    } else {
                        0.5
                    };
                    (ch, sample_stops(&stops, t))
                }),
            )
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
            emit_colored_line(
                line.len(),
                line.chars().enumerate().map(|(x, ch)| {
                    let t = diag_t(x, max_x, y, max_y);
                    let key = mask_chars.get(x).copied().unwrap_or('1');
                    let stops = channels
                        .iter()
                        .find(|(k, _)| *k == key)
                        .or_else(|| channels.first())
                        .map(|(_, s)| *s)
                        .unwrap_or(&[(255, 255, 255)]);
                    (ch, sample_stops(stops, t))
                }),
            )
        })
        .collect()
}

fn windows_logo() -> Vec<String> {
    const ART: &[&str] = &[
        "██████████████████  ██████████████████",
        "██████████████████  ██████████████████",
        "██████████████████  ██████████████████",
        "██████████████████  ██████████████████",
        "██████████████████  ██████████████████",
        "██████████████████  ██████████████████",
        "██████████████████  ██████████████████",
        "██████████████████  ██████████████████",
        "",
        "██████████████████  ██████████████████",
        "██████████████████  ██████████████████",
        "██████████████████  ██████████████████",
        "██████████████████  ██████████████████",
        "██████████████████  ██████████████████",
        "██████████████████  ██████████████████",
        "██████████████████  ██████████████████",
        "██████████████████  ██████████████████",
    ];
    render_gradient(ART, &[(115, 224, 252), (24, 158, 240), (0, 92, 192)])
}

fn macos_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r"                    .:###.",
        r"                   :#####.",
        r"                  :####'",
        r"                 '###'",
        r"      .:#######:.  .:#######:.",
        r"    .##########################.",
        r"   :############################'",
        r"  :###########################:'",
        r" :##########################:",
        r" :##########################:",
        r" :##########################:",
        r" :###########################:.",
        r"  :############################'",
        r"  '############################'",
        r"   '##########################'",
        r"    '########################'",
        r"      '#######':'#########'",
        r"         ':::'     ':::'",
    ];
    const G: Rgb = (97, 187, 70);
    const Y: Rgb = (253, 184, 39);
    const O: Rgb = (245, 130, 31);
    const R: Rgb = (224, 58, 62);
    const P: Rgb = (150, 61, 151);
    const B: Rgb = (0, 157, 220);
    render_banded(ART, &[G, G, G, G, G, G, Y, Y, Y, O, O, R, R, P, P, B, B, B])
}

fn arch_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r"                   .",
        r"                  .o.",
        r"                 .ooo.",
        r"                .ooooo:",
        r"               .+oooooo:",
        r"              ./:-:+oooo:",
        r"             ./++++/+++++:",
        r"            ./++++++++++++:",
        r"           ./++oooooooooooo:",
        r"          ./ooossss+++ssssso:",
        r"         .oosssssss/   \ssssso.",
        r"        -ossssssss:     :ssssso-",
        r"       :ossssssss/       \ssssso:",
        r"      /ossssssss/         \ssssso\",
        r"     /ossssssss:           :ssssso\",
        r"    /osssssss+-             -+ssssso\",
        r"  `/ossssso+:-               -:+osssso`",
        r" `+sso+:-`                       `-:+ss`",
    ];
    render_gradient(ART, &[(98, 228, 255), (20, 142, 204), (12, 86, 165)])
}

fn ubuntu_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"           .#############."#,
        r#"       .#####################."#,
        r#"     .#########################."#,
        r#"   .#############################."#,
        r#"  .###############################."#,
        r#" .#################################."#,
        r#" ###################################"#,
        r#"#####################################"#,
        r#"#####################################"#,
        r#"#####################################"#,
        r#" ###################################"#,
        r#" '#################################'"#,
        r#"  '###############################'"#,
        r#"   '#############################'"#,
        r#"     '#########################'"#,
        r#"       '#####################'"#,
        r#"           '#############'"#,
    ];
    const MASK: &[&str] = &[
        r#"           111111111111111"#,
        r#"       11111111111111111111111"#,
        r#"     11111111111111111111www1111"#,
        r#"   1111111111111wwwwww111www111111"#,
        r#"  11111111111wwwwwwwwwww11111111111"#,
        r#" 1111111111www1111111111www111111111"#,
        r#" 1111www11www111111111111www11111111"#,
        r#"1111wwww11ww11111111111111www11111111"#,
        r#"111wwwww11ww1111111111111111111111111"#,
        r#"1111wwww11ww11111111111111www11111111"#,
        r#" 1111www11www111111111111www11111111"#,
        r#" 1111111111www1111111111www111111111"#,
        r#"  11111111111wwwwwwwwwww11111111111"#,
        r#"   1111111111111wwwwww111www111111"#,
        r#"     11111111111111111111www1111"#,
        r#"       11111111111111111111111"#,
        r#"           111111111111111"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('1', &[(242, 122, 48), (218, 72, 26), (165, 36, 58)]),
            ('w', &[(242, 244, 248)]),
        ],
    )
}

fn fedora_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"           .#############."#,
        r#"       .#####################."#,
        r#"     .#########################."#,
        r#"   .#############################."#,
        r#"  .###############################."#,
        r#" .#################################."#,
        r#" ###################################"#,
        r#"#####################################"#,
        r#"#####################################"#,
        r#"#####################################"#,
        r#" ###################################"#,
        r#" ###################################"#,
        r#" #################################'"#,
        r#" ################################'"#,
        r#" '#############################'"#,
        r#"  '#########################'"#,
        r#"     '###################'"#,
    ];
    const MASK: &[&str] = &[
        r#"           bbbbbbbbbbbbbbb"#,
        r#"       bbbbbbbbbbbbbbbbbbbbbbb"#,
        r#"     bbbbbbbbbbbbbbwwwwwwbbbbbbb"#,
        r#"   bbbbbbbbbbbbbbwwwbbbbwwwbbbbbbb"#,
        r#"  bbbbbbbbbbbbbbbwwbbbbbbwwbbbbbbbb"#,
        r#" bbbbbbbbbbbbbbbbwwbbbbbbbbbbbbbbbbb"#,
        r#" bbbbbbbbbbbbbbbbwwbbbbbbbbbbbbbbbbb"#,
        r#"bbbbbbbbbbbbwwwwwwwwwwwwbbbbbbbbbbbbb"#,
        r#"bbbbbbbbbbbbbbbbbwwbbbbbbbbbbbbbbbbbb"#,
        r#"bbbbbbbbbwwwwwwbbwwbbbbbbbbbbbbbbbbbb"#,
        r#" bbbbbbwwwbbbbbbwwwbbbbbbbbbbbbbbbbb"#,
        r#" bbbbbbwwbbbbbbbwwwbbbbbbbbbbbbbbbbb"#,
        r#" bbbbbbwwwbbbbbwwwbbbbbbbbbbbbbbbbb"#,
        r#" bbbbbbbbwwwwwwwbbbbbbbbbbbbbbbbbb"#,
        r#" bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"#,
        r#"  bbbbbbbbbbbbbbbbbbbbbbbbbbb"#,
        r#"     bbbbbbbbbbbbbbbbbbbbb"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('b', &[(86, 170, 228), (54, 102, 172), (30, 56, 108)]),
            ('w', &[(242, 246, 252)]),
        ],
    )
}

fn debian_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"          _,met########gg."#,
        r#"       ,g##################P."#,
        r#"     ,g###P"          """Y###."."#,
        r#"   ,###P'                 `####."#,
        r#"  ',###P       ,ggs.       `###b:"#,
        r#"  `d###'     ,##"'   .      ####"#,
        r#"   ###P      d#'     ,      ###P"#,
        r#"   ###:      ##.   -      ,d###'"#,
        r#"   ###;      Y#b._     _,d##P'"#,
        r#"   Y###.    `.`"Y######P"'"#,
        r#"   `###b      "-.__"#,
        r#"    `Y###b"#,
        r#"     `Y###."#,
        r#"       `###b."#,
        r#"         `"Y##b._"#,
        r#"            `""""#,
    ];
    render_gradient(ART, &[(242, 78, 122), (198, 12, 78), (132, 0, 44)])
}

fn mint_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"############################."#,
        r#"###############################."#,
        r#"#################################."#,
        r#"##################################."#,
        r#"####################################"#,
        r#"####################################"#,
        r#"####################################"#,
        r#"####################################"#,
        r#"####################################"#,
        r#"####################################"#,
        r#"####################################"#,
        r#"####################################"#,
        r#"'##################################'"#,
        r#" '################################'"#,
        r#"  '#############################'"#,
        r#"    '########################'"#,
    ];
    const MASK: &[&str] = &[
        r#"wwwwwwwwwwwwwwwwwwwwwwwwwwwww"#,
        r#"wwggggggggggggggggggggggggggwwww"#,
        r#"wwgggggggggggggggggggggggggggggwww"#,
        r#"wwggggggwwgggggggggggggggggggggggww"#,
        r#"wwggggggwwggggggggggggggggggggggggww"#,
        r#"wwggggggwwggggwwwwwgggwwwwwgggggggww"#,
        r#"wwggggggwwgggwwgggwwwwwgggwwggggggww"#,
        r#"wwggggggwwgggwwggggwwwggggwwggggggww"#,
        r#"wwggggggwwgggwwggggwwwggggwwggggggww"#,
        r#"wwggggggwwgggwwggggwwwggggwwggggggww"#,
        r#"wwggggggwwgggwwggggwwwggggwwggggggww"#,
        r#"wwggggggwwggggggggggggggggggggggggww"#,
        r#"wwgggggggwwwwwwwwwwwwwwwwwwwggggggww"#,
        r#" wwwggggggggggggggggggggggggggggwww"#,
        r#"  wwwwgggggggggggggggggggggggwwww"#,
        r#"    wwwwwwwwwwwwwwwwwwwwwwwwww"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('g', &[(108, 186, 68), (74, 142, 38), (38, 92, 24)]),
            ('w', &[(234, 242, 236)]),
        ],
    )
}

fn manjaro_logo() -> Vec<String> {
    const ART: &[&str] = &[
        "██████████████████████  ██████████",
        "██████████████████████  ██████████",
        "██████████████████████  ██████████",
        "██████████████████████  ██████████",
        "██████████████████████  ██████████",
        "██████████              ██████████",
        "██████████  ██████████  ██████████",
        "██████████  ██████████  ██████████",
        "██████████  ██████████  ██████████",
        "██████████  ██████████  ██████████",
        "██████████  ██████████  ██████████",
        "██████████  ██████████  ██████████",
        "██████████  ██████████  ██████████",
        "██████████  ██████████  ██████████",
        "██████████  ██████████  ██████████",
        "██████████  ██████████  ██████████",
        "██████████  ██████████  ██████████",
    ];
    render_gradient(ART, &[(68, 224, 162), (46, 174, 84), (20, 118, 66)])
}

fn pop_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"           .#############."#,
        r#"       .#####################."#,
        r#"     .#########################."#,
        r#"   .#############################."#,
        r#"  .###############################."#,
        r#" .#################################."#,
        r#" ###################################"#,
        r#"#####################################"#,
        r#"#####################################"#,
        r#"#####################################"#,
        r#" ###################################"#,
        r#" '#################################'"#,
        r#"  '###############################'"#,
        r#"   '#############################'"#,
        r#"     '#########################'"#,
        r#"       '#####################'"#,
        r#"           '#############'"#,
    ];
    const MASK: &[&str] = &[
        r#"           ttttttttttttttt"#,
        r#"       ttttttttttttttttttttttt"#,
        r#"     ttttttttttttttttttttttttttt"#,
        r#"   ttttttttwwwwwwwwttttwwwtttttttt"#,
        r#"  tttttttttwwttttwwttttwwwttttttttt"#,
        r#" ttttttttttwwttttwwttttwwwtttttttttt"#,
        r#" ttttttttttwwwwwwwwttttwwwtttttttttt"#,
        r#"tttttttttttwwttttttttttwwtttttttttttt"#,
        r#"tttttttttttwwttttttttttwwtttttttttttt"#,
        r#"tttttttttttwwtttttttttttttttttttttttt"#,
        r#" ttttttttttwwttttttttttwwttttttttttt"#,
        r#" ttttttttttttttttttttttttttttttttttt"#,
        r#"  tttttttwwwwwwwwwwwwwwwwwwwttttttt"#,
        r#"   ttttttttttttttttttttttttttttttt"#,
        r#"     ttttttttttttttttttttttttttt"#,
        r#"       ttttttttttttttttttttttt"#,
        r#"           ttttttttttttttt"#,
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
        r#"         \\\     \\\        ///"#,
        r#"          \\\     \\\      ///"#,
        r#"           \\\     \\\    ///"#,
        r#"  =================  \\\///"#,
        r#"   =================  \\//"#,
        r#"          ///          \\\      \\\"#,
        r#"         ///            \\\    ///\\"#,
        r#"        ///              \\\  /// \\\"#,
        r#"  \\\ ///  \\\              ///"#,
        r#"   \\///    \\\            ///"#,
        r#"    \\\      \\\          ///"#,
        r#"            //\\  ================="#,
        r#"           ///\\\  ================="#,
        r#"          ///    \\\     \\\"#,
        r#"         ///      \\\     \\\"#,
        r#"        ///        \\\     \\\"#,
    ];
    const MASK: &[&str] = &[
        r#"         111     222        222"#,
        r#"          111     222      222"#,
        r#"           111     222    222"#,
        r#"  11111111111111111  222222"#,
        r#"   11111111111111111  2222"#,
        r#"          222          222      111"#,
        r#"         222            222    11111"#,
        r#"        222              222  111 111"#,
        r#"  222 222  111              111"#,
        r#"   22222    111            111"#,
        r#"    222      111          111"#,
        r#"            1111  22222222222222222"#,
        r#"           111111  22222222222222222"#,
        r#"          111    111     222"#,
        r#"         111      111     222"#,
        r#"        111        111     222"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('1', &[(126, 194, 238), (92, 162, 222)]),
            ('2', &[(92, 128, 214), (62, 92, 174)]),
        ],
    )
}

fn endeavouros_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"                  ./#\."#,
        r#"                 ./###\."#,
        r#"                ./#####\."#,
        r#"               ./#######\."#,
        r#"              ./#########\."#,
        r#"             ./###########\."#,
        r#"            ./#############\."#,
        r#"           ./###############\."#,
        r#"          ./#################\."#,
        r#"         ./###################:."#,
        r#"        ./#####################:"#,
        r#"       .:#####################:"#,
        r#"     .:######################'"#,
        r#"    .:######################/"#,
        r#"   .:######################/'"#,
        r#"     '####################/'"#,
        r#"        '###############:'"#,
    ];
    const MASK: &[&str] = &[
        r#"                  22223"#,
        r#"                 1222233"#,
        r#"                112222233"#,
        r#"               11222222233"#,
        r#"              1112222222233"#,
        r#"             111222222222233"#,
        r#"            11112222222222233"#,
        r#"           1111222222222222333"#,
        r#"          111112222222222222333"#,
        r#"         11111222222222222222333"#,
        r#"        111111222222222222222333"#,
        r#"       111111222222222222222333"#,
        r#"     1111112222222222222222333"#,
        r#"    1111122222222222222222333"#,
        r#"   11111222222222222222233333"#,
        r#"     33333333333333333333333"#,
        r#"        333333333333333333"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('1', &[(158, 96, 236), (118, 58, 188)]),
            ('2', &[(242, 112, 126), (224, 66, 98), (186, 42, 86)]),
            ('3', &[(120, 148, 242), (86, 104, 224)]),
        ],
    )
}

fn opensuse_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"            .##############:."#,
        r#"        .:######################."#,
        r#"      .###########################."#,
        r#"    .################'     ':######."#,
        r#"   .###############'   ####   '#####."#,
        r#"  .###############'   ##oo##   '#####"#,
        r#"  .###############'   ##oo##   '#####"#,
        r#"  .################'   ####   '######"#,
        r#"  .#################'        '#######"#,
        r#"  .##############################'"#,
        r#"  .###################:'"#,
        r#"  .######################:.   .:'"#,
        r#"   '###########################'"#,
        r#"     '#######################'"#,
        r#"        '#################'"#,
        r#"            '#########'"#,
    ];
    const MASK: &[&str] = &[
        r#"            ggggggggggggggggg"#,
        r#"        ggggggggggggggggggggggggg"#,
        r#"      ggggggggggggggggggggggggggggg"#,
        r#"    gggggggggggggggggg     ggggggggg"#,
        r#"   ggggggggggggggggg   wwww   ggggggg"#,
        r#"  ggggggggggggggggg   wwppww   gggggg"#,
        r#"  ggggggggggggggggg   wwppww   gggggg"#,
        r#"  gggggggggggggggggg   wwww   ggggggg"#,
        r#"  ggggggggggggggggggg        gggggggg"#,
        r#"  gggggggggggggggggggggggggggggggg"#,
        r#"  gggggggggggggggggggggg"#,
        r#"  ggggggggggggggggggggggggg   ggg"#,
        r#"   ggggggggggggggggggggggggggggg"#,
        r#"     ggggggggggggggggggggggggg"#,
        r#"        ggggggggggggggggggg"#,
        r#"            ggggggggggg"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('g', &[(104, 186, 62), (68, 148, 42), (28, 108, 76)]),
            ('w', &[(236, 245, 240)]),
            ('p', &[(18, 24, 22)]),
        ],
    )
}

fn kali_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"  ...,,,;;;::::;;;,,,..."#,
        r#"        ```''':::cclloo00OOx;."#,
        r#"                  ```''::ccooO00x;."#,
        r#"              ..,:ccc:,.    `'cdO00O:."#,
        r#"          .,cdO00OOOO00Ox:.    `lk0000c"#,
        r#"        ,oO000000000000000Oc.   `oO000c"#,
        r#"      .oO00000Okdlccclok0000Oc.  `lO0O'"#,
        r#"     .k00000Oo'        `'dO000Oc..`'c'"#,
        r#"     d00000O:            `'dO00000Oxl:,."#,
        r#"     O00000d               ``'cdO00000Od'"#,
        r#"     x00000x.               .,cdO000xc'"#,
        r#"     `k00000o.             `lO000Oo'"#,
        r#"      `d00000x:.            `ckOOc"#,
        r#"        `lO0000Oo:,.          `''"#,
        r#"          `:dO00000Odl:.."#,
        r#"             `':lxO000000kdc:,."#,
        r#"                   ``':cldkO0000Ox:."#,
        r#"                           ``':lxO0Oc"#,
        r#"                                 `'co."#,
    ];
    render_gradient(ART, &[(96, 214, 250), (46, 118, 232), (22, 58, 178)])
}

fn gentoo_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"          .:::#########:::."#,
        r#"       .:####################:."#,
        r#"     .:########################."#,
        r#"    .###########':::::'#########."#,
        r#"   .###########:'       ':#######."#,
        r#"   '##########:.         .:######'"#,
        r#"    '###########':.....:'#######'"#,
        r#"      '########################:'"#,
        r#"        '#####################:'"#,
        r#"       .:####################:'"#,
        r#"     .:###################:'"#,
        r#"    .##################:'"#,
        r#"   .################:'"#,
        r#"   '#############:'"#,
        r#"    '##########:'"#,
        r#"      '######:'"#,
        r#"        '::'"#,
    ];
    const MASK: &[&str] = &[
        r#"          11111111111111111"#,
        r#"       111111111111111111111111"#,
        r#"     111111111111111111111111111"#,
        r#"    111111111111hhhhhhh1111111111"#,
        r#"   111111111111hh       hh11111111"#,
        r#"   11111111111hh         hh1111111"#,
        r#"    111111111111hhhhhhhhh11111111"#,
        r#"      111111111111111111111111111"#,
        r#"        111111111111111111111111"#,
        r#"       111111111111111111111111"#,
        r#"     11111111111111111111111"#,
        r#"    111111111111111111111"#,
        r#"   1111111111111111111"#,
        r#"   1111111111111111"#,
        r#"    1111111111111"#,
        r#"      111111111"#,
        r#"        1111"#,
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
        r#"                ###"#,
        r#"              #######"#,
        r#"            ###########"#,
        r#"          ###############"#,
        r#"        #####/##\##########"#,
        r#"      ######/####\###########"#,
        r#"    #######/##/\##\##/##\######"#,
        r#"  ########/##/  \##\/####\#######"#,
        r#" ########/##/    \####/\##\########"#,
        r#"  #####/##/        \##/  \##\####"#,
        r#"    ###########################"#,
        r#"      #######################"#,
        r#"        ###################"#,
        r#"          ###############"#,
        r#"            ###########"#,
        r#"              #######"#,
        r#"                ###"#,
    ];
    const MASK: &[&str] = &[
        r#"                bbb"#,
        r#"              bbbbbbb"#,
        r#"            bbbbbbbbbbb"#,
        r#"          bbbbbbbbbbbbbbb"#,
        r#"        bbbbbwwiibbbbbbbbbb"#,
        r#"      bbbbbbwwwiiibbbbbbbbbbb"#,
        r#"    bbbbbbbwwwiiiiibbwwiibbbbbb"#,
        r#"  bbbbbbbbwwww  iiiiwwwiiibbbbbbb"#,
        r#" bbbbbbbbwwww    iiwwwwiiiibbbbbbbb"#,
        r#"  bbbbbwwww        iiii  iiiibbbb"#,
        r#"    bbbbbbbbbbbbbbbbbbbbbbbbbbb"#,
        r#"      bbbbbbbbbbbbbbbbbbbbbbb"#,
        r#"        bbbbbbbbbbbbbbbbbbb"#,
        r#"          bbbbbbbbbbbbbbb"#,
        r#"            bbbbbbbbbbb"#,
        r#"              bbbbbbb"#,
        r#"                bbb"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('b', &[(48, 148, 206), (22, 102, 154), (14, 68, 108)]),
            ('w', &[(246, 250, 255)]),
            ('i', &[(172, 222, 248), (132, 196, 234)]),
        ],
    )
}

fn void_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"           .#############."#,
        r#"       .#####################."#,
        r#"     .#########################."#,
        r#"      '#######'          '#######."#,
        r#"   .#.                    '#######."#,
        r#"  .######.      .#####.      ######."#,
        r#" .#######.     #########     #######"#,
        r#" .#######.    ###########    #######."#,
        r#" .#######.    ###########    #######."#,
        r#" .#######.    ###########    #######."#,
        r#" .#######     #########     '######."#,
        r#"  .######      '#####'      '######."#,
        r#"  '#######.                    '#'"#,
        r#"   '#######.          .#######'"#,
        r#"     '#########################'"#,
        r#"       '#####################'"#,
        r#"           '#############'"#,
    ];
    const MASK: &[&str] = &[
        r#"           111111111111111"#,
        r#"       11111111111111111111111"#,
        r#"     111111111111111111111111111"#,
        r#"      111111111          111111111"#,
        r#"   222                    111111111"#,
        r#"  22222222      3333333      1111111"#,
        r#" 222222222     333333333     1111111"#,
        r#" 222222222    33333333333    11111111"#,
        r#" 222222222    33333333333    11111111"#,
        r#" 222222222    33333333333    11111111"#,
        r#" 22222222     333333333     11111111"#,
        r#"  2222222      3333333      11111111"#,
        r#"  222222222                    111"#,
        r#"   222222222          222222222"#,
        r#"     222222222222222222222222222"#,
        r#"       22222222222222222222222"#,
        r#"           222222222222222"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('1', &[(78, 146, 108), (54, 108, 80), (36, 76, 56)]),
            ('2', &[(154, 218, 178), (104, 172, 132), (68, 126, 94)]),
            ('3', &[(124, 212, 156), (72, 146, 102)]),
        ],
    )
}

fn freebsd_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#" .#:.                           .:#."#,
        r#" #####:.                     .:#####"#,
        r#" '#######:.    .#####.    .:#######'"#,
        r#"   '##########:#######:##########'"#,
        r#"     '#########################'"#,
        r#"     .#########################."#,
        r#"    .###########################."#,
        r#"    #############################"#,
        r#"    #############################"#,
        r#"    #############################"#,
        r#"    '###########################'"#,
        r#"     '#########################'"#,
        r#"      '#######################'"#,
        r#"        '###################'"#,
        r#"          '###############'"#,
        r#"             '#########'"#,
    ];
    const MASK: &[&str] = &[
        r#" rrrr                           rrrr"#,
        r#" rrrrrrr                     rrrrrrr"#,
        r#" rrrrrrrrrr    rrrrrrr    rrrrrrrrrr"#,
        r#"   rrrrrrrrrrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"     rrrrrhhhhrrrrrrrrrrrrrrrrrr"#,
        r#"     rrrrhhhhrrrrrrrrrrrrrrrrrrr"#,
        r#"    rrrrhhhrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"    rrrrrrrrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"    rrrrrrrrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"    rrrrrrrrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"    rrrrrrrrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"     rrrrrrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"      rrrrrrrrrrrrrrrrrrrrrrrrr"#,
        r#"        rrrrrrrrrrrrrrrrrrrrr"#,
        r#"          rrrrrrrrrrrrrrrrr"#,
        r#"             rrrrrrrrrrr"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('r', &[(242, 82, 74), (198, 32, 32), (132, 14, 24)]),
            ('h', &[(248, 172, 162), (242, 126, 118)]),
        ],
    )
}

fn linux_logo() -> Vec<String> {
    const ART: &[&str] = &[
        r#"             .#########."#,
        r#"           .#############."#,
        r#"          .###############."#,
        r#"          .####o#####o####."#,
        r#"          .###############."#,
        r#"          #################"#,
        r#"         ######.#####.######"#,
        r#"        #####################"#,
        r#"       #######################"#,
        r#"      #########################"#,
        r#"     ###########################"#,
        r#"     ###########################"#,
        r#"     '#########################'"#,
        r#"      '#######################'"#,
        r#"       '#####################'"#,
        r#"     .######.###########.######."#,
        r#"    .#########.#######.#########."#,
        r#"     '#######'         '#######'"#,
    ];
    const MASK: &[&str] = &[
        r#"             kkkkkkkkkkk"#,
        r#"           kkkkkkkkkkkkkkk"#,
        r#"          kkkkwwwkkkwwwkkkk"#,
        r#"          kkkkwpwkkkwpwkkkk"#,
        r#"          kkkkkkyyyyykkkkkk"#,
        r#"          kkkkkyyyyyyykkkkk"#,
        r#"         kkkkkkkyyyyykkkkkkk"#,
        r#"        kkkkkkwwwwwwwwwkkkkkk"#,
        r#"       kkkkkkwwwwwwwwwwwkkkkkk"#,
        r#"      kkkkkkwwwwwwwwwwwwwkkkkkk"#,
        r#"     kkkkkkwwwwwwwwwwwwwwwkkkkkk"#,
        r#"     kkkkkwwwwwwwwwwwwwwwwwkkkkk"#,
        r#"     kkkkkwwwwwwwwwwwwwwwwwkkkkk"#,
        r#"      kkkkkwwwwwwwwwwwwwwwkkkkk"#,
        r#"       kkkkwwwwwwwwwwwwwwwkkkk"#,
        r#"     yyyyyyyywwwwwwwwwwwyyyyyyyy"#,
        r#"    yyyyyyyyyyywwwwwwwyyyyyyyyyyy"#,
        r#"     yyyyyyyyy         yyyyyyyyy"#,
    ];
    render_masked(
        ART,
        MASK,
        &[
            ('k', &[(88, 102, 128), (58, 68, 88), (42, 48, 66)]),
            ('w', &[(246, 248, 252), (214, 222, 236)]),
            ('p', &[(16, 18, 26)]),
            ('y', &[(248, 198, 48), (232, 134, 18)]),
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
                lines.len() >= 15 && lines.len() <= 22,
                "Logo '{}' has unexpected height: {}",
                name,
                lines.len()
            );
            let max_w = lines.iter().map(|l| visible_width(l)).max().unwrap_or(0);
            assert!(
                max_w >= 28 && max_w <= 44,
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
