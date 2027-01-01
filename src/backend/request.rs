use crate::models::network::{Credentials, SecurityMode};

pub struct ConnectRequest {
    pub interface: String,
    pub ssid: String,
    pub bssid: Option<String>,
    pub auth: SecurityMode,
    pub credencials: Credentials,
}
