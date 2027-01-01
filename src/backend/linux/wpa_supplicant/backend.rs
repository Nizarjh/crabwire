use anyhow::Result;
use async_trait::async_trait;
use network_interface::{NetworkInterface, NetworkInterfaceConfig};
use tokio::{spawn, sync::broadcast, time::timeout};
use wifi_ctrl::sta::{self, Psk};

use std::{fs, path::Path, sync::Arc, time::Duration};

use crate::{
    backend::{
        linux::wpa_supplicant::error::{WifiError, WifiResult},
        request::ConnectRequest,
        traits::{StationBackend, WifiBackend},
    },
    models::{
        interface::{AdministrativeState, Interface, InterfaceCapabilities, OperationalState},
        network::{AccessPoint, SavedNetwork, SecurityMode, WifiBand},
    },
};

const DEFAULT_CONTROL_DIR: &str = "/run/wpa_supplicant/";

fn read_linux_interface_state(name: &str) -> (AdministrativeState, OperationalState) {
    let path = Path::new("/sys/class/net").join(name);
    let flags = fs::read_to_string(path.join("flags")).unwrap();
    let administrative_state = u32::from_str_radix(&flags.trim_start_matches("ox"), 16)
        .map(|value| value & 1 != 0)
        .unwrap_or(false);

    let operational_state = fs::read_to_string(path.join("operstate")).unwrap_or_default();

    let operational = match operational_state.trim() {
        "up" => OperationalState::Up,
        "down" | "lowerlayerdown" => OperationalState::Down,
        "dormant" => OperationalState::Dormant,
        _ => OperationalState::Unknown,
    };

    (
        if administrative_state {
            AdministrativeState::Up
        } else {
            AdministrativeState::Down
        },
        operational,
    )
}
pub struct WpaSupplicantBackend {
    requester: sta::RequestClient,
    // Broadcast sender to allow connect() to subscribe to events
    event_tx: broadcast::Sender<sta::Broadcast>,
}

impl WpaSupplicantBackend {
    pub async fn new(interface: &str) -> Result<Self, WifiError> {
        let wpa_path = format!("{}{}", DEFAULT_CONTROL_DIR, interface);

        let mut setup = sta::WifiSetup::new();
        setup.set_socket_path(wpa_path);

        let broadcast = setup.get_broadcast_receiver();
        let requester = setup.get_request_client();
        let runtime = setup.complete();

        // Initialize a broadcast channel with a reasonable buffer size
        let (event_tx, _) = broadcast::channel(32);

        // Pass the sender to the listener
        spawn(Self::broadcast_listener(broadcast, event_tx.clone()));
        spawn(Self::runtime(runtime));

        Ok(Self {
            requester,
            event_tx,
        })
    }

    async fn runtime(mut runtime: sta::WifiStation) {
        if let Err(e) = runtime.run().await {
            eprintln!("WpaWifi::runtime: {e}");
        }
    }

    async fn broadcast_listener(
        mut broadcast_receiver: sta::BroadcastReceiver,
        tx: broadcast::Sender<sta::Broadcast>,
    ) {
        while let Ok(broadcast) = broadcast_receiver.recv().await {
            // Forward the event to any active connect() listeners
            let _ = tx.send(broadcast.clone());

            match broadcast {
                sta::Broadcast::Connected => println!("WiFi: Connected to a network"),
                sta::Broadcast::Disconnected => println!("WiFi: Disconnected"),
                sta::Broadcast::WrongPsk => eprintln!("WiFi Error: Incorrect Password"),
                sta::Broadcast::NetworkNotFound => eprintln!("WiFi Error: Network Not Found"),
                sta::Broadcast::Ready => println!("WiFi: wpa_supplicant control interface ready"),
                sta::Broadcast::Unknown(msg) => println!("WiFi: Other: {}", msg),
            }
        }
    }
}

#[async_trait]
impl WifiBackend for WpaSupplicantBackend {
    async fn interfaces(&self) -> Result<Vec<Interface>> {
        let network_interfaces: Vec<NetworkInterface> = NetworkInterface::show()?;
        let mut interfaces: Vec<Interface> = Vec::new();
        for network_interface in network_interfaces {
            let (administrative_state, operation_state) =
                read_linux_interface_state(&network_interface.name);
            interfaces.push(Interface {
                network_interface,
                operation_state,
                administrative_state,
            });
        }
        return Ok(interfaces);
    }
    async fn capabilities(&self, interface: &str) -> Result<InterfaceCapabilities> {
        todo!();
    }
}

#[async_trait]
impl StationBackend for WpaSupplicantBackend {
    async fn scan(&self, interface: &str) -> Result<Arc<Vec<AccessPoint>>> {
        let scan_results_of_wifi_ctrl = self.requester.get_scan().await?;
        let mut access_points: Vec<AccessPoint> = Vec::new();
        for result in scan_results_of_wifi_ctrl.iter() {
            access_points.push(AccessPoint {
                ssid: result.name.clone(),
                bssid: Some(result.mac.clone()),
                signal_dbm: Some(result.signal),
                band: WifiBand::from_freq(result.frequency.parse::<i32>()?),
                auth: SecurityMode::parse_wifi_mode(&result.flags),
            });
        }
        return Ok(Arc::new(access_points));
    }
    async fn connect(&self, auth: ConnectRequest) -> WifiResult<()> {
        const TIMEOUT_SEC: u64 = 20;
        // Subscribe to events BEFORE starting the connection process
        let mut rx = self.event_tx.subscribe();
        let id = self.requester.add_network().await?;
        self.requester
            .set_network_ssid(id, auth.ssid.clone())
            .await?;
        match auth.credencials {
            crate::models::network::Credentials::None => {
                self.requester
                    .set_network_keymgmt(id, sta::KeyMgmt::None)
                    .await?;
            }
            crate::models::network::Credentials::Psk(psk) => {
                self.requester
                    .set_network_psk(id, Psk::passphrase(psk)?)
                    .await?;
            }
        }
        // Trigger connection (This is the "202 Accepted" part)
        self.requester.select_network(id).await?;

        // Block and wait for the "200 OK" status from the event stream
        // We use a 20-second timeout to prevent hanging forever

        let wait_for_connection = async {
            while let Ok(event) = rx.recv().await {
                match event {
                    sta::Broadcast::Connected => return Ok(()),
                    sta::Broadcast::WrongPsk => {
                        return Err(WifiError::AuthFailed(
                            auth.ssid.into(),
                            "Incorrect Password".into(),
                        ));
                    }
                    sta::Broadcast::NetworkNotFound => {
                        return Err(WifiError::NotFound(auth.ssid.into()));
                    }
                    sta::Broadcast::Disconnected => {
                        return Err(WifiError::Disconnected(
                            "Supplicant dropped connection during handshake".into(),
                        ));
                    }
                    _ => continue, // Ignore other events while waiting
                }
            }
            Err(WifiError::MessageChannelError(
                "Event broadcast stream closed".into(),
            ))
        };

        match timeout(Duration::from_secs(TIMEOUT_SEC), wait_for_connection).await {
            Ok(result) => result,
            Err(_) => Err(WifiError::Timeout(TIMEOUT_SEC)),
        }
    }
    async fn disconnect(&self, interface: &str) -> Result<()> {
        let mut rx = self.event_tx.subscribe();
        todo!();
    }

    async fn saved_networks(&self, interface: &str) -> Result<Vec<SavedNetwork>> {
        let mut rx = self.event_tx.subscribe();
        todo!();
    }
}
