use std::sync::Arc;

use crate::{
    backend::{linux::wpa_supplicant::error::WifiResult, request::ConnectRequest},
    models::{
        interface::{Interface, InterfaceCapabilities},
        network::{AccessPoint, SavedNetwork},
    },
};
use anyhow::Result;
use async_trait::async_trait;

#[async_trait]
pub trait WifiBackend: Send + Sync {
    async fn interfaces(&self) -> Result<Vec<Interface>>;
    async fn capabilities(&self, interface: &str) -> Result<InterfaceCapabilities>;
}

#[async_trait]
pub trait StationBackend: WifiBackend + Send + Sync {
    async fn scan(&self, interface: &str) -> Result<Arc<Vec<AccessPoint>>>;
    async fn connect(&self, request: ConnectRequest) -> WifiResult<()>;
    async fn disconnect(&self, interface: &str) -> Result<()>;
    async fn saved_networks(&self, interface: &str) -> Result<Vec<SavedNetwork>>;
}
