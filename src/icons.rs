pub struct IconEngine {
    ascii_only: bool,
}

impl IconEngine {
    pub fn new(ascii_only: bool) -> Self {
        Self { ascii_only }
    }

    pub fn render(&self, glyph: &str, tag: &str, (r, g, b): (u8, u8, u8)) -> String {
        if self.ascii_only {
            format!("\x1b[1;38;2;{};{};{}m[{}]\x1b[0m ", r, g, b, tag)
        } else {
            format!("\x1b[1;38;2;{};{};{}m{}\x1b[0m  ", r, g, b, glyph)
        }
    }

    pub fn os_icon(&self, distro_id: &str) -> String {
        let (glyph, tag, rgb) = match distro_id {
            "arch" | "cachyos" | "endeavouros" => ("", "ARC", (23, 147, 209)),
            "ubuntu" | "pop" => ("", "UBU", (233, 84, 32)),
            "debian" => ("", "DEB", (215, 10, 83)),
            "fedora" => ("", "FED", (60, 110, 180)),
            "linuxmint" | "mint" => ("", "MNT", (135, 207, 62)),
            "manjaro" => ("", "MNJ", (53, 191, 92)),
            "nixos" => ("", "NIX", (126, 186, 228)),
            "opensuse" | "opensuse-tumbleweed" | "opensuse-leap" => ("", "SUS", (115, 186, 37)),
            "kali" => ("", "KAL", (60, 175, 255)),
            "alpine" => ("", "ALP", (13, 89, 127)),
            "gentoo" => ("", "GEN", (155, 140, 255)),
            "freebsd" => ("", "BSD", (200, 40, 40)),
            "macos" => ("", "MAC", (235, 235, 235)),
            "windows" => ("", "WIN", (0, 164, 239)),
            _ => ("", "LNX", (255, 200, 60)),
        };
        self.render(glyph, tag, rgb)
    }

    pub fn gpu_icon(&self, gpu: &str) -> String {
        let l = gpu.to_lowercase();
        let (g, t, c) = if l.contains("nvidia")
            || l.contains("geforce")
            || l.contains("rtx")
            || l.contains("gtx")
        {
            ("󰢮", "NV ", (118, 185, 0))
        } else if l.contains("amd") || l.contains("radeon") || l.contains("ati") {
            ("󰍛", "AMD", (237, 28, 36))
        } else if l.contains("intel") {
            ("󰚗", "INT", (0, 113, 197))
        } else if l.contains("apple") {
            ("", "APL", (235, 235, 235))
        } else {
            ("󰘚", "GPU", (160, 120, 255))
        };
        self.render(g, t, c)
    }

    pub fn cpu_icon(&self, cpu: &str) -> String {
        let l = cpu.to_lowercase();
        let (t, c) = if l.contains("amd") || l.contains("ryzen") || l.contains("epyc") {
            ("AMD", (237, 28, 36))
        } else if l.contains("intel") {
            ("INT", (0, 113, 197))
        } else if l.contains("apple") {
            ("APL", (235, 235, 235))
        } else if l.contains("qualcomm") || l.contains("snapdragon") || l.contains("arm") {
            ("ARM", (0, 175, 215))
        } else {
            ("CPU", (0, 220, 255))
        };
        self.render("", t, c)
    }

    pub fn shell_icon(&self, shell: &str) -> String {
        let l = shell.to_lowercase();
        let (g, t, c) = if l.contains("zsh") {
            ("", "ZSH", (140, 230, 120))
        } else if l.contains("bash") {
            ("", "BSH", (80, 210, 130))
        } else if l.contains("fish") {
            ("󰈺", "FSH", (255, 140, 90))
        } else if l.contains("pwsh") || l.contains("powershell") {
            ("", "PSH", (70, 150, 255))
        } else if l.contains("nu") {
            ("", "NU ", (70, 220, 160))
        } else if l.contains("cmd") {
            ("", "CMD", (180, 190, 210))
        } else {
            ("", "SH ", (180, 180, 255))
        };
        self.render(g, t, c)
    }

    pub fn terminal_icon(&self, term: &str) -> String {
        let l = term.to_lowercase();
        let (g, t, c) = if l.contains("kitty") {
            ("󰄛", "KTY", (255, 150, 200))
        } else if l.contains("wezterm") {
            ("", "WEZ", (120, 160, 255))
        } else if l.contains("ghostty") {
            ("󰊠", "GHS", (170, 140, 255))
        } else if l.contains("alacritty") {
            ("", "ALC", (255, 165, 60))
        } else if l.contains("windows terminal") || l.contains("windows console") {
            ("", "WT ", (0, 185, 255))
        } else if l.contains("vs code") || l.contains("vscode") {
            ("󰨞", "VSC", (0, 145, 240))
        } else {
            ("", "TRM", (120, 230, 255))
        };
        self.render(g, t, c)
    }
}
