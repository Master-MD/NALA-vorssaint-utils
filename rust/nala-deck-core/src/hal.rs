// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 NALA / NoFoCuS Digital Works · Based on Vorssaint
#![forbid(unsafe_code)]

//! Tri-OS Hardware & OS Abstraction Layer (macOS / Ubuntu Linux / Windows 10-11).
//! 100% Pure Safe Rust, 0 external crates, 0% Python, SEC-03 argument-safe subprocesses.

use crate::json_escape;
use crate::security::{is_safe_open_url, validate_safe_local_path};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
#[cfg(not(target_os = "macos"))]
use std::process::Stdio;

#[derive(Debug, Clone)]
pub struct SystemTelemetry {
    pub os_name: String,
    pub arch: String,
    pub hostname: String,
    pub cpu_load_pct: f64,
    pub cpu_cores: usize,
    pub ram_used_mb: u64,
    pub ram_total_mb: u64,
    pub swap_used_mb: u64,
    pub temp_celsius: Option<f64>,
    pub battery_pct: Option<u8>,
    pub fan_rpm: Option<u32>,
    pub uptime_secs: u64,
}

#[derive(Debug, Clone)]
pub struct PortEntry {
    pub protocol: String,
    pub local_addr: String,
    pub port: u16,
    pub pid: Option<u32>,
    pub process: String,
}

#[derive(Debug, Clone)]
pub struct AudioState {
    pub backend: String,
    pub mic_muted: Option<bool>,
    pub detail: String,
}

pub fn os_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else if cfg!(target_os = "windows") {
        "Windows"
    } else {
        std::env::consts::OS
    }
}

pub fn config_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(appdata) = env::var("APPDATA") {
            return PathBuf::from(appdata).join("nala-deck");
        }
        if let Ok(home) = env::var("USERPROFILE") {
            return PathBuf::from(home).join("AppData\\Roaming\\nala-deck");
        }
        return PathBuf::from(".nala-deck");
    }
    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(xdg) = env::var("XDG_CONFIG_HOME") {
            if !xdg.trim().is_empty() {
                return PathBuf::from(xdg).join("nala-deck");
            }
        }
        let home = env::var("HOME").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(home).join(".config/nala-deck")
    }
}

pub fn tri_os_capabilities_json() -> String {
    let clipboard_backend = if cfg!(target_os = "macos") {
        "pbpaste/pbcopy"
    } else if cfg!(target_os = "linux") {
        "wl-clipboard / xclip / xsel"
    } else {
        "Win32 PowerShell / clip.exe"
    };
    let audio_backend = if cfg!(target_os = "macos") {
        "CoreAudio Process Taps (Swift6) / osascript"
    } else if cfg!(target_os = "linux") {
        "PipeWire (wpctl) / PulseAudio (pactl)"
    } else {
        "Windows Audio Endpoint HAL"
    };
    let window_backend = if cfg!(target_os = "macos") {
        "AXUIElement + CGWindowList (Swift6)"
    } else if cfg!(target_os = "linux") {
        "wmctrl / kdotool / xdg-open + App-Mode Cockpit"
    } else {
        "Win32 Shell + Native App-Mode Cockpit"
    };
    format!(
        "{{\"os\":{},\"arch\":{},\"python_percent\":0.0,\"unsafe_code\":false,\
         \"telemetry_backend\":{},\"audio_backend\":{},\"clipboard_backend\":{},\
         \"window_backend\":{},\"config_dir\":{}}}",
        json_escape(os_label()),
        json_escape(std::env::consts::ARCH),
        json_escape(if cfg!(target_os = "linux") {
            "/proc + /sys hwmon"
        } else if cfg!(target_os = "windows") {
            "WMI/Win32"
        } else {
            "IOKit/SMC (Swift6) + sysctl"
        }),
        json_escape(audio_backend),
        json_escape(clipboard_backend),
        json_escape(window_backend),
        json_escape(&config_dir().to_string_lossy()),
    )
}

