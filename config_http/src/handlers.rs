use axum::{
    extract::{Path, State},
    Json,
};

use crate::{AppState};
use crate::models::{SetConfigRequest, ApiResponse};


// GET config
pub async fn get_config(
    Path((ns, key)): Path<(String, String)>,
    State(state): State<AppState>,
) -> Json<ApiResponse<Option<String>>> {

    let value = state.store.get(&ns, &key);

    Json(ApiResponse {
        success: true,
        data: value
    })
}


// PUT config
pub async fn set_config(
    Path((ns, key)): Path<(String, String)>,
    State(state): State<AppState>,
    Json(payload): Json<SetConfigRequest>,
) -> Json<ApiResponse<u64>> {

    if payload.value.is_empty() {
        return Json(ApiResponse {
            success: false,
            data: 0
        });
    }

    let version = state.store.set(
        &ns,
        &key,
        payload.value.clone()
    );

    // notify tcp subscribers
    state.tcp_server.notify_change(
        &ns,
        &key,
        Some(payload.value)
    );

    Json(ApiResponse {
        success: true,
        data: version
    })
}


// DELETE config
pub async fn delete_config(
    Path((ns, key)): Path<(String, String)>,
    State(state): State<AppState>,
) -> Json<ApiResponse<u64>> {

    let version = state.store.delete(&ns, &key);

    state.tcp_server.notify_change(
        &ns,
        &key,
        None
    );

    Json(ApiResponse {
        success: true,
        data: version
    })
}


// GET namespace
pub async fn get_namespace(
    Path(ns): Path<String>,
    State(state): State<AppState>,
) -> Json<ApiResponse<Vec<(String, String)>>> {

    let values = state.store.get_namespace(&ns);

    Json(ApiResponse {
        success: true,
        data: values
    })
}


// health endpoint
pub async fn health() -> &'static str {
    "ConfigHub API OK"
}


// metrics endpoint
pub async fn metrics(
    State(state): State<AppState>,
) -> Json<ApiResponse<usize>> {

    let total = state.store
        .get_namespace("db")
        .len();

    Json(ApiResponse {
        success: true,
        data: total
    })
}