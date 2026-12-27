pub struct IconEngine {
    ascii_only: bool,
}

impl IconEngine {
    pub fn new(ascii_only: bool) -> Self {
        Self { ascii_only }
    }

    pub fn render(&self, nerd_glyph: &str, ascii_tag: &str, rgb: (u8, u8, u8)) -> String {
        if self.ascii_only {
            format!(
                "\x1b[1;38;2;{};{};{}m[{}]\x1b[0m ",
                rgb.0, rgb.1, rgb.2, ascii_tag
            )
        } else {
            format!(
                "\x1b[1;38;2;{};{};{}m{}\x1b[0m  ",
                rgb.0, rgb.1, rgb.2, nerd_glyph
            )
        }
    }

    pub fn os_icon(&self, distro_id: &str) -> String {
        match distro_id {
            "arch" | "cachyos" | "endeavouros" => self.render("", "ARC", (23, 147, 209)),
            "ubuntu" | "pop" => self.render("", "UBU", (233, 84, 32)),
            "fedora" => self.render("", "FED", (60, 110, 180)),
            "debian" => self.render("", "DEB", (215, 10, 83)),
            "nixos" => self.render("", "NIX", (126, 186, 228)),
            "macos" => self.render("", "MAC", (235, 235, 235)),
            "windows" => self.render("", "WIN", (0, 164, 239)),
            _ => self.render("", "LNX", (255, 200, 60)),
        }
    }

    pub fn gpu_icon(&self, gpu_name: &str) -> String {
        let lower = gpu_name.to_lowercase();
        if lower.contains("nvidia")
            || lower.contains("geforce")
            || lower.contains("rtx")
            || lower.contains("gtx")
        {
            self.render("󰢮", "NV ", (118, 185, 0)) // NVIDIA Green
        } else if lower.contains("amd") || lower.contains("radeon") || lower.contains("ati") {
            self.render("󰍛", "AMD", (237, 28, 36)) // AMD Red
        } else if lower.contains("intel") {
            self.render("󰚗", "INT", (0, 113, 197)) // Intel Blue
        } else if lower.contains("apple") {
            self.render("", "APL", (235, 235, 235)) // Apple Silver
        } else {
            self.render("󰘚", "GPU", (160, 120, 255))
        }
    }

    pub fn cpu_icon(&self, cpu_brand: &str) -> String {
        let lower = cpu_brand.to_lowercase();
        if lower.contains("amd") || lower.contains("ryzen") || lower.contains("epyc") {
            self.render("", "AMD", (237, 28, 36)) // AMD Red
        } else if lower.contains("intel") {
            self.render("", "INT", (0, 113, 197)) // Intel Blue
        } else if lower.contains("apple") {
            self.render("", "APL", (235, 235, 235)) // Apple Silver
        } else {
            self.render("", "CPU", (0, 220, 255))
        }
    }

    pub fn shell_icon(&self, shell: &str) -> String {
        let lower = shell.to_lowercase();
        if lower.contains("zsh") {
            self.render("", "ZSH", (140, 230, 120))
        } else if lower.contains("bash") {
            self.render("", "BSH", (80, 210, 130))
        } else if lower.contains("fish") {
            self.render("󰈺", "FSH", (255, 140, 90))
        } else if lower.contains("pwsh") || lower.contains("powershell") {
            self.render("", "PSH", (70, 150, 255))
        } else {
            self.render("", "SH ", (180, 180, 255))
        }
    }

    pub fn terminal_icon(&self, term: &str) -> String {
        let lower = term.to_lowercase();
        if lower.contains("kitty") {
            self.render("󰄛", "KTY", (255, 150, 200))
        } else if lower.contains("wezterm") {
            self.render("", "WEZ", (120, 160, 255))
        } else if lower.contains("ghostty") {
            self.render("󰊠", "GHS", (170, 140, 255))
        } else if lower.contains("alacritty") {
            self.render("", "ALC", (255, 165, 60))
        } else {
            self.render("", "TRM", (120, 230, 255))
        }
    }
}