pub fn read_telemetry() -> SystemTelemetry {
    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let hostname = read_hostname();

    #[cfg(target_os = "linux")]
    {
        return read_linux_telemetry(cores, hostname);
    }
    #[cfg(target_os = "macos")]
    {
        return read_macos_telemetry(cores, hostname);
    }
    #[cfg(target_os = "windows")]
    {
        return read_windows_telemetry(cores, hostname);
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        SystemTelemetry {
            os_name: os_label().to_string(),
            arch: std::env::consts::ARCH.to_string(),
            hostname,
            cpu_load_pct: 0.0,
            cpu_cores: cores,
            ram_used_mb: 0,
            ram_total_mb: 0,
            swap_used_mb: 0,
            temp_celsius: None,
            battery_pct: None,
            fan_rpm: None,
            uptime_secs: 0,
        }
    }
}

fn read_hostname() -> String {
    if let Ok(h) = fs::read_to_string("/etc/hostname") {
        let t = h.trim();
        if !t.is_empty() {
            return t.to_string();
        }
    }
    for var in ["HOSTNAME", "COMPUTERNAME"] {
        if let Ok(v) = env::var(var) {
            if !v.trim().is_empty() {
                return v.trim().to_string();
            }
        }
    }
    Command::new("hostname")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "localhost".to_string())
}

#[cfg(target_os = "linux")]
fn read_linux_telemetry(cores: usize, hostname: String) -> SystemTelemetry {
    let os_name = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|txt| {
            txt.lines()
                .find(|l| l.starts_with("PRETTY_NAME="))
                .map(|l| {
                    l.trim_start_matches("PRETTY_NAME=")
                        .trim_matches('"')
                        .to_string()
                })
        })
        .unwrap_or_else(|| "Linux".to_string());

    let load_1m = fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
        .unwrap_or(0.0);
    let cpu_load_pct = ((load_1m / cores.max(1) as f64) * 100.0).clamp(0.0, 100.0);

    let mut mem_total_kb = 0u64;
    let mut mem_avail_kb = 0u64;
    let mut swap_total_kb = 0u64;
    let mut swap_free_kb = 0u64;
    if let Ok(meminfo) = fs::read_to_string("/proc/meminfo") {
        for line in meminfo.lines() {
            let mut parts = line.split_whitespace();
            let key = parts.next().unwrap_or("");
            let val = parts.next().and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
            match key {
                "MemTotal:" => mem_total_kb = val,
                "MemAvailable:" => mem_avail_kb = val,
                "SwapTotal:" => swap_total_kb = val,
                "SwapFree:" => swap_free_kb = val,
                _ => {}
            }
        }
    }
    let ram_total_mb = mem_total_kb / 1024;
    let ram_used_mb = mem_total_kb.saturating_sub(mem_avail_kb) / 1024;
    let swap_used_mb = swap_total_kb.saturating_sub(swap_free_kb) / 1024;

    let uptime_secs = fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
        .map(|u| u as u64)
        .unwrap_or(0);

    let temp_celsius = (0..8).find_map(|idx| {
        let p = format!("/sys/class/thermal/thermal_zone{idx}/temp");
        let raw = fs::read_to_string(p).ok()?.trim().parse::<f64>().ok()?;
        let c = if raw > 1000.0 { raw / 1000.0 } else { raw };
        if (1.0..140.0).contains(&c) { Some(c) } else { None }
    });

    let battery_pct = ["BAT0", "BAT1", "battery"].iter().find_map(|b| {
        let p = format!("/sys/class/power_supply/{b}/capacity");
        fs::read_to_string(p).ok()?.trim().parse::<u8>().ok()
    });

    let fan_rpm = fs::read_dir("/sys/class/hwmon")
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .find_map(|entry| {
            let p = entry.path().join("fan1_input");
            fs::read_to_string(p).ok()?.trim().parse::<u32>().ok()
        });

    SystemTelemetry {
        os_name,
        arch: std::env::consts::ARCH.to_string(),
        hostname,
        cpu_load_pct,
        cpu_cores: cores,
        ram_used_mb,
        ram_total_mb,
        swap_used_mb,
        temp_celsius,
        battery_pct,
        fan_rpm,
        uptime_secs,
    }
}

