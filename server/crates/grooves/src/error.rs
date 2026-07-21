use anyhow::anyhow;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use rspotify::ClientError;
use rspotify::model::IdError;
use tracing::debug;

#[allow(dead_code)]
#[derive(Debug)]
pub enum GroovesError {
    NotFound,
    Unauthorized,
    Forbidden,
    InvalidRequest,
    InternalError(anyhow::Error),
}

pub type GroovesResult<T> = Result<T, GroovesError>;

impl From<anyhow::Error> for GroovesError {
    fn from(error: anyhow::Error) -> Self {
        Self::InternalError(error)
    }
}

impl From<IdError> for GroovesError {
    fn from(error: IdError) -> Self {
        Self::InternalError(anyhow!(error))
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
        debug!(error = ?self, "responding with error");

        match self {
            Self::Unauthorized => (StatusCode::UNAUTHORIZED).into_response(),
            Self::Forbidden => (StatusCode::FORBIDDEN).into_response(),
            Self::InvalidRequest => (StatusCode::BAD_REQUEST).into_response(),
            Self::NotFound => (StatusCode::NOT_FOUND).into_response(),
            Self::InternalError(error) => {
                debug!(error = error.source(), "error source {:?}", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error.to_string()).into_response()
            }
        }
    }
}
