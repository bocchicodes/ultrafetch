use std::collections::HashSet;
use std::env;
use std::fs;
use std::process::Command;
use std::time::{Duration, Instant};
use sysinfo::{Disks, System};

pub struct SysInfo {
    pub user_host: String,
    pub os_name: String,
    pub distro_id: String,
    pub kernel: String,
    pub uptime: String,
    pub shell: String,
    pub terminal: String,
    pub de_wm: String,
    pub cpu_brand: String,
    pub cpu_cores: usize,
    pub cpu_usage: Option<f32>,
    pub gpu: String,
    pub mem_used_gib: f64,
    pub mem_total_gib: f64,
    pub mem_pct: f64,
    pub disk_used_gib: f64,
    pub disk_total_gib: f64,
    pub disk_pct: f64,
}

impl SysInfo {
    pub fn collect(sys: &mut System, measure_cpu: bool) -> Self {
        // First CPU snapshot starts the measurement window immediately
        sys.refresh_cpu_all();
        let cpu_t0 = Instant::now();
        sys.refresh_memory();

        let user = env::var("USER")
            .or_else(|_| env::var("USERNAME"))
            .unwrap_or_else(|_| "user".into());
        let host = System::host_name().unwrap_or_else(|| "host".into());

        let os_name = System::long_os_version()
            .or_else(System::name)
            .unwrap_or_else(|| env::consts::OS.into());
        let distro_id = detect_distro_id();
        let kernel = System::kernel_version().unwrap_or_else(|| "Unknown".into());
        let uptime = format_uptime(System::uptime());

        let shell = detect_shell();
        let terminal = detect_terminal();
        let de_wm = detect_de_wm();
        let gpu = detect_gpu();

        let (mem_used_gib, mem_total_gib, mem_pct) = mem_stats(sys);
        let (disk_used_gib, disk_total_gib, disk_pct) = disk_stats();

        let cpus = sys.cpus();
        let cpu_brand = cpus
            .first()
            .map(|c| c.brand().trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unknown CPU".into());
        let cpu_cores = cpus.len();

        let cpu_usage = if measure_cpu {
            // Add 25ms margin for Windows 15.6ms timer granularity
            let min_wait = sysinfo::MINIMUM_CPU_UPDATE_INTERVAL + Duration::from_millis(25);
            if let Some(remaining) = min_wait.checked_sub(cpu_t0.elapsed()) {
                std::thread::sleep(remaining);
            }
            sys.refresh_cpu_usage();
            Some(sys.global_cpu_usage())
        } else {
            None
        };

        Self {
            user_host: format!("{}@{}", user, host),
            os_name,
            distro_id,
            kernel,
            uptime,
            shell,
            terminal,
            de_wm,
            cpu_brand,
            cpu_cores,
            cpu_usage,
            gpu,
            mem_used_gib,
            mem_total_gib,
            mem_pct,
            disk_used_gib,
            disk_total_gib,
            disk_pct,
        }
    }

    pub fn refresh_live(&mut self, sys: &mut System) {
        sys.refresh_cpu_usage();
        sys.refresh_memory();
        self.cpu_usage = Some(sys.global_cpu_usage());
        self.uptime = format_uptime(System::uptime());
        let (used, total, pct) = mem_stats(sys);
        self.mem_used_gib = used;
        self.mem_total_gib = total;
        self.mem_pct = pct;
    }
}

fn mem_stats(sys: &System) -> (f64, f64, f64) {
    let used = sys.used_memory() as f64 / 1073741824.0;
    let total = sys.total_memory() as f64 / 1073741824.0;
    let pct = if total > 0.0 {
        (used / total) * 100.0
    } else {
        0.0
    };
    (used, total, pct)
}

fn disk_stats() -> (f64, f64, f64) {
    let disks = Disks::new_with_refreshed_list();
    let mut seen_devices = HashSet::new();
    let (mut total, mut avail) = (0u64, 0u64);

    for d in disks.list() {
        if d.total_space() == 0 {
            continue;
        }
        let fs_type = d.file_system().to_string_lossy().to_lowercase();
        if matches!(
            fs_type.as_str(),
            "squashfs" | "tmpfs" | "devtmpfs" | "overlay" | "proc" | "sysfs" | "efivarfs"
        ) {
            continue;
        }
        // Deduplicate bind mounts and subvolumes pointing to the same block device
        let dev_key = d.name().to_string_lossy().into_owned();
        if !dev_key.is_empty() && !seen_devices.insert(dev_key) {
            continue;
        }
        total += d.total_space();
        avail += d.available_space();
    }

    let used_gib = total.saturating_sub(avail) as f64 / 1073741824.0;
    let total_gib = total as f64 / 1073741824.0;
    let pct = if total_gib > 0.0 {
        (used_gib / total_gib) * 100.0
    } else {
        0.0
    };
    (used_gib, total_gib, pct)
}

fn format_uptime(secs: u64) -> String {
    let (days, rem) = (secs / 86400, secs % 86400);
    let (hours, mins) = (rem / 3600, (rem % 3600) / 60);
    match (days, hours) {
        (d, h) if d > 0 => format!("{}d {}h {}m", d, h, mins),
        (_, h) if h > 0 => format!("{}h {}m", h, mins),
        _ => format!("{}m", mins),
    }
}

fn map_distro_token(token: &str) -> Option<&'static str> {
    match token {
        "arch" | "cachyos" | "endeavouros" | "garuda" => Some("arch"),
        "ubuntu" | "pop" | "zorin" | "elementary" => Some("ubuntu"),
        "debian" | "raspbian" => Some("debian"),
        "fedora" | "nobara" | "bazzite" => Some("fedora"),
        "linuxmint" | "mint" => Some("linuxmint"),
        "manjaro" => Some("manjaro"),
        "nixos" => Some("nixos"),
        "opensuse" | "opensuse-tumbleweed" | "opensuse-leap" | "suse" => Some("opensuse"),
        "kali" => Some("kali"),
        "alpine" => Some("alpine"),
        "gentoo" => Some("gentoo"),
        "freebsd" => Some("freebsd"),
        _ => None,
    }
}