#[cfg(target_os = "macos")]
fn read_macos_telemetry(cores: usize, hostname: String) -> SystemTelemetry {
    let mem_bytes = Command::new("sysctl")
        .args(["-n", "hw.memsize"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    let ram_total_mb = mem_bytes / (1024 * 1024);

    let load_1m = Command::new("sysctl")
        .args(["-n", "vm.loadavg"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| {
            s.trim()
                .trim_matches(|c| c == '{' || c == '}')
                .split_whitespace()
                .next()
                .and_then(|n| n.parse::<f64>().ok())
        })
        .unwrap_or(0.0);
    let cpu_load_pct = ((load_1m / cores.max(1) as f64) * 100.0).clamp(0.0, 100.0);

    let battery_pct = Command::new("pmset")
        .args(["-g", "batt"])
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|txt| {
            txt.split('%')
                .next()?
                .split_whitespace()
                .last()?
                .parse::<u8>()
                .ok()
        });

    SystemTelemetry {
        os_name: "macOS".to_string(),
        arch: std::env::consts::ARCH.to_string(),
        hostname,
        cpu_load_pct,
        cpu_cores: cores,
        ram_used_mb: 0,
        ram_total_mb,
        swap_used_mb: 0,
        temp_celsius: None,
        battery_pct,
        fan_rpm: None,
        uptime_secs: 0,
    }
}

#[cfg(target_os = "windows")]
fn read_windows_telemetry(cores: usize, hostname: String) -> SystemTelemetry {
    let script = "$os=Get-CimInstance Win32_OperatingSystem; \
                  $cpu=(Get-CimInstance Win32_Processor | Measure-Object -Property LoadPercentage -Average).Average; \
                  $bat=(Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue | Select-Object -First 1).EstimatedChargeRemaining; \
                  \"$($os.Caption)|$([math]::Round($os.TotalVisibleMemorySize/1024))|$([math]::Round($os.FreePhysicalMemory/1024))|$cpu|$bat\"";
    let mut os_name = "Windows".to_string();
    let mut ram_total_mb = 0u64;
    let mut ram_used_mb = 0u64;
    let mut cpu_load_pct = 0.0f64;
    let mut battery_pct = None;

    if let Ok(out) = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            let parts: Vec<&str> = text.trim().split('|').collect();
            if parts.len() >= 4 {
                if !parts[0].trim().is_empty() {
                    os_name = parts[0].trim().to_string();
                }
                ram_total_mb = parts[1].trim().parse::<u64>().unwrap_or(0);
                let free_mb = parts[2].trim().parse::<u64>().unwrap_or(0);
                ram_used_mb = ram_total_mb.saturating_sub(free_mb);
                cpu_load_pct = parts[3].trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
                if parts.len() >= 5 {
                    battery_pct = parts[4].trim().parse::<u8>().ok();
                }
            }
        }
    }

    SystemTelemetry {
        os_name,
        arch: std::env::consts::ARCH.to_string(),
        hostname,
        cpu_load_pct,
        cpu_cores: cores,
        ram_used_mb,
        ram_total_mb,
        swap_used_mb: 0,
        temp_celsius: None,
        battery_pct,
        fan_rpm: None,
        uptime_secs: 0,
    }
}

pub fn telemetry_json(t: &SystemTelemetry) -> String {
    let temp = t
        .temp_celsius
        .map(|v| format!("{v:.1}"))
        .unwrap_or_else(|| "null".to_string());
    let batt = t
        .battery_pct
        .map(|v| v.to_string())
        .unwrap_or_else(|| "null".to_string());
    let fan = t
        .fan_rpm
        .map(|v| v.to_string())
        .unwrap_or_else(|| "null".to_string());
    format!(
        "{{\"os_name\":{},\"arch\":{},\"hostname\":{},\"cpu_load_pct\":{:.1},\"cpu_cores\":{},\
         \"ram_used_mb\":{},\"ram_total_mb\":{},\"swap_used_mb\":{},\"temp_celsius\":{},\
         \"battery_pct\":{},\"fan_rpm\":{},\"uptime_secs\":{}}}",
        json_escape(&t.os_name),
        json_escape(&t.arch),
        json_escape(&t.hostname),
        t.cpu_load_pct,
        t.cpu_cores,
        t.ram_used_mb,
        t.ram_total_mb,
        t.swap_used_mb,
        temp,
        batt,
        fan,
        t.uptime_secs
    )
}

