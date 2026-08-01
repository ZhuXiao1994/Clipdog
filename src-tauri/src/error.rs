use crate::services::ServiceError;
use crate::storage::StorageError;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct AppError { pub code: String, pub message: String }

impl From<StorageError> for AppError {
    fn from(error: StorageError) -> Self { Self { code: "storage_error".into(), message: error.to_string() } }
}

impl From<ServiceError> for AppError {
    fn from(error: ServiceError) -> Self { Self { code: "service_error".into(), message: error.to_string() } }
}
