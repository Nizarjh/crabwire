use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessPoint {
    pub ssid: String,
    pub bssid: Option<String>,
    pub signal_dbm: Option<isize>,
    pub band: Option<WifiBand>,
    pub auth: Vec<SecurityMode>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub enum WifiBand {
    /// 2.4 GHz band (typical for older devices and longer range)
    #[serde(rename = "2.4GHz")]
    Band2G4Hz,
    /// 5 GHz band (faster speeds, shorter range)
    #[serde(rename = "5GHz")]
    Band5Ghz,
    /// 6 GHz band (Wi-Fi 6E and newer)
    #[serde(rename = "6GHz")]
    Band6Ghz,
}

impl WifiBand {
    pub fn from_freq(freq: i32) -> Option<Self> {
        match freq {
            2412..=2484 => Some(WifiBand::Band2G4Hz),
            5160..=5885 => Some(WifiBand::Band5Ghz),
            5925..=7125 => Some(WifiBand::Band6Ghz),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedNetwork {
    pub name: String,
    pub auth: SecurityMode,
    pub is_autoconnect: bool,
    pub is_hidden: bool,
    // TODO: priority
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum SecurityMode {
    //TODO: Implement commented Security Mods
    Open,
    Wep,
    WpaPersonal,
    // WpaEnterprise,
    Wpa2Personal,
    // Wpa2Enterprise,
    Wpa3Personal,
    // Wpa3Enterprise,
    // Wpa3Enterprise192,
    // Owe,
}

pub enum Credentials {
    None,
    Psk(String),
    // EAC
}

//TODO: impl Cipher

impl SecurityMode {
    pub(crate) fn parse_wifi_mode(raw_flags: &str) -> Vec<Self> {
        let mut mode: Vec<SecurityMode> = Vec::new();
        for part in raw_flags.split(|c| c == '[' || c == ']') {
            let (protocol, rest) = if let Some(rest) = part.strip_prefix("WPA2-") {
                ("WPA2", rest)
            } else if let Some(rest) = part.strip_prefix("WPA-") {
                ("WPA", rest)
            } else {
                continue;
            };

            let akm = rest.split_once('-').map_or(rest, |(akm, _)| akm);

            for method in akm.split('+') {
                match (protocol, method) {
                    ("WPA", "PSK") => mode.push(SecurityMode::WpaPersonal),
                    // ("WPA", "EAP") => mode.push(SecurityMode::WpaEnterprise),
                    ("WPA2", "PSK") => mode.push(SecurityMode::Wpa2Personal),
                    // ("WPA2", "EAP") => mode.push(SecurityMode::Wpa2Enterprise),
                    ("WPA2", "SAE") => mode.push(SecurityMode::Wpa3Personal),

                    _ => continue,
                };
            }
        }
        mode
    }
}