fn detect_distro_id() -> String {
    match env::consts::OS {
        "windows" => return "windows".into(),
        "macos" => return "macos".into(),
        "freebsd" => return "freebsd".into(),
        _ => {}
    }

    if let Ok(content) = fs::read_to_string("/etc/os-release") {
        let mut id_like = None;
        for line in content.lines() {
            if let Some(val) = line.strip_prefix("ID=") {
                let id = val.trim().trim_matches('"').to_lowercase();
                if let Some(mapped) = map_distro_token(&id) {
                    return mapped.into();
                }
            } else if let Some(val) = line.strip_prefix("ID_LIKE=") {
                id_like = Some(val.trim().trim_matches('"').to_lowercase());
            }
        }
        if let Some(likes) = id_like {
            for token in likes.split_whitespace() {
                if let Some(mapped) = map_distro_token(token) {
                    return mapped.into();
                }
            }
        }
    }
    "linux".into()
}

fn detect_shell() -> String {
    if cfg!(windows) {
        if env::var("MSYSTEM").is_ok() {
            return "Git Bash".into();
        }
        if env::var("NU_VERSION").is_ok() {
            return "Nushell".into();
        }
        if env::var("POWERSHELL_DISTRIBUTION_CHANNEL").is_ok() {
            return "PowerShell 7".into();
        }
        // cmd.exe normally sets PROMPT, whereas Windows PowerShell does not
        if env::var("PROMPT").is_ok() && env::var("PSExecutionPolicyPreference").is_err() {
            return env::var("ComSpec")
                .ok()
                .and_then(|p| p.rsplit('\\').next().map(String::from))
                .unwrap_or_else(|| "cmd.exe".into());
        }
        if env::var("PSModulePath").is_ok() {
            return "PowerShell".into();
        }
        return env::var("ComSpec")
            .ok()
            .and_then(|p| p.rsplit('\\').next().map(String::from))
            .unwrap_or_else(|| "cmd.exe".into());
    }

    env::var("SHELL")
        .ok()
        .and_then(|s| s.rsplit('/').next().map(String::from))
        .unwrap_or_else(|| "sh".into())
}

