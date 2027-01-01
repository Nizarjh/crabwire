use network_interface::NetworkInterface;

pub struct Interface {
    pub network_interface: NetworkInterface,
    // pub capabilities: InterfaceCapabilities,
    pub operation_state: OperationalState,
    pub administrative_state: AdministrativeState,
}
pub enum OperationalState {
    Unknown,
    Down,
    Up,
    Dormant,
}

pub struct InterfaceCapabilities {
    pub station: bool,
    pub access_point: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdministrativeState {
    Up,
    Down,
}
