// stackpy-core/src/response.rs
//! Response helpers (placeholder).
//! Keep utilities for building consistent responses here.

use axum::response::IntoResponse;

/// Wraps body + status into a response (placeholder example).
pub fn to_response<T: IntoResponse>(r: T) -> T {
    r
}
