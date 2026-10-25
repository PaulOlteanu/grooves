use anyhow::anyhow;
use axum::Json;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use rspotify::ClientError;
use tracing::{debug, warn};

use crate::api::error::ErrorResponse;

#[allow(dead_code)]
#[derive(Debug)]
pub enum GroovesError {
    NotFound,
    Unauthorized,
    Forbidden(String),
    InvalidRequest(String),
    InternalError(anyhow::Error),
}

pub type GroovesResult<T> = Result<T, GroovesError>;

impl From<anyhow::Error> for GroovesError {
    fn from(error: anyhow::Error) -> Self {
        Self::InternalError(error)
    }
}

impl From<ClientError> for GroovesError {
    fn from(error: ClientError) -> Self {
        Self::InternalError(anyhow!(error))
    }
}

impl From<sqlx::Error> for GroovesError {
    fn from(error: sqlx::Error) -> Self {
        Self::InternalError(anyhow!(error))
    }
}

impl IntoResponse for GroovesError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            Self::NotFound => (StatusCode::NOT_FOUND, "not found".to_owned()),
            Self::Unauthorized => (StatusCode::UNAUTHORIZED, "unauthorized".to_owned()),
            Self::Forbidden(message) => (StatusCode::FORBIDDEN, message),
            Self::InvalidRequest(message) => (StatusCode::BAD_REQUEST, message),
            Self::InternalError(error) => {
                warn!("internal server error: {error:#}");
                // Don't leak internal details to the client
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal server error".to_owned(),
                )
            }
        };

        if status.is_client_error() {
            debug!(%status, message, "responding with error");
        }

        (status, Json(ErrorResponse { message })).into_response()
    }
}

/// The HTTP status Spotify responded with, if the request got that far
pub fn spotify_status(error: &ClientError) -> Option<u16> {
    match error {
        ClientError::Http(http_error) => match http_error.as_ref() {
            rspotify::http::HttpError::StatusCode(response) => Some(response.status().as_u16()),
            _ => None,
        },
        _ => None,
    }
}
