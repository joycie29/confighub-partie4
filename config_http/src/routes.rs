use axum::{
    Router,
    routing::{get, put, delete},
    middleware
};

use crate::{
    handlers::*,
    middleware::api_key_auth,
    AppState
};

pub fn create_routes(state: AppState) -> Router {

    Router::new()
        .route("/health", get(health))
        .route("/metrics", get(metrics))

        .route("/config/:ns/:key", get(get_config))
        .route("/config/:ns/:key", put(set_config))
        .route("/config/:ns/:key", delete(delete_config))

        .route("/config/:ns", get(get_namespace))

        .layer(
            middleware::from_fn(api_key_auth)
        )

        .with_state(state)
}