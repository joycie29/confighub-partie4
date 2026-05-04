use std::sync::Arc;

use config_core::ConfigStore;
use config_server::ServerState;

#[derive(Clone)]
pub struct AppState {
    pub store: Arc<ConfigStore>,
    pub tcp_server: Arc<ServerState>,
}