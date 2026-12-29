use std::env;
use std::fs;
use std::net::UdpSocket;
use std::path::Path;
use std::time::Duration;
use sysinfo::{Disks, System};

#[derive(Clone, Debug)]
pub struct DiskSummary {
    pub mount: String,
    pub fs_type: String,
    pub used_gib: f64,
    pub total_gib: f64,
    pub pct: f64,
    pub total_drives: usize,
    pub combined_total_gib: f64,
}

#[derive(Clone, Debug)]
pub struct SysInfo {
    pub user: String,
    pub user_host: String,
    pub distro_id: String,
    pub os_name: String,
    pub arch: String,
    pub host_model: Option<String>,
    pub bios_info: Option<String>,
    pub kernel: String,
    pub uptime: String,
    pub locale: Option<String>,
    pub timezone: Option<String>,
    pub shell: String,
    pub terminal: String,
    pub de_wm: String,
    pub theme: Option<String>,
    pub display: Option<String>,
    pub packages: Option<String>,
    pub cpu_brand: String,
    pub cpu_physical_cores: Option<usize>,
    pub cpu_logical_cores: usize,
    pub cpu_freq_ghz: Option<f64>,
    pub cpu_usage: Option<f64>,
    pub gpu: String,
    pub battery: Option<String>,
    pub mem_used_gib: f64,
    pub mem_avail_gib: f64,
    pub mem_total_gib: f64,
    pub mem_pct: f64,
    pub swap_used_gib: f64,
    pub swap_total_gib: f64,
    pub swap_pct: f64,
    pub disk: DiskSummary,
    pub local_ip: String,
}

