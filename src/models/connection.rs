use core::fmt;
use std::net::IpAddr;

#[derive(Debug, Default)]
pub enum ConnectionState {
    #[default]
    Disconnected,
    Connecting,
    Connected(ConnectionInfo),
}

impl fmt::Display for ConnectionState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConnectionState::Connected(_) => write!(f, "Connected"),
            ConnectionState::Disconnected => write!(f, "Disconnected"),
            ConnectionState::Connecting => write!(f, "Connecting"),
        }
    }
}

#[derive(Debug, Default)]
pub struct ConnectionInfo {
    pub network: String,
    pub ip: Option<IpAddr>,
}
