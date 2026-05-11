use std::ffi::OsStr;
use std::process::Stdio;
use tokio::process::Command;

pub const BIN: &str = "dualsensectl";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Transport {
    Usb,
    Bluetooth,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub mac: String,
    pub transport: Transport,
}

impl Device {
    pub fn transport_label(&self) -> &'static str {
        match self.transport {
            Transport::Usb => "USB",
            Transport::Bluetooth => "BT",
        }
    }
}

impl std::fmt::Display for Device {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DualSense ({})", self.transport_label())
    }
}

#[derive(Debug, Clone, Default)]
pub struct Battery {
    pub level: u8,
    pub state: String,
}

#[derive(Debug, Clone, Default)]
pub struct Info {
    pub hardware: Option<String>,
    pub build_date: Option<String>,
    pub firmware: Option<String>,
    pub fw_version: Option<String>,
    pub sw_series: Option<String>,
    pub update_version: Option<String>,
}

pub async fn run<I, S>(args: I) -> Result<String, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let collected: Vec<std::ffi::OsString> =
        args.into_iter().map(|a| a.as_ref().to_os_string()).collect();
    let printable: Vec<String> = collected
        .iter()
        .map(|s| s.to_string_lossy().into_owned())
        .collect();
    tracing::info!(target: "dsctl", "spawn {BIN} {}", printable.join(" "));

    let out = Command::new(BIN)
        .args(&collected)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| {
            tracing::error!(target: "dsctl", "spawn failed: {e}");
            format!("spawn {BIN}: {e}")
        })?;

    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    tracing::debug!(target: "dsctl", "status={} stdout={:?} stderr={:?}", out.status, stdout, stderr);

    if !out.status.success() {
        let msg = if stderr.trim().is_empty() {
            stdout.trim().to_string()
        } else {
            stderr.trim().to_string()
        };
        return Err(if msg.is_empty() {
            format!("{BIN} exited with status {}", out.status)
        } else {
            msg
        });
    }
    Ok(stdout)
}

pub async fn run_device<I, S>(device: Option<&str>, args: I) -> Result<String, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut v: Vec<std::ffi::OsString> = Vec::new();
    if let Some(d) = device {
        v.push("-d".into());
        v.push(d.into());
    }
    for a in args {
        v.push(a.as_ref().to_os_string());
    }
    run(v).await
}

pub fn parse_devices(s: &str) -> Vec<Device> {
    s.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && *l != "Devices:")
        .filter_map(|line| {
            let (mac, rest) = line.split_once(' ')?;
            let transport = if rest.contains("USB") {
                Transport::Usb
            } else if rest.contains("Bluetooth") || rest.contains("BT") {
                Transport::Bluetooth
            } else {
                tracing::warn!(target: "dsctl", "unknown transport in line: {line:?}");
                return None;
            };
            Some(Device {
                mac: mac.to_string(),
                transport,
            })
        })
        .collect()
}

pub fn parse_battery(s: &str) -> Option<Battery> {
    let line = s.lines().find(|l| !l.trim().is_empty())?.trim();
    let (level, state) = line.split_once(' ').unwrap_or((line, ""));
    let level: u8 = level.parse().ok()?;
    Some(Battery {
        level,
        state: state.to_string(),
    })
}

pub fn parse_info(s: &str) -> Info {
    let mut info = Info::default();
    for line in s.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let v = v.trim().to_string();
        match k.trim() {
            "Hardware" => info.hardware = Some(v),
            "Build date" => info.build_date = Some(v),
            "Firmware" => info.firmware = Some(v),
            "Fw version" => info.fw_version = Some(v),
            "Sw series" => info.sw_series = Some(v),
            "Update version" => info.update_version = Some(v),
            _ => {}
        }
    }
    info
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_devices_usb() {
        let s = "Devices:\n ac:36:1b:1f:e8:d6 (USB)\n";
        let d = parse_devices(s);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].mac, "ac:36:1b:1f:e8:d6");
        assert_eq!(d[0].transport, Transport::Usb);
    }

    #[test]
    fn parses_devices_bluetooth() {
        let s = "Devices:\n ac:36:1b:1f:e8:d6 (Bluetooth)\n";
        let d = parse_devices(s);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].transport, Transport::Bluetooth);
    }

    #[test]
    fn parses_battery() {
        let b = parse_battery("100 full\n").unwrap();
        assert_eq!(b.level, 100);
        assert_eq!(b.state, "full");
    }

    #[test]
    fn parses_info() {
        let s = "Hardware: 617\nBuild date: Jul  4 2025 10:10:32\nFirmware: 110002a (type 2)\nFw version: 65596 131082 6\nSw series: 4\nUpdate version: 0630\n";
        let i = parse_info(s);
        assert_eq!(i.hardware.as_deref(), Some("617"));
        assert_eq!(i.firmware.as_deref(), Some("110002a (type 2)"));
        assert_eq!(i.update_version.as_deref(), Some("0630"));
    }
}
