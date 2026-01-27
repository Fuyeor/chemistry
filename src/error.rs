// src/error.rs

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use thiserror::Error;

// Define all possible error types in our application
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Invalid SMILES string")]
    SmilesParsingError,

    #[error("Failed to render molecule")]
    RenderingError,

    #[error("Invalid input: {0}")]
    InvalidInput(String),

    #[error("Chemical name not found")]
    NameNotFound,

    #[error("Failed to connect to chemical database")]
    PubChemError,
}

// Implement the IntoResponse trait so that our errors can be automatically converted into HTTP responses by Axum
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            // Treat rendering errors as 400 (Bad Request) because usually the user entered incorrect SMILES
            AppError::SmilesParsingError => (StatusCode::BAD_REQUEST, self.to_string()),
            AppError::RenderingError => (StatusCode::BAD_REQUEST, self.to_string()),
            AppError::InvalidInput(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            AppError::NameNotFound => (StatusCode::NOT_FOUND, self.to_string()),
            AppError::PubChemError => (StatusCode::BAD_GATEWAY, self.to_string()),
        };

        (status, error_message).into_response()
    }
}
