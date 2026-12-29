use std::env;
use std::net::UdpSocket;
use std::path::Path;
use std::time::Duration;
use sysinfo::{Disks, System};

pub struct SysInfo {
    pub user: String,
    pub user_host: String,
    pub host_model: Option<String>,
    pub distro_id: String,
    pub os_name: String,
    pub kernel: String,
    pub uptime: String,
    pub shell: String,
    pub terminal: String,
    pub de_wm: String,
    pub cpu_brand: String,
    pub cpu_cores: usize,
    pub cpu_freq_ghz: Option<f64>,
    pub cpu_usage: Option<f64>,
    pub gpu: String,
    pub mem_used_gib: f64,
    pub mem_total_gib: f64,
    pub mem_pct: f64,
    pub swap_used_gib: f64,
    pub swap_total_gib: f64,
    pub swap_pct: f64,
    pub disk_used_gib: f64,
    pub disk_total_gib: f64,
    pub disk_pct: f64,
    pub local_ip: String,
}

impl SysInfo {
    pub fn collect(sys: &mut System, measure_cpu: bool) -> Self {
        const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

        sys.refresh_memory();
        sys.refresh_cpu_all();

        if measure_cpu {
            let wait = Duration::from_millis(200).max(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
            std::thread::sleep(wait);
            sys.refresh_cpu_usage();
        }

        let user = env::var("USER")
            .or_else(|_| env::var("USERNAME"))
            .unwrap_or_else(|_| "user".to_string());
        let host = System::host_name().unwrap_or_else(|| "localhost".to_string());
        let user_host = format!("{}@{}", user, host);

        let (distro_id, os_name) = detect_distro_and_os();
        let kernel = System::kernel_version().unwrap_or_else(|| "Unknown".to_string());
        let uptime = format_uptime(System::uptime());

        let cpus = sys.cpus();
        let cpu_cores = cpus.len();
        let cpu_brand = cpus
            .first()
            .map(|c| clean_cpu_brand(c.brand()))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unknown CPU".to_string());

        let max_mhz = cpus.iter().map(|c| c.frequency()).max().unwrap_or(0);
        let cpu_freq_ghz = if max_mhz > 0 {
            Some(max_mhz as f64 / 1000.0)
        } else {
            None
        };

        let cpu_usage = if measure_cpu && !cpus.is_empty() {
            let avg = cpus.iter().map(|c| c.cpu_usage() as f64).sum::<f64>() / cpus.len() as f64;
            Some(avg.clamp(0.0, 100.0))
        } else {
            None
        };

        let mem_total_gib = sys.total_memory() as f64 / GIB;
        let mem_used_gib = sys.used_memory() as f64 / GIB;
        let mem_pct = if mem_total_gib > 0.0 {
            (mem_used_gib / mem_total_gib) * 100.0
        } else {
            0.0
        };

        let swap_total_gib = sys.total_swap() as f64 / GIB;
        let swap_used_gib = sys.used_swap() as f64 / GIB;
        let swap_pct = if swap_total_gib > 0.0 {
            (swap_used_gib / swap_total_gib) * 100.0
        } else {
            0.0
        };

        let (disk_used_gib, disk_total_gib, disk_pct) = detect_primary_disk();

        Self {
            user,
            user_host,
            host_model: detect_host_model(),
            distro_id,
            os_name,
            kernel,
            uptime,
            shell: detect_shell(),
            terminal: detect_terminal(),
            de_wm: detect_de_wm(),
            cpu_brand,
            cpu_cores,
            cpu_freq_ghz,
            cpu_usage,
            gpu: detect_gpu(),
            mem_used_gib,
            mem_total_gib,
            mem_pct,
            swap_used_gib,
            swap_total_gib,
            swap_pct,
            disk_used_gib,
            disk_total_gib,
            disk_pct,
            local_ip: detect_local_ip(),
        }
    }

    pub fn refresh_live(&mut self, sys: &mut System) {
        const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

        sys.refresh_cpu_all();
        sys.refresh_memory();

        let cpus = sys.cpus();
        if !cpus.is_empty() {
            let avg = cpus.iter().map(|c| c.cpu_usage() as f64).sum::<f64>() / cpus.len() as f64;
            self.cpu_usage = Some(avg.clamp(0.0, 100.0));

            let max_mhz = cpus.iter().map(|c| c.frequency()).max().unwrap_or(0);
            if max_mhz > 0 {
                self.cpu_freq_ghz = Some(max_mhz as f64 / 1000.0);
            }
        }

        self.mem_total_gib = sys.total_memory() as f64 / GIB;
        self.mem_used_gib = sys.used_memory() as f64 / GIB;
        self.mem_pct = if self.mem_total_gib > 0.0 {
            (self.mem_used_gib / self.mem_total_gib) * 100.0
        } else {
            0.0
        };

        self.swap_total_gib = sys.total_swap() as f64 / GIB;
        self.swap_used_gib = sys.used_swap() as f64 / GIB;
        self.swap_pct = if self.swap_total_gib > 0.0 {
            (self.swap_used_gib / self.swap_total_gib) * 100.0
        } else {
            0.0
        };

        self.uptime = format_uptime(System::uptime());
    }
}

fn format_uptime(secs: u64) -> String {
    let days = secs / 86_400;
    let hours = (secs % 86_400) / 3_600;
    let mins = (secs % 3_600) / 60;
    let rem_secs = secs % 60;

    if days > 0 {
        format!("{}d {}h {}m", days, hours, mins)
    } else if hours > 0 {
        format!("{}h {}m {}s", hours, mins, rem_secs)
    } else if mins > 0 {
        format!("{}m {}s", mins, rem_secs)
    } else {
        format!("{}s", rem_secs)
    }
}

fn clean_cpu_brand(raw: &str) -> String {
    let cleaned = raw
        .replace("(R)", "")
        .replace("(TM)", "")
        .replace("CPU ", " ");
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn detect_local_ip() -> String {
    UdpSocket::bind("0.0.0.0:0")
        .and_then(|socket| {
            socket.connect("8.8.8.8:80")?;
            socket.local_addr()
        })
        .map(|addr| addr.ip().to_string())
        .unwrap_or_else(|_| "Offline".to_string())
}

fn detect_primary_disk() -> (f64, f64, f64) {
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    let disks = Disks::new_with_refreshed_list();
    let list = disks.list();

    let primary = if cfg!(target_os = "windows") {
        list.iter()
            .find(|d| {
                let mp = d.mount_point().to_string_lossy();
                mp.eq_ignore_ascii_case("C:\\") || mp.eq_ignore_ascii_case("C:/")
            })
            .or_else(|| list.iter().find(|d| d.total_space() > 0))
    } else {
        list.iter()
            .find(|d| d.mount_point() == Path::new("/"))
            .or_else(|| list.iter().find(|d| d.total_space() > 0))
    };

    if let Some(d) = primary {
        let total = d.total_space() as f64 / GIB;
        let avail = d.available_space() as f64 / GIB;
        let used = (total - avail).max(0.0);
        let pct = if total > 0.0 {
            (used / total) * 100.0
        } else {
            0.0
        };
        (used, total, pct)
    } else {
        (0.0, 0.0, 0.0)
    }
}

fn is_placeholder(s: &str) -> bool {
    let lower = s.trim().to_lowercase();
    lower.is_empty()
        || lower.contains("to be filled")
        || lower.contains("default string")
        || lower == "system product name"
        || lower == "system manufacturer"
        || lower == "not specified"
        || lower == "none"
        || lower == "n/a"
}

fn clean_host_model(vendor: &str, product: &str) -> Option<String> {
    let v = if is_placeholder(vendor) { "" } else { vendor.trim() };
    let p = if is_placeholder(product) { "" } else { product.trim() };

    let combined = match (v.is_empty(), p.is_empty()) {
        (true, true) => return None,
        (true, false) => p.to_string(),
        (false, true) => v.to_string(),
        (false, false) => {
            if p.to_lowercase().starts_with(&v.to_lowercase()) {
                p.to_string()
            } else {
                format!("{} {}", v, p)
            }
        }
    };

    Some(combined.split_whitespace().collect::<Vec<_>>().join(" "))
}

#[cfg(target_os = "windows")]
fn detect_host_model() -> Option<String> {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let bios = hklm
        .open_subkey("HARDWARE\\DESCRIPTION\\System\\BIOS")
        .ok()?;
    let vendor: String = bios.get_value("SystemManufacturer").unwrap_or_default();
    let product: String = bios.get_value("SystemProductName").unwrap_or_default();
    clean_host_model(&vendor, &product)
}

#[cfg(target_os = "linux")]
fn detect_host_model() -> Option<String> {
    use std::fs;

    let vendor = fs::read_to_string("/sys/devices/virtual/dmi/id/sys_vendor").unwrap_or_default();
    let product =
        fs::read_to_string("/sys/devices/virtual/dmi/id/product_name").unwrap_or_default();

    clean_host_model(&vendor, &product).or_else(|| {
        let dt = fs::read_to_string("/proc/device-tree/model").ok()?;
        clean_host_model("", dt.trim_end_matches('\0'))
    })
}

#[cfg(target_os = "macos")]
fn detect_host_model() -> Option<String> {
    use std::process::Command;

    let out = Command::new("sysctl").args(["-n", "hw.model"]).output().ok()?;
    let model = String::from_utf8_lossy(&out.stdout);
    clean_host_model("", &model)
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn detect_host_model() -> Option<String> {
    clean_host_model("", "")
}

#[cfg(target_os = "windows")]
fn detect_distro_and_os() -> (String, String) {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;

    let arch = env::consts::ARCH;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    if let Ok(cv) = hklm.open_subkey("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion") {
        let mut product: String = cv
            .get_value("ProductName")
            .unwrap_or_else(|_| "Windows".to_string());
        let build_str: String = cv.get_value("CurrentBuildNumber").unwrap_or_default();
        let build: u32 = build_str.parse().unwrap_or(0);
        if build >= 22000 && product.contains("Windows 10") {
            product = product.replace("Windows 10", "Windows 11");
        }
        let display_ver: String = cv.get_value("DisplayVersion").unwrap_or_default();
        let name = if display_ver.is_empty() {
            format!("{} ({})", product, arch)
        } else {
            format!("{} {} ({})", product, display_ver, arch)
        };
        return ("windows".to_string(), name);
    }

    let fallback = System::long_os_version().unwrap_or_else(|| "Windows".to_string());
    ("windows".to_string(), format!("{} ({})", fallback, arch))
}

#[cfg(target_os = "linux")]
fn detect_distro_and_os() -> (String, String) {
    use std::fs;

    let arch = env::consts::ARCH;
    let mut id = String::new();
    let mut pretty = String::new();

    if let Ok(content) = fs::read_to_string("/etc/os-release") {
        for line in content.lines() {
            if let Some(val) = line.strip_prefix("ID=") {
                id = val.trim_matches('"').trim_matches('\'').to_lowercase();
            } else if let Some(val) = line.strip_prefix("PRETTY_NAME=") {
                pretty = val.trim_matches('"').trim_matches('\'').to_string();
            }
        }
    }

    if id.is_empty() {
        id = System::distribution_id().to_lowercase();
    }
    if pretty.is_empty() {
        pretty = System::long_os_version().unwrap_or_else(|| "Linux".to_string());
    }

    (id, format!("{} ({})", pretty, arch))
}

#[cfg(target_os = "macos")]
fn detect_distro_and_os() -> (String, String) {
    let arch = env::consts::ARCH;
    let ver = System::os_version().unwrap_or_default();
    let name = if ver.is_empty() {
        format!("macOS ({})", arch)
    } else {
        format!("macOS {} ({})", ver, arch)
    };
    ("macos".to_string(), name)
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn detect_distro_and_os() -> (String, String) {
    let arch = env::consts::ARCH;
    let id = System::distribution_id().to_lowercase();
    let name = System::long_os_version().unwrap_or_else(|| "Unknown OS".to_string());
    (id, format!("{} ({})", name, arch))
}

fn detect_shell() -> String {
    if let Ok(shell) = env::var("SHELL") {
        if let Some(name) = Path::new(&shell).file_name().and_then(|n| n.to_str()) {
            if !name.is_empty() {
                return name.to_string();
            }
        }
    }

    if cfg!(target_os = "windows") {
        if env::var("PSModulePath").is_ok() && env::var("PROMPT").is_err() {
            return "PowerShell".to_string();
        }
        if let Ok(comspec) = env::var("COMSPEC") {
            if let Some(name) = Path::new(&comspec).file_name().and_then(|n| n.to_str()) {
                return name.to_string();
            }
        }
        return "PowerShell".to_string();
    }

    "sh".to_string()
}

fn detect_terminal() -> String {
    if env::var("WT_SESSION").is_ok() {
        return "Windows Terminal".to_string();
    }
    if let Ok(tp) = env::var("TERM_PROGRAM") {
        if !tp.is_empty() {
            return match tp.as_str() {
                "Apple_Terminal" => "Apple Terminal".to_string(),
                "iTerm.app" => "iTerm2".to_string(),
                "vscode" => "VS Code".to_string(),
                other => other.to_string(),
            };
        }
    }
    if env::var("KITTY_WINDOW_ID").is_ok() {
        return "Kitty".to_string();
    }
    if env::var("ALACRITTY_SOCKET").is_ok() || env::var("ALACRITTY_LOG").is_ok() {
        return "Alacritty".to_string();
    }
    if env::var("KONSOLE_VERSION").is_ok() {
        return "Konsole".to_string();
    }
    if env::var("GNOME_TERMINAL_SCREEN").is_ok() {
        return "GNOME Terminal".to_string();
    }
    if let Ok(term) = env::var("TERM") {
        if !term.is_empty() {
            return term;
        }
    }

    if cfg!(target_os = "windows") {
        "Windows Console".to_string()
    } else {
        "Unknown".to_string()
    }
}

fn detect_de_wm() -> String {
    if cfg!(target_os = "windows") {
        return "Fluent / DWM".to_string();
    }
    if cfg!(target_os = "macos") {
        return "Aqua / Quartz".to_string();
    }

    for var in ["XDG_CURRENT_DESKTOP", "DESKTOP_SESSION"] {
        if let Ok(val) = env::var(var) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    if env::var("WAYLAND_DISPLAY").is_ok() {
        return "Wayland".to_string();
    }
    if env::var("DISPLAY").is_ok() {
        return "X11".to_string();
    }
    "TTY".to_string()
}

#[cfg(target_os = "windows")]
fn detect_gpu() -> String {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let class_path =
        "SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}";

    let mut gpus: Vec<String> = Vec::new();
    if let Ok(class_key) = hklm.open_subkey(class_path) {
        for sub_name in class_key.enum_keys().flatten() {
            if sub_name.len() != 4 || !sub_name.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if let Ok(sub) = class_key.open_subkey(&sub_name) {
                if let Ok(desc) = sub.get_value::<String, _>("DriverDesc") {
                    let trimmed = desc.trim().to_string();
                    if !trimmed.is_empty() && !gpus.contains(&trimmed) {
                        gpus.push(trimmed);
                    }
                }
            }
        }
    }

    let real: Vec<String> = gpus
        .iter()
        .filter(|g| !g.to_lowercase().contains("microsoft basic display"))
        .cloned()
        .collect();

    let chosen = if real.is_empty() { gpus } else { real };
    if chosen.is_empty() {
        "Unknown GPU".to_string()
    } else {
        chosen.into_iter().take(2).collect::<Vec<_>>().join(", ")
    }
}

#[cfg(target_os = "linux")]
fn detect_gpu() -> String {
    use std::process::Command;

    if let Ok(out) = Command::new("lspci").output() {
        let stdout = String::from_utf8_lossy(&out.stdout);
        let mut gpus: Vec<String> = Vec::new();
        for line in stdout.lines() {
            if line.contains("VGA compatible controller")
                || line.contains("3D controller")
                || line.contains("Display controller")
            {
                if let Some((_, rest)) = line.split_once(": ") {
                    let cleaned = rest
                        .split(" (rev ")
                        .next()
                        .unwrap_or(rest)
                        .trim()
                        .to_string();
                    if !cleaned.is_empty() && !gpus.contains(&cleaned) {
                        gpus.push(cleaned);
                    }
                }
            }
        }
        if !gpus.is_empty() {
            return gpus.into_iter().take(2).collect::<Vec<_>>().join(", ");
        }
    }

    "Integrated / Unknown".to_string()
}

#[cfg(target_os = "macos")]
fn detect_gpu() -> String {
    use std::process::Command;

    if let Ok(out) = Command::new("system_profiler")
        .arg("SPDisplaysDataType")
        .output()
    {
        let stdout = String::from_utf8_lossy(&out.stdout);
        let mut gpus: Vec<String> = Vec::new();
        for line in stdout.lines() {
            if let Some((_, val)) = line.split_once("Chipset Model:") {
                let cleaned = val.trim().to_string();
                if !cleaned.is_empty() && !gpus.contains(&cleaned) {
                    gpus.push(cleaned);
                }
            }
        }
        if !gpus.is_empty() {
            return gpus.into_iter().take(2).collect::<Vec<_>>().join(", ");
        }
    }

    "Apple Silicon / Integrated".to_string()
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn detect_gpu() -> String {
    "Unknown GPU".to_string()
}