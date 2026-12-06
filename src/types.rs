use serde::Serialize;

use crate::prelude::*;

#[derive(Debug)]
pub enum ApiError {
    NotFound,
    InvalidInput(String),
    InternalError,
    Unauthorized,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let (status, error_message) = match self {
            ApiError::NotFound => (StatusCode::NOT_FOUND, "Data not found".to_string()),
            ApiError::InvalidInput(msg) => (StatusCode::BAD_REQUEST, msg),
            ApiError::InternalError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error".to_string(),
            ),
            ApiError::Unauthorized => (StatusCode::UNAUTHORIZED, "Access denied".to_string()),
        };

        let body = Json(json!({"error": error_message}));
        (status, body).into_response()
    }
}

#[derive(Deserialize)]
pub struct LoginUserInfo {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct RegisterUserInfo {
    pub name: String,
    pub lastname: String,
    pub email: String,
    pub password: String,
}

#[derive(Deserialize, Serialize, sqlx::FromRow)]
pub struct UserInfo {
    pub name: String,
    pub lastname: String,
}
#[derive(Deserialize)]
pub struct Config {
    pub server_config: ServerConfiguration,
    pub db_config: DatabaseConfiguration,
}
#[derive(Deserialize)]
pub struct ServerConfiguration {
    pub ip: Ipv4Addr,
    pub port: u16,
}
#[derive(Deserialize)]
pub struct DatabaseConfiguration {
    pub url: String,
    pub max_connections: u32,
}
