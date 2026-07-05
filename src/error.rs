use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

/// Wraps any error into a plain-text 400 response, so handlers can just use
/// `?` instead of hand-rolling error conversions.
pub struct AppError(anyhow::Error);

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        (StatusCode::BAD_REQUEST, self.0.to_string()).into_response()
    }
}

impl<E> From<E> for AppError
where
    E: Into<anyhow::Error>,
{
    fn from(err: E) -> Self {
        AppError(err.into())
    }
}