pub fn list_listening_ports() -> Vec<PortEntry> {
    #[cfg(target_os = "linux")]
    {
        // 0A = TCP_LISTEN, 07 = UDP_CLOSE (waiting/bound UDP socket in /proc/net/udp*)
        let mut entries = parse_linux_proc_net("/proc/net/tcp", "TCP", false, "0A");
        entries.extend(parse_linux_proc_net("/proc/net/tcp6", "TCP6", true, "0A"));
        entries.extend(parse_linux_proc_net("/proc/net/udp", "UDP", false, "07"));
        entries.extend(parse_linux_proc_net("/proc/net/udp6", "UDP6", true, "07"));
        entries.sort_by_key(|e| (e.port, e.protocol.clone()));
        entries.dedup_by(|a, b| a.port == b.port && a.protocol == b.protocol && a.local_addr == b.local_addr);
        return entries;
    }
    #[cfg(target_os = "macos")]
    {
        let mut entries = Vec::new();
        if let Ok(out) = Command::new("lsof")
            .args(["-iTCP", "-sTCP:LISTEN", "-P", "-n"])
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines().skip(1) {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 9 {
                    let proc_name = cols[0].to_string();
                    let pid = cols[1].parse::<u32>().ok();
                    let name_col = cols[8];
                    if let Some((addr, port_s)) = name_col.rsplit_once(':') {
                        if let Ok(port) = port_s.parse::<u16>() {
                            entries.push(PortEntry {
                                protocol: "TCP".to_string(),
                                local_addr: addr.to_string(),
                                port,
                                pid,
                                process: proc_name,
                            });
                        }
                    }
                }
            }
        }
        if let Ok(out) = Command::new("lsof")
            .args(["-iUDP", "-P", "-n"])
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            for line in text.lines().skip(1) {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 9 {
                    let name_col = cols[8];
                    if name_col.contains("->") {
                        continue;
                    }
                    let proc_name = cols[0].to_string();
                    let pid = cols[1].parse::<u32>().ok();
                    if let Some((addr, port_s)) = name_col.rsplit_once(':') {
                        if let Ok(port) = port_s.parse::<u16>() {
                            entries.push(PortEntry {
                                protocol: "UDP".to_string(),
                                local_addr: addr.to_string(),
                                port,
                                pid,
                                process: proc_name,
                            });
                        }
                    }
                }
            }
        }
        entries.sort_by_key(|e| (e.port, e.protocol.clone()));
        entries.dedup_by(|a, b| a.port == b.port && a.protocol == b.protocol && a.local_addr == b.local_addr);
        return entries;
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(out) = Command::new("netstat").args(["-ano"]).output() {
            let text = String::from_utf8_lossy(&out.stdout);
            let mut entries = Vec::new();
            for line in text.lines() {
                let cols: Vec<&str> = line.split_whitespace().collect();
                if cols.len() >= 5 && cols[0].eq_ignore_ascii_case("TCP") && cols[3].eq_ignore_ascii_case("LISTENING") {
                    if let Some((addr, port_s)) = cols[1].rsplit_once(':') {
                        if let Ok(port) = port_s.parse::<u16>() {
                            entries.push(PortEntry {
                                protocol: "TCP".to_string(),
                                local_addr: addr.to_string(),
                                port,
                                pid: cols[4].parse::<u32>().ok(),
                                process: "win-pid".to_string(),
                            });
                        }
                    }
                } else if cols.len() >= 4 && cols[0].eq_ignore_ascii_case("UDP") && cols[2] == "*:*" {
                    if let Some((addr, port_s)) = cols[1].rsplit_once(':') {
                        if let Ok(port) = port_s.parse::<u16>() {
                            entries.push(PortEntry {
                                protocol: "UDP".to_string(),
                                local_addr: addr.to_string(),
                                port,
                                pid: cols[3].parse::<u32>().ok(),
                                process: "win-pid".to_string(),
                            });
                        }
                    }
                }
            }
            entries.sort_by_key(|e| (e.port, e.protocol.clone()));
            entries.dedup_by(|a, b| a.port == b.port && a.protocol == b.protocol && a.local_addr == b.local_addr);
            return entries;
        }
        return Vec::new();
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Vec::new()
    }
}

