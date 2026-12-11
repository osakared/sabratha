use poem_openapi::{ApiResponse, payload::Json, Object};
use serde::Serialize;
use std::sync::PoisonError;

#[derive(Serialize, Object, Debug)]
pub struct ErrorPayload {
    message:String
}

impl ErrorPayload {
    fn from(s: String) -> Json<Self> {
        Json(Self { message: s })
    }
}

#[derive(ApiResponse)]
pub enum ApiError {
    #[oai(status = 400)]
    BadInput(Json<ErrorPayload>),
    #[oai(status = 404)]
    NotFound,
    #[oai(status = 500)]
    InternalError(Json<ErrorPayload>)
}

impl From<rusqlite::Error> for ApiError {
    fn from(e: rusqlite::Error) -> Self {
        match e {
            rusqlite::Error::QueryReturnedNoRows => Self::NotFound,
            _ => Self::InternalError(ErrorPayload::from(e.to_string()))
        }
    }
}

impl From<uuid::Error> for ApiError {
    fn from(e: uuid::Error) -> Self {
        ApiError::BadInput(ErrorPayload::from(e.to_string()))
    }
}

impl<T> From<PoisonError<T>> for ApiError {
    fn from(e: PoisonError<T>) -> Self {
        Self::InternalError(ErrorPayload::from(e.to_string()))
    }
}

pub type Response<T> = std::result::Result<T, ApiError>;