impl SysInfo {
    pub fn collect(sys: &mut System, measure_cpu: bool) -> Self {
        const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

        let (
            (distro_id, os_name, kernel, host_model, bios_info, theme),
            disk,
            (gpu, display),
            local_ip,
            packages,
            battery,
            (user, user_host, shell, terminal, de_wm, locale, timezone),
        ) = std::thread::scope(|s| {
            // Overlap system probes with the CPU usage sample window
            let h_os = s.spawn(collect_os_bundle);
            let h_disk = s.spawn(detect_disk_summary);
            let h_gfx = s.spawn(detect_gpu_and_display);
            let h_ip = s.spawn(detect_local_ip);
            let h_pkg = s.spawn(detect_packages);
            let h_bat = s.spawn(detect_battery);
            let h_env = s.spawn(|| {
                let user = env::var("USER")
                    .or_else(|_| env::var("USERNAME"))
                    .unwrap_or_else(|_| "user".to_string());
                let host = System::host_name().unwrap_or_else(|| "localhost".to_string());
                let user_host = format!("{}@{}", user, host);
                (
                    user,
                    user_host,
                    detect_shell(),
                    detect_terminal(),
                    detect_de_wm(),
                    detect_locale(),
                    detect_timezone(),
                )
            });

            sys.refresh_memory();
            sys.refresh_cpu_all();
            if measure_cpu {
                let wait = Duration::from_millis(180).max(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
                std::thread::sleep(wait);
                sys.refresh_cpu_usage();
            }

            (
                h_os.join().unwrap_or_else(|_| fallback_os_bundle()),
                h_disk.join().unwrap_or_else(|_| DiskSummary {
                    mount: "/".to_string(),
                    fs_type: String::new(),
                    used_gib: 0.0,
                    total_gib: 0.0,
                    pct: 0.0,
                    total_drives: 0,
                    combined_total_gib: 0.0,
                }),
                h_gfx
                    .join()
                    .unwrap_or_else(|_| ("Unknown GPU".to_string(), None)),
                h_ip.join().unwrap_or_else(|_| "Offline".to_string()),
                h_pkg.join().unwrap_or(None),
                h_bat.join().unwrap_or(None),
                h_env.join().unwrap_or_else(|_| {
                    (
                        "user".into(),
                        "user@localhost".into(),
                        "sh".into(),
                        "Unknown".into(),
                        "Unknown".into(),
                        None,
                        None,
                    )
                }),
            )
        });

        let cpus = sys.cpus();
        let cpu_logical_cores = cpus.len();
        let cpu_physical_cores = sys.physical_core_count();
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
        let mem_avail_gib = sys.available_memory() as f64 / GIB;
        let mem_pct = pct_of(mem_used_gib, mem_total_gib);

        let swap_total_gib = sys.total_swap() as f64 / GIB;
        let swap_used_gib = sys.used_swap() as f64 / GIB;
        let swap_pct = pct_of(swap_used_gib, swap_total_gib);

        Self {
            user,
            user_host,
            distro_id,
            os_name,
            arch: env::consts::ARCH.to_string(),
            host_model,
            bios_info,
            kernel,
            uptime: format_uptime(System::uptime()),
            locale,
            timezone,
            shell,
            terminal,
            de_wm,
            theme,
            display,
            packages,
            cpu_brand,
            cpu_physical_cores,
            cpu_logical_cores,
            cpu_freq_ghz,
            cpu_usage,
            gpu,
            battery,
            mem_used_gib,
            mem_avail_gib,
            mem_total_gib,
            mem_pct,
            swap_used_gib,
            swap_total_gib,
            swap_pct,
            disk,
            local_ip,
        }
    }

    pub fn refresh_live(&mut self, sys: &mut System) {
        const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

        sys.refresh_cpu_usage();
        sys.refresh_cpu_frequency();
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
        self.mem_avail_gib = sys.available_memory() as f64 / GIB;
        self.mem_pct = pct_of(self.mem_used_gib, self.mem_total_gib);

        self.swap_total_gib = sys.total_swap() as f64 / GIB;
        self.swap_used_gib = sys.used_swap() as f64 / GIB;
        self.swap_pct = pct_of(self.swap_used_gib, self.swap_total_gib);

        self.uptime = format_uptime(System::uptime());
    }
}

#[inline]
fn pct_of(used: f64, total: f64) -> f64 {
    if total > 0.0 {
        ((used / total) * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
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
    let stripped = raw.replace("(R)", "").replace("(TM)", "");

    stripped
        .split_whitespace()
        .filter(|tok| {
            if tok.eq_ignore_ascii_case("CPU") || tok.eq_ignore_ascii_case("Processor") {
                return false;
            }
            if let Some(prefix) = tok.strip_suffix("-Core") {
                !prefix.chars().all(|c| c.is_ascii_digit())
            } else {
                true
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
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

fn format_mount_label(raw: &str) -> String {
    if raw == "/" {
        return "/".to_string();
    }
    let trimmed = raw.trim_end_matches(['\\', '/']);
    if trimmed.is_empty() {
        "/".to_string()
    } else {
        trimmed.to_string()
    }
}

fn detect_disk_summary() -> DiskSummary {
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    let disks = Disks::new_with_refreshed_list();
    let list = disks.list();

    let mut seen_devices: Vec<String> = Vec::new();
    let mut total_drives = 0usize;
    let mut combined_total_gib = 0.0f64;

    for d in list {
        if d.total_space() == 0 {
            continue;
        }
        let dev = d.name().to_string_lossy().to_string();
        let key = if dev.is_empty() {
            d.mount_point().to_string_lossy().to_string()
        } else {
            dev
        };
        if !seen_devices.contains(&key) {
            seen_devices.push(key);
            total_drives += 1;
            combined_total_gib += d.total_space() as f64 / GIB;
        }
    }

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
        let total_gib = d.total_space() as f64 / GIB;
        let avail_gib = d.available_space() as f64 / GIB;
        let used_gib = (total_gib - avail_gib).max(0.0);
        let pct = pct_of(used_gib, total_gib);
        let mount = format_mount_label(&d.mount_point().to_string_lossy());
        let fs_type = d.file_system().to_string_lossy().to_string();
        DiskSummary {
            mount,
            fs_type,
            used_gib,
            total_gib,
            pct,
            total_drives,
            combined_total_gib,
        }
    } else {
        DiskSummary {
            mount: "/".to_string(),
            fs_type: String::new(),
            used_gib: 0.0,
            total_gib: 0.0,
            pct: 0.0,
            total_drives,
            combined_total_gib,
        }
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

fn clean_pair(vendor: &str, product: &str) -> Option<String> {
    let v = if is_placeholder(vendor) {
        ""
    } else {
        vendor.trim()
    };
    let p = if is_placeholder(product) {
        ""
    } else {
        product.trim()
    };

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

type OsBundle = (
    String,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
);

fn fallback_os_bundle() -> OsBundle {
    (
        System::distribution_id().to_lowercase(),
        System::long_os_version().unwrap_or_else(|| "Unknown OS".to_string()),
        System::kernel_version().unwrap_or_else(|| "Unknown".to_string()),
        None,
        None,
        None,
    )
}

#[cfg(target_os = "windows")]
fn collect_os_bundle() -> OsBundle {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::RegKey;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let mut os_name = System::long_os_version().unwrap_or_else(|| "Windows".to_string());
    let mut kernel = System::kernel_version().unwrap_or_else(|| "Unknown".to_string());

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
        os_name = if display_ver.is_empty() {
            format!("{} ({})", product, env::consts::ARCH)
        } else {
            format!("{} {} ({})", product, display_ver, env::consts::ARCH)
        };

        let ubr: u32 = cv.get_value("UBR").unwrap_or(0);
        if build > 0 {
            kernel = if ubr > 0 {
                format!("WIN32_NT 10.0.{}.{}", build, ubr)
            } else {
                format!("WIN32_NT 10.0.{}", build)
            };
        }
    }

    let (host_model, bios_info) = hklm
        .open_subkey("HARDWARE\\DESCRIPTION\\System\\BIOS")
        .map(|bios| {
            let vendor: String = bios.get_value("SystemManufacturer").unwrap_or_default();
            let product: String = bios.get_value("SystemProductName").unwrap_or_default();
            let bv: String = bios.get_value("BIOSVersion").unwrap_or_default();
            let bd: String = bios.get_value("BIOSReleaseDate").unwrap_or_default();
            let b_str = if !is_placeholder(&bv) {
                if !is_placeholder(&bd) {
                    Some(format!("{} ({})", bv.trim(), bd.trim()))
                } else {
                    Some(bv.trim().to_string())
                }
            } else {
                None
            };
            (clean_pair(&vendor, &product), b_str)
        })
        .unwrap_or((None, None));

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let theme = hkcu
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize")
        .ok()
        .and_then(|k| {
            let apps: u32 = k.get_value("AppsUseLightTheme").ok()?;
            let sys_t: u32 = k.get_value("SystemUsesLightTheme").unwrap_or(apps);
            Some(format!(
                "System: {}, Apps: {}",
                if sys_t == 0 { "Dark" } else { "Light" },
                if apps == 0 { "Dark" } else { "Light" }
            ))
        });

    (
        "windows".to_string(),
        os_name,
        kernel,
        host_model,
        bios_info,
        theme,
    )
}

#[cfg(target_os = "linux")]
fn collect_os_bundle() -> OsBundle {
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
    let os_name = format!("{} ({})", pretty, env::consts::ARCH);
    let kernel = System::kernel_version().unwrap_or_else(|| "Unknown".to_string());

    let vendor = fs::read_to_string("/sys/devices/virtual/dmi/id/sys_vendor").unwrap_or_default();
    let product =
        fs::read_to_string("/sys/devices/virtual/dmi/id/product_name").unwrap_or_default();
    let host_model = clean_pair(&vendor, &product).or_else(|| {
        let dt = fs::read_to_string("/proc/device-tree/model").ok()?;
        clean_pair("", dt.trim_end_matches('\0'))
    });

    let bv = fs::read_to_string("/sys/devices/virtual/dmi/id/bios_version").unwrap_or_default();
    let bd = fs::read_to_string("/sys/devices/virtual/dmi/id/bios_date").unwrap_or_default();
    let bios_info = if !is_placeholder(&bv) {
        if !is_placeholder(&bd) {
            Some(format!("{} ({})", bv.trim(), bd.trim()))
        } else {
            Some(bv.trim().to_string())
        }
    } else {
        None
    };

    let theme = env::var("GTK_THEME").ok().filter(|s| !s.trim().is_empty());

    (id, os_name, kernel, host_model, bios_info, theme)
}

#[cfg(target_os = "macos")]
fn collect_os_bundle() -> OsBundle {
    use std::process::Command;

    let ver = System::os_version().unwrap_or_default();
    let os_name = if ver.is_empty() {
        format!("macOS ({})", env::consts::ARCH)
    } else {
        format!("macOS {} ({})", ver, env::consts::ARCH)
    };
    let kernel = System::kernel_version().unwrap_or_else(|| "Unknown".to_string());
    let host_model = Command::new("sysctl")
        .args(["-n", "hw.model"])
        .output()
        .ok()
        .and_then(|o| clean_pair("", &String::from_utf8_lossy(&o.stdout)));

    let theme = Command::new("defaults")
        .args(["read", "-g", "AppleInterfaceStyle"])
        .output()
        .ok()
        .map(|o| {
            if String::from_utf8_lossy(&o.stdout)
                .trim()
                .eq_ignore_ascii_case("dark")
            {
                "Dark".to_string()
            } else {
                "Light".to_string()
            }
        });

    (
        "macos".to_string(),
        os_name,
        kernel,
        host_model,
        None,
        theme,
    )
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn collect_os_bundle() -> OsBundle {
    fallback_os_bundle()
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
    let ver = env::var("TERM_PROGRAM_VERSION")
        .ok()
        .filter(|v| !v.is_empty());
    let base = if env::var("WT_SESSION").is_ok() {
        "Windows Terminal".to_string()
    } else if let Ok(tp) = env::var("TERM_PROGRAM") {
        if !tp.is_empty() {
            match tp.as_str() {
                "Apple_Terminal" => "Apple Terminal".to_string(),
                "iTerm.app" => "iTerm2".to_string(),
                "vscode" => "VS Code".to_string(),
                other => other.to_string(),
            }
        } else {
            "Unknown".to_string()
        }
    } else if env::var("KITTY_WINDOW_ID").is_ok() {
        "Kitty".to_string()
    } else if env::var("ALACRITTY_SOCKET").is_ok() || env::var("ALACRITTY_LOG").is_ok() {
        "Alacritty".to_string()
    } else if env::var("KONSOLE_VERSION").is_ok() {
        "Konsole".to_string()
    } else if env::var("GNOME_TERMINAL_SCREEN").is_ok() {
        "GNOME Terminal".to_string()
    } else if let Ok(term) = env::var("TERM") {
        if !term.is_empty() {
            term
        } else {
            "Unknown".to_string()
        }
    } else if cfg!(target_os = "windows") {
        "Windows Console".to_string()
    } else {
        "Unknown".to_string()
    };

    if let Some(v) = ver {
        format!("{} {}", base, v)
    } else {
        base
    }
}

fn detect_de_wm() -> String {
    if cfg!(target_os = "windows") {
        return "Desktop Window Manager (Fluent)".to_string();
    }
    if cfg!(target_os = "macos") {
        return "Aqua / Quartz".to_string();
    }
    let session = env::var("XDG_SESSION_TYPE")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    for var in ["XDG_CURRENT_DESKTOP", "DESKTOP_SESSION"] {
        if let Ok(val) = env::var(var) {
            let trimmed = val.trim();
            if !trimmed.is_empty() {
                return if let Some(st) = session {
                    format!("{} ({})", trimmed, st)
                } else {
                    trimmed.to_string()
                };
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

fn detect_locale() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::HKEY_CURRENT_USER;
        use winreg::RegKey;
        if let Ok(k) = RegKey::predef(HKEY_CURRENT_USER).open_subkey("Control Panel\\International")
        {
            if let Ok(name) = k.get_value::<String, _>("LocaleName") {
                let t = name.trim();
                if !t.is_empty() {
                    return Some(t.to_string());
                }
            }
        }
    }
    for var in ["LC_ALL", "LC_CTYPE", "LANG"] {
        if let Ok(val) = env::var(var) {
            let t = val.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    None
}

fn detect_timezone() -> Option<String> {
    if let Ok(tz) = env::var("TZ") {
        let t = tz.trim();
        if !t.is_empty() {
            return Some(t.to_string());
        }
    }
    #[cfg(target_os = "windows")]
    {
        use winreg::enums::HKEY_LOCAL_MACHINE;
        use winreg::RegKey;
        if let Ok(k) = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey("SYSTEM\\CurrentControlSet\\Control\\TimeZoneInformation")
        {
            if let Ok(name) = k.get_value::<String, _>("TimeZoneKeyName") {
                let t = name.trim();
                if !t.is_empty() {
                    return Some(t.to_string());
                }
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(tz) = fs::read_to_string("/etc/timezone") {
            let t = tz.trim();
            if !t.is_empty() {
                return Some(t.to_string());
            }
        }
    }
    None
}

#[allow(dead_code)]
fn count_dir_entries(path: &Path) -> usize {
    fs::read_dir(path)
        .map(|rd| rd.filter_map(Result::ok).count())
        .unwrap_or(0)
}

fn detect_packages() -> Option<String> {
    let mut parts: Vec<String> = Vec::new();

    #[cfg(target_os = "windows")]
    {
        if let Ok(profile) = env::var("USERPROFILE") {
            let scoop = Path::new(&profile).join("scoop").join("apps");
            if scoop.is_dir() {
                let n = count_dir_entries(&scoop).saturating_sub(1);
                if n > 0 {
                    parts.push(format!("{} (scoop)", n));
                }
            }
            let cargo_bin = Path::new(&profile).join(".cargo").join("bin");
            if cargo_bin.is_dir() {
                let n = count_dir_entries(&cargo_bin);
                if n > 0 {
                    parts.push(format!("{} (cargo)", n));
                }
            }
        }
        if let Ok(local) = env::var("LOCALAPPDATA") {
            let winget = Path::new(&local)
                .join("Microsoft")
                .join("WinGet")
                .join("Packages");
            if winget.is_dir() {
                let n = count_dir_entries(&winget);
                if n > 0 {
                    parts.push(format!("{} (winget)", n));
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        let pacman = Path::new("/var/lib/pacman/local");
        if pacman.is_dir() {
            let n = count_dir_entries(pacman).saturating_sub(1);
            if n > 0 {
                parts.push(format!("{} (pacman)", n));
            }
        }
        if let Ok(status) = fs::read_to_string("/var/lib/dpkg/status") {
            let n = status
                .lines()
                .filter(|l| *l == "Status: install ok installed")
                .count();
            if n > 0 {
                parts.push(format!("{} (dpkg)", n));
            }
        }
        let flatpak = Path::new("/var/lib/flatpak/app");
        if flatpak.is_dir() {
            let n = count_dir_entries(flatpak);
            if n > 0 {
                parts.push(format!("{} (flatpak)", n));
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        for p in ["/opt/homebrew/Cellar", "/usr/local/Cellar"] {
            let cellar = Path::new(p);
            if cellar.is_dir() {
                let n = count_dir_entries(cellar);
                if n > 0 {
                    parts.push(format!("{} (brew)", n));
                }
            }
        }
    }

    if parts.is_empty() {
        None
    } else {
        Some(parts.join(", "))
    }
}

#[cfg(target_os = "windows")]
#[repr(C)]
struct DevModeW {
    dm_device_name: [u16; 32],
    dm_spec_version: u16,
    dm_driver_version: u16,
    dm_size: u16,
    dm_driver_extra: u16,
    dm_fields: u32,
    _union_pad: [u32; 4],
    dm_color: i16,
    dm_duplex: i16,
    dm_y_resolution: i16,
    dm_tt_option: i16,
    dm_collate: i16,
    dm_form_name: [u16; 32],
    dm_log_pixels: u16,
    dm_bits_per_pel: u32,
    dm_pels_width: u32,
    dm_pels_height: u32,
    dm_display_flags: u32,
    dm_display_frequency: u32,
    dm_icm_method: u32,
    dm_icm_intent: u32,
    dm_media_type: u32,
    dm_dither_type: u32,
    dm_reserved1: u32,
    dm_reserved2: u32,
    dm_panning_width: u32,
    dm_panning_height: u32,
}

#[cfg(target_os = "windows")]
const _: () = assert!(std::mem::size_of::<DevModeW>() == 220);

#[cfg(target_os = "windows")]
#[repr(C)]
struct SystemPowerStatus {
    ac_line_status: u8,
    battery_flag: u8,
    battery_life_percent: u8,
    system_status_flag: u8,
    battery_life_time: u32,
    battery_full_life_time: u32,
}

#[cfg(target_os = "windows")]
const _: () = assert!(std::mem::size_of::<SystemPowerStatus>() == 12);

#[cfg(target_os = "windows")]
#[link(name = "user32")]
unsafe extern "system" {
    fn EnumDisplaySettingsW(
        lpsz_device_name: *const u16,
        i_mode_num: u32,
        lp_dev_mode: *mut DevModeW,
    ) -> i32;
}

#[cfg(target_os = "windows")]
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetSystemPowerStatus(lp_system_power_status: *mut SystemPowerStatus) -> i32;
}

#[cfg(target_os = "windows")]
fn detect_battery() -> Option<String> {
    let mut sps: SystemPowerStatus = unsafe { std::mem::zeroed() };
    let ok = unsafe { GetSystemPowerStatus(&mut sps) };
    if ok == 0 || (sps.battery_flag & 128) != 0 || sps.battery_life_percent > 100 {
        return None;
    }
    let state = if (sps.battery_flag & 8) != 0 {
        "Charging"
    } else if sps.ac_line_status == 1 {
        "AC Connected"
    } else {
        "Discharging"
    };
    Some(format!("{}% [{}]", sps.battery_life_percent, state))
}

#[cfg(target_os = "linux")]
fn detect_battery() -> Option<String> {
    let base = Path::new("/sys/class/power_supply");
    if let Ok(rd) = fs::read_dir(base) {
        for entry in rd.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("BAT") {
                let cap = fs::read_to_string(entry.path().join("capacity"))
                    .ok()
                    .and_then(|s| s.trim().parse::<u32>().ok());
                let status = fs::read_to_string(entry.path().join("status"))
                    .ok()
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                if let Some(pct) = cap {
                    return Some(if status.is_empty() {
                        format!("{}%", pct)
                    } else {
                        format!("{}% [{}]", pct, status)
                    });
                }
            }
        }
    }
    None
}

#[cfg(target_os = "macos")]
fn detect_battery() -> Option<String> {
    use std::process::Command;

    let out = Command::new("pmset").args(["-g", "batt"]).output().ok()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    for line in stdout.lines() {
        if let Some(pct_idx) = line.find('%') {
            let before = &line[..pct_idx];
            let digits: String = before
                .chars()
                .rev()
                .take_while(|c| c.is_ascii_digit())
                .collect::<String>()
                .chars()
                .rev()
                .collect();
            if !digits.is_empty() {
                let lower = line.to_lowercase();
                let status = if lower.contains("discharging") {
                    "Discharging"
                } else if lower.contains("charging") {
                    "Charging"
                } else if lower.contains("charged") {
                    "Charged"
                } else {
                    "AC"
                };
                return Some(format!("{}% [{}]", digits, status));
            }
        }
    }
    None
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn detect_battery() -> Option<String> {
    None
}

#[cfg(target_os = "windows")]
fn detect_gpu_and_display() -> (String, Option<String>) {
    use winreg::enums::HKEY_LOCAL_MACHINE;
    use winreg::RegKey;

    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let class_path =
        "SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}";

    let mut gpus: Vec<String> = Vec::new();
    let mut fallback_gpus: Vec<String> = Vec::new();

    if let Ok(class_key) = hklm.open_subkey(class_path) {
        for sub_name in class_key.enum_keys().flatten() {
            if sub_name.len() != 4 || !sub_name.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            if let Ok(sub) = class_key.open_subkey(&sub_name) {
                if let Ok(desc) = sub.get_value::<String, _>("DriverDesc") {
                    let trimmed = desc.trim().to_string();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let vram_bytes = sub
                        .get_value::<u64, _>("HardwareInformation.qwMemorySize")
                        .ok()
                        .or_else(|| {
                            sub.get_value::<u32, _>("HardwareInformation.MemorySize")
                                .ok()
                                .map(|v| v as u64)
                        })
                        .filter(|&b| b >= 128 * 1024 * 1024);

                    let formatted = if let Some(bytes) = vram_bytes {
                        format!("{} ({:.2} GiB)", trimmed, bytes as f64 / GIB)
                    } else {
                        trimmed.clone()
                    };

                    if trimmed.to_lowercase().contains("microsoft basic display") {
                        if !fallback_gpus.contains(&formatted) {
                            fallback_gpus.push(formatted);
                        }
                    } else if !gpus.contains(&formatted) {
                        gpus.push(formatted);
                    }
                }
            }
        }
    }

    let chosen = if gpus.is_empty() { fallback_gpus } else { gpus };
    let gpu = if chosen.is_empty() {
        "Unknown GPU".to_string()
    } else {
        chosen.into_iter().take(2).collect::<Vec<_>>().join(", ")
    };

    let display = {
        let mut dm: DevModeW = unsafe { std::mem::zeroed() };
        dm.dm_size = std::mem::size_of::<DevModeW>() as u16;
        let ok = unsafe { EnumDisplaySettingsW(std::ptr::null(), u32::MAX, &mut dm) };
        if ok != 0 && dm.dm_pels_width > 0 && dm.dm_pels_height > 0 {
            if dm.dm_display_frequency > 1 {
                Some(format!(
                    "{}x{} @ {} Hz",
                    dm.dm_pels_width, dm.dm_pels_height, dm.dm_display_frequency
                ))
            } else {
                Some(format!("{}x{}", dm.dm_pels_width, dm.dm_pels_height))
            }
        } else {
            None
        }
    };

    (gpu, display)
}

#[cfg(target_os = "linux")]
fn detect_gpu_and_display() -> (String, Option<String>) {
    use std::process::Command;

    let mut gpu = "Integrated / Unknown".to_string();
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
            gpu = gpus.into_iter().take(2).collect::<Vec<_>>().join(", ");
        }
    }

    let mut display = None;
    if let Ok(rd) = fs::read_dir("/sys/class/drm") {
        for entry in rd.flatten() {
            let status = fs::read_to_string(entry.path().join("status")).unwrap_or_default();
            if status.trim() != "connected" {
                continue;
            }
            if let Ok(modes) = fs::read_to_string(entry.path().join("modes")) {
                if let Some(first) = modes.lines().next() {
                    let t = first.trim();
                    if !t.is_empty() {
                        display = Some(t.to_string());
                        break;
                    }
                }
            }
        }
    }

    (gpu, display)
}

#[cfg(target_os = "macos")]
fn detect_gpu_and_display() -> (String, Option<String>) {
    use std::process::Command;

    let mut gpus: Vec<String> = Vec::new();
    let mut display = None;

    if let Ok(out) = Command::new("system_profiler")
        .arg("SPDisplaysDataType")
        .output()
    {
        let stdout = String::from_utf8_lossy(&out.stdout);
        for line in stdout.lines() {
            if let Some((_, val)) = line.split_once("Chipset Model:") {
                let cleaned = val.trim().to_string();
                if !cleaned.is_empty() && !gpus.contains(&cleaned) {
                    gpus.push(cleaned);
                }
            } else if display.is_none() {
                if let Some((_, val)) = line.split_once("Resolution:") {
                    let cleaned = val.trim().to_string();
                    if !cleaned.is_empty() {
                        display = Some(cleaned);
                    }
                }
            }
        }
    }

    let gpu = if gpus.is_empty() {
        "Apple Silicon / Integrated".to_string()
    } else {
        gpus.into_iter().take(2).collect::<Vec<_>>().join(", ")
    };

    (gpu, display)
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn detect_gpu_and_display() -> (String, Option<String>) {
    ("Unknown GPU".to_string(), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_brand_strips_core_suffix_and_trademarks() {
        assert_eq!(
            clean_cpu_brand("AMD Ryzen 7 3700X 8-Core Processor"),
            "AMD Ryzen 7 3700X"
        );
        assert_eq!(
            clean_cpu_brand("Intel(R) Core(TM) i7-13700K CPU"),
            "Intel Core i7-13700K"
        );
    }

    #[test]
    fn mount_label_preserves_unix_root() {
        assert_eq!(format_mount_label("/"), "/");
        assert_eq!(format_mount_label("C:\\"), "C:");
        assert_eq!(format_mount_label("/home/"), "/home");
    }
}
