use thiserror::Error;

    #[derive(Debug, Error)]
    #[non_exhaustive]
    pub enum WifiError {
        /// Internal socket error from the wifi_ctrl library.
        #[error("Wifi-Ctrl Socket internal error: {0}")]
        WifiCtrlSocket(#[from] wifi_ctrl::error::SocketError),

        /// Internal client error from the wifi_ctrl library.
        #[error("Wifi-Ctrl Client error: {0}")]
        WifiCtrlClient(#[from] wifi_ctrl::error::ClientError),

        /// Authentication failed with the specified credentials.
        #[error("Authentication failed for Network '{0}': {1}")]
        AuthFailed(String, String),

        /// The specified network was not found or is out of range.
        #[error("Network '{0}' not found or out of range")]
        NotFound(String),

        /// Connection attempt timed out.
        #[error("Connection timed out after {0} seconds while waiting for association")]
        Timeout(u64),

        /// Unexpectedly disconnected from the network.
        #[error("Unexpectedly disconnected: {0}")]
        Disconnected(String),

        /// The Wi-Fi service is in an invalid state.
        #[error("Invalid service state: {0}")]
        InvalidServiceState(String),

        /// Internal message channel error.
        #[error("Internal message channel error: {0}")]
        MessageChannelError(String),
    }

    /// Result type for Wi-Fi operations.
    pub type WifiResult<T> = std::result::Result<T, WifiError>;