use std::env;
use std::fs;
use std::process::Command;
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
    pub cpu_usage: f32,
    pub gpu: String,
    pub mem_used_gib: f64,
    pub mem_total_gib: f64,
    pub mem_pct: f64,
    pub disk_used_gib: f64,
    pub disk_total_gib: f64,
    pub disk_pct: f64,
}

impl SysInfo {
    pub fn collect(sys: &mut System) -> Self {
        sys.refresh_cpu_usage();
        sys.refresh_memory();

        let user = env::var("USER")
            .or_else(|_| env::var("USERNAME"))
            .unwrap_or_else(|_| "user".into());
        let host = System::host_name().unwrap_or_else(|| "localhost".into());

        let (os_name, distro_id) = detect_os();
        let kernel = System::kernel_version().unwrap_or_else(|| "Unknown".into());
        let uptime = format_uptime(System::uptime());
        let shell = detect_shell();
        let terminal = detect_terminal();
        let de_wm = detect_de_wm();

        let cpus = sys.cpus();
        let cpu_cores = cpus.len();
        let cpu_brand = cpus
            .first()
            .map(|c| c.brand().trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unknown CPU".into());
        let cpu_usage = sys.global_cpu_usage();

        let gpu = detect_gpu();

        let mem_total_gib = sys.total_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
        let mem_used_gib = sys.used_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
        let mem_pct = if mem_total_gib > 0.0 {
            (mem_used_gib / mem_total_gib) * 100.0
        } else {
            0.0
        };

        let (disk_used_gib, disk_total_gib, disk_pct) = detect_root_disk();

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
        self.cpu_usage = sys.global_cpu_usage();
        self.uptime = format_uptime(System::uptime());
        self.mem_total_gib = sys.total_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
        self.mem_used_gib = sys.used_memory() as f64 / 1024.0 / 1024.0 / 1024.0;
        self.mem_pct = if self.mem_total_gib > 0.0 {
            (self.mem_used_gib / self.mem_total_gib) * 100.0
        } else {
            0.0
        };
    }
}

fn detect_os() -> (String, String) {
    if cfg!(target_os = "linux") {
        if let Ok(content) = fs::read_to_string("/etc/os-release") {
            let mut pretty = None;
            let mut id = None;
            for line in content.lines() {
                if let Some(val) = line.strip_prefix("PRETTY_NAME=") {
                    pretty = Some(val.trim_matches('"').to_string());
                } else if let Some(val) = line.strip_prefix("ID=") {
                    id = Some(val.trim_matches('"').to_lowercase());
                }
            }
            return (
                pretty.unwrap_or_else(|| "Linux".into()),
                id.unwrap_or_else(|| "linux".into()),
            );
        }
        return ("Linux".into(), "linux".into());
    }
    if cfg!(target_os = "macos") {
        let ver = System::long_os_version().unwrap_or_else(|| "macOS".into());
        return (ver, "macos".into());
    }
    if cfg!(target_os = "windows") {
        let ver = System::long_os_version().unwrap_or_else(|| "Windows".into());
        return (ver, "windows".into());
    }
    (
        System::long_os_version().unwrap_or_else(|| "Unknown OS".into()),
        "linux".into(),
    )
}

fn format_uptime(secs: u64) -> String {
    let days = secs / 86400;
    let hours = (secs % 86400) / 3600;
    let mins = (secs % 3600) / 60;
    let mut parts = Vec::new();
    if days > 0 {
        parts.push(format!("{}d", days));
    }
    if hours > 0 {
        parts.push(format!("{}h", hours));
    }
    parts.push(format!("{}m", mins));
    parts.join(" ")
}

fn detect_shell() -> String {
    if let Ok(sh) = env::var("SHELL") {
        if let Some(name) = sh.rsplit('/').next() {
            return name.to_string();
        }
    }
    if cfg!(target_os = "windows") {
        if env::var("PSModulePath").is_ok() {
            return "PowerShell".into();
        }
        return "cmd.exe".into();
    }
    "Unknown".into()
}

fn detect_terminal() -> String {
    if env::var("KITTY_WINDOW_ID").is_ok() {
        return "Kitty".into();
    }
    if env::var("WT_SESSION").is_ok() {
        return "Windows Terminal".into();
    }
    if let Ok(tp) = env::var("TERM_PROGRAM") {
        if !tp.is_empty() {
            return tp;
        }
    }
    env::var("TERM").unwrap_or_else(|_| "Unknown".into())
}

fn detect_de_wm() -> String {
    if cfg!(target_os = "macos") {
        return "Aqua / Quartz".into();
    }
    if cfg!(target_os = "windows") {
        return "Desktop Window Manager".into();
    }
    env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| env::var("DESKTOP_SESSION"))
        .or_else(|_| env::var("WAYLAND_DISPLAY").map(|_| "Wayland".into()))
        .unwrap_or_else(|_| "TTY / Unknown".into())
}

fn detect_gpu() -> String {
    #[cfg(target_os = "linux")]
    {
        if let Ok(out) = Command::new("lspci").output() {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                if line.contains("VGA compatible controller") || line.contains("3D controller") {
                    if let Some(desc) = line.splitn(3, ':').nth(2) {
                        return desc.trim().to_string();
                    }
                }
            }
        }
        if let Ok(entries) = fs::read_dir("/sys/class/drm") {
            for entry in entries.flatten() {
                let vendor_path = entry.path().join("device/vendor");
                if let Ok(vendor) = fs::read_to_string(vendor_path) {
                    return match vendor.trim() {
                        "0x10de" => "NVIDIA GPU".into(),
                        "0x1002" => "AMD Radeon GPU".into(),
                        "0x8086" => "Intel Graphics".into(),
                        _ => continue,
                    };
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(out) = Command::new("system_profiler")
            .arg("SPDisplaysDataType")
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines() {
                if let Some(val) = line.trim().strip_prefix("Chipset Model:") {
                    return val.trim().to_string();
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        if let Ok(out) = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-CimInstance Win32_VideoController | Select-Object -First 1 -ExpandProperty Name)",
            ])
            .output()
        {
            let gpu = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !gpu.is_empty() {
                return gpu;
            }
        }
    }

    "Unknown GPU".into()
}

fn detect_root_disk() -> (f64, f64, f64) {
    let disks = Disks::new_with_refreshed_list();
    let target = if cfg!(target_os = "windows") {
        "C:\\"
    } else {
        "/"
    };

    let disk = disks
        .iter()
        .find(|d| d.mount_point().to_string_lossy() == target)
        .or_else(|| disks.iter().next());

    if let Some(d) = disk {
        let total = d.total_space() as f64 / 1024.0 / 1024.0 / 1024.0;
        let avail = d.available_space() as f64 / 1024.0 / 1024.0 / 1024.0;
        let used = (total - avail).max(0.0);
        let pct = if total > 0.0 {
            (used / total) * 100.0
        } else {
            0.0
        };
        return (used, total, pct);
    }
    (0.0, 0.0, 0.0)
}
