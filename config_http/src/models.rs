use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct SetConfigRequest {
    pub value: String
}

#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: T,
}