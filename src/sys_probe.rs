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

        let cpus = sys.cpus();
        let cpu_brand = cpus
            .first()
            .map(|c| c.brand().trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unknown CPU".into());
        let cpu_cores = cpus.len();
        let cpu_usage = sys.global_cpu_usage();

        let gpu = detect_gpu();

        let (mem_used_gib, mem_total_gib, mem_pct) = mem_stats(sys);
        let (disk_used_gib, disk_total_gib, disk_pct) = disk_stats();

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
        let (used, total, pct) = mem_stats(sys);
        self.mem_used_gib = used;
        self.mem_total_gib = total;
        self.mem_pct = pct;
    }
}

fn mem_stats(sys: &System) -> (f64, f64, f64) {
    let used = sys.used_memory() as f64 / 1073741824.0;
    let total = sys.total_memory() as f64 / 1073741824.0;
    let pct = if total > 0.0 { (used / total) * 100.0 } else { 0.0 };
    (used, total, pct)
}

fn disk_stats() -> (f64, f64, f64) {
    let disks = Disks::new_with_refreshed_list();
    let (mut total, mut avail) = (0u64, 0u64);
    for d in disks.list() {
        total += d.total_space();
        avail += d.available_space();
    }
    let used_gib = total.saturating_sub(avail) as f64 / 1073741824.0;
    let total_gib = total as f64 / 1073741824.0;
    let pct = if total_gib > 0.0 { (used_gib / total_gib) * 100.0 } else { 0.0 };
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

fn detect_distro_id() -> String {
    match env::consts::OS {
        "windows" => return "windows".into(),
        "macos" => return "macos".into(),
        "freebsd" => return "freebsd".into(),
        _ => {}
    }

    if let Ok(content) = fs::read_to_string("/etc/os-release") {
        for line in content.lines() {
            if let Some(val) = line.strip_prefix("ID=") {
                let id = val.trim().trim_matches('"').to_lowercase();
                return match id.as_str() {
                    "arch" | "cachyos" | "endeavouros" => "arch",
                    "ubuntu" | "pop" => "ubuntu",
                    "debian" => "debian",
                    "fedora" => "fedora",
                    "linuxmint" | "mint" => "linuxmint",
                    "manjaro" => "manjaro",
                    "nixos" => "nixos",
                    "opensuse" | "opensuse-tumbleweed" | "opensuse-leap" => "opensuse",
                    "kali" => "kali",
                    "alpine" => "alpine",
                    "gentoo" => "gentoo",
                    "freebsd" => "freebsd",
                    _ => "linux",
                }
                .into();
            }
        }
    }
    "linux".into()
}

fn detect_shell() -> String {
    if cfg!(windows) {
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
    env::var("TERM_PROGRAM")
        .or_else(|_| env::var("TERMINAL_EMULATOR"))
        .or_else(|_| env::var("TERM"))
        .unwrap_or_else(|_| "Unknown".into())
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

fn detect_gpu() -> String {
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
        if let Ok(out) = Command::new("system_profiler").arg("SPDisplaysDataType").output() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                if let Some(val) = line.trim().strip_prefix("Chipset Model:") {
                    return val.trim().to_string();
                }
            }
        }
    } else if let Ok(out) = Command::new("lspci").output() {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            if line.contains("VGA") || line.contains("3D") {
                if let Some((_, name)) = line.split_once(": ") {
                    return name.trim().to_string();
                }
            }
        }
    }
    "Unknown GPU".into()
}