#[cfg(target_os = "linux")]
fn parse_linux_proc_net(path: &str, proto: &str, is_v6: bool, listen_state: &str) -> Vec<PortEntry> {
    let Ok(txt) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in txt.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() < 4 || cols[3] != listen_state {
            continue;
        }
        let Some((hex_ip, hex_port)) = cols[1].split_once(':') else {
            continue;
        };
        let Ok(port) = u16::from_str_radix(hex_port, 16) else {
            continue;
        };
        let local_addr = if is_v6 {
            if hex_ip == "00000000000000000000000000000000" {
                "::".to_string()
            } else if hex_ip == "00000000000000000000000001000000" {
                "::1".to_string()
            } else {
                hex_ip.to_string()
            }
        } else if let Ok(v) = u32::from_str_radix(hex_ip, 16) {
            let b = v.to_le_bytes();
            format!("{}.{}.{}.{}", b[0], b[1], b[2], b[3])
        } else {
            hex_ip.to_string()
        };
        out.push(PortEntry {
            protocol: proto.to_string(),
            local_addr,
            port,
            pid: None,
            process: "kernel-socket".to_string(),
        });
    }
    out
}

pub fn ports_json(entries: &[PortEntry]) -> String {
    let mut out = String::from("[");
    for (i, e) in entries.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let pid_str = e
            .pid
            .map(|p| p.to_string())
            .unwrap_or_else(|| "null".to_string());
        out.push_str(&format!(
            "{{\"protocol\":{},\"local_addr\":{},\"port\":{},\"pid\":{},\"process\":{}}}",
            json_escape(&e.protocol),
            json_escape(&e.local_addr),
            e.port,
            pid_str,
            json_escape(&e.process)
        ));
    }
    out.push(']');
    out
}

pub fn audio_status_and_mic_mute(toggle_mic: bool) -> AudioState {
    #[cfg(target_os = "linux")]
    {
        if toggle_mic {
            let wp = Command::new("wpctl")
                .args(["set-mute", "@DEFAULT_AUDIO_SOURCE@", "toggle"])
                .status();
            if wp.map(|s| s.success()).unwrap_or(false) {
                return read_linux_wpctl_mic();
            }
            let _ = Command::new("pactl")
                .args(["set-source-mute", "@DEFAULT_SOURCE@", "toggle"])
                .status();
        }
        return read_linux_wpctl_mic();
    }
    #[cfg(target_os = "macos")]
    {
        if toggle_mic {
            let _ = Command::new("osascript")
                .args(["-e", "set cur to input volume of (get volume settings)\nif cur > 0 then\nset volume input volume 0\nelse\nset volume input volume 80\nend if"])
                .status();
        }
        let muted = Command::new("osascript")
            .args(["-e", "input volume of (get volume settings)"])
            .output()
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| s.trim().parse::<i32>().ok())
            .map(|v| v == 0);
        return AudioState {
            backend: "CoreAudio / osascript".to_string(),
            mic_muted: muted,
            detail: "macOS native audio input".to_string(),
        };
    }
    #[cfg(target_os = "windows")]
    {
        let note = if toggle_mic {
            "Use Windows Quick Settings / Win+Alt+K or NALA Audio Endpoint"
        } else {
            "Windows CoreAudio Endpoint active"
        };
        AudioState {
            backend: "Windows CoreAudio HAL".to_string(),
            mic_muted: None,
            detail: note.to_string(),
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        let _ = toggle_mic;
        AudioState {
            backend: "Unknown".to_string(),
            mic_muted: None,
            detail: "No audio backend".to_string(),
        }
    }
}

