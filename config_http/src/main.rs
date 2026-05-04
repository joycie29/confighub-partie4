use std::net::SocketAddr;
use std::sync::Arc;

use axum::serve;
use tokio::net::TcpListener;

use config_core::ConfigStore;
use config_server::ServerState;

// modules internes
mod handlers;
mod middleware;
mod models;
mod routes;
mod state;

// imports corrects
use routes::create_routes;
use state::AppState;

#[tokio::main]
async fn main() {
    println!("Starting ConfigHub HTTP API...");

    // Store partagé
    let store = Arc::new(ConfigStore::new());

    // TCP server state partagé
    let tcp_state = Arc::new(
        ServerState::new(store.clone())
    );

    // Etat global HTTP
    let state = AppState {
        store,
        tcp_server: tcp_state,
    };

    // Création routes
    let app = create_routes(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));

    println!(
        "HTTP API running on http://{}",
        addr
    );

    let listener = TcpListener::bind(addr)
        .await
        .unwrap();

    serve(listener, app)
        .await
        .unwrap();
}