fn detect_terminal() -> String {
    if env::var("WT_SESSION").is_ok() {
        return "Windows Terminal".into();
    }
    if env::var("KITTY_WINDOW_ID").is_ok() {
        return "Kitty".into();
    }
    if env::var("WEZTERM_EXECUTABLE").is_ok() {
        return "WezTerm".into();
    }
    if env::var("GHOSTTY_RESOURCES_DIR").is_ok() {
        return "Ghostty".into();
    }
    if env::var("ALACRITTY_WINDOW_ID").is_ok() || env::var("ALACRITTY_LOG").is_ok() {
        return "Alacritty".into();
    }
    if env::var("ConEmuPID").is_ok() {
        return "ConEmu".into();
    }
    if let Ok(tp) = env::var("TERM_PROGRAM") {
        let trimmed = tp.trim();
        if !trimmed.is_empty() {
            return match trimmed {
                "vscode" => "VS Code".into(),
                "Apple_Terminal" => "Apple Terminal".into(),
                "iTerm.app" => "iTerm2".into(),
                other => other.to_string(),
            };
        }
    }
    if let Ok(te) = env::var("TERMINAL_EMULATOR") {
        if !te.trim().is_empty() {
            return te;
        }
    }
    if let Ok(term) = env::var("TERM") {
        if !term.trim().is_empty() {
            return term;
        }
    }
    if cfg!(windows) {
        return "Windows Console".into();
    }
    "Unknown".into()
}

fn detect_de_wm() -> String {
    if cfg!(windows) {
        return "Explorer (DWM)".into();
    }
    if cfg!(target_os = "macos") {
        return "Aqua (Quartz)".into();
    }
    env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| env::var("DESKTOP_SESSION"))
        .unwrap_or_else(|_| "TTY / Headless".into())
}

#[cfg(windows)]
fn detect_gpu_windows_registry() -> Option<String> {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let class_key = hklm
        .open_subkey(
            r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}",
        )
        .ok()?;

    let mut gpus: Vec<String> = Vec::new();
    for subkey_name in class_key.enum_keys().flatten() {
        if subkey_name.len() == 4 && subkey_name.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(subkey) = class_key.open_subkey(&subkey_name) {
                if let Ok(desc) = subkey.get_value::<String, _>("DriverDesc") {
                    let name = desc.trim().to_string();
                    if !name.is_empty() && !gpus.contains(&name) {
                        gpus.push(name);
                    }
                }
            }
        }
    }

    if gpus.len() > 1 {
        gpus.retain(|g| !g.eq_ignore_ascii_case("Microsoft Basic Display Adapter"));
    }

    if gpus.is_empty() {
        None
    } else {
        Some(gpus.join(", "))
    }
}

fn detect_gpu() -> String {
    #[cfg(windows)]
    if let Some(gpu) = detect_gpu_windows_registry() {
        return gpu;
    }

    if cfg!(windows) {
        if let Ok(out) = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name) -join ', '",
            ])
            .output()
        {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return s;
            }
        }
    } else if cfg!(target_os = "macos") {
        if let Ok(out) = Command::new("system_profiler")
            .arg("SPDisplaysDataType")
            .output()
        {
            let mut gpus = Vec::new();
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                if let Some(val) = line.trim().strip_prefix("Chipset Model:") {
                    let name = val.trim().to_string();
                    if !name.is_empty() && !gpus.contains(&name) {
                        gpus.push(name);
                    }
                }
            }
            if !gpus.is_empty() {
                return gpus.join(", ");
            }
        }
    } else if let Ok(out) = Command::new("lspci").output() {
        let mut gpus = Vec::new();
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if line.contains("VGA") || line.contains("3D") || line.contains("Display controller") {
                if let Some((_, raw)) = line.split_once(": ") {
                    let clean = raw
                        .split(" (rev ")
                        .next()
                        .unwrap_or(raw)
                        .trim()
                        .to_string();
                    if !clean.is_empty() && !gpus.contains(&clean) {
                        gpus.push(clean);
                    }
                }
            }
        }
        if !gpus.is_empty() {
            return gpus.join(", ");
        }
    }
    "Unknown GPU".into()
}