#[cfg(target_os = "linux")]
fn read_linux_wpctl_mic() -> AudioState {
    if let Ok(out) = Command::new("wpctl")
        .args(["get-volume", "@DEFAULT_AUDIO_SOURCE@"])
        .output()
    {
        if out.status.success() {
            let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let muted = txt.contains("[MUTED]");
            return AudioState {
                backend: "PipeWire (wpctl)".to_string(),
                mic_muted: Some(muted),
                detail: txt,
            };
        }
    }
    if let Ok(out) = Command::new("pactl")
        .args(["get-source-mute", "@DEFAULT_SOURCE@"])
        .output()
    {
        if out.status.success() {
            let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
            return AudioState {
                backend: "PulseAudio (pactl)".to_string(),
                mic_muted: Some(txt.contains("yes")),
                detail: txt,
            };
        }
    }
    AudioState {
        backend: "Linux Audio HAL (no active PipeWire/Pulse daemon)".to_string(),
        mic_muted: None,
        detail: "Install pipewire-pulse / wireplumber for desktop mic control".to_string(),
    }
}

pub fn audio_state_json(a: &AudioState) -> String {
    let muted = a
        .mic_muted
        .map(|b| b.to_string())
        .unwrap_or_else(|| "null".to_string());
    format!(
        "{{\"backend\":{},\"mic_muted\":{},\"detail\":{}}}",
        json_escape(&a.backend),
        muted,
        json_escape(&a.detail)
    )
}

pub fn open_target(target: &str) -> Result<(), String> {
    let trimmed = target.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        if !is_safe_open_url(trimmed) {
            return Err("blocked unsafe URL by sHeriFF SEC-01".to_string());
        }
    } else {
        validate_safe_local_path(trimmed)?;
    }

    #[cfg(target_os = "macos")]
    let status = Command::new("open").arg(trimmed).status();
    #[cfg(target_os = "linux")]
    let status = Command::new("xdg-open").arg(trimmed).status();
    #[cfg(target_os = "windows")]
    let status = Command::new("explorer.exe").arg(trimmed).status();

    match status {
        Ok(s) if s.success() => Ok(()),
        Ok(_) => Err("launcher exited with error".to_string()),
        Err(e) => Err(format!("open failed: {e}")),
    }
}

pub fn launch_native_app_window(local_url: &str) -> Result<(), String> {
    let app_arg = format!("--app={local_url}");
    #[cfg(target_os = "linux")]
    {
        for bin in [
            "chromium",
            "chromium-browser",
            "google-chrome",
            "brave-browser",
            "microsoft-edge",
        ] {
            if Command::new(bin)
                .arg(&app_arg)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .is_ok()
            {
                return Ok(());
            }
        }
        return open_target(local_url);
    }
    #[cfg(target_os = "windows")]
    {
        for exe in [
            "msedge.exe",
            "chrome.exe",
            "brave.exe",
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        ] {
            if Command::new(exe)
                .arg(&app_arg)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .is_ok()
            {
                return Ok(());
            }
        }
        return open_target(local_url);
    }
    #[cfg(target_os = "macos")]
    {
        let _ = app_arg;
        open_target(local_url)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telemetry_and_ports_never_panic() {
        let t = read_telemetry();
        assert!(t.cpu_cores >= 1);
        assert!(!t.os_name.is_empty());
        let json = telemetry_json(&t);
        assert!(json.contains("\"cpu_cores\""));
        let start = std::time::Instant::now();
        let ports = list_listening_ports();
        let elapsed = start.elapsed();
        let pjson = ports_json(&ports);
        assert!(pjson.starts_with('['));
        assert!(elapsed.as_secs() < 5, "port scan exceeded safety bound: {elapsed:?}");
    }
}
