use poem_openapi::{ApiResponse, payload::Json};
use std::sync::PoisonError;

#[derive(ApiResponse)]
pub enum ApiError {
    #[oai(status = 400)]
    BadInput(Json<String>),
    #[oai(status = 500)]
    InternalError(Json<String>)
}

impl From<rusqlite::Error> for ApiError {
    fn from(e: rusqlite::Error) -> Self {
        Self::InternalError(Json(e.to_string()))
    }
}

impl From<uuid::Error> for ApiError {
    fn from(e: uuid::Error) -> Self {
        ApiError::BadInput(Json(e.to_string()))
    }
}

impl<T> From<PoisonError<T>> for ApiError {
    fn from(e: PoisonError<T>) -> Self {
        Self::InternalError(Json(e.to_string()))
    }
}

pub type Response<T> = std::result::Result<T, ApiError>;