// src/handlers.rs

use crate::{error::AppError, renderer};
use axum::{
    extract::Query,
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
};
use serde::Deserialize;

// Define the structure for the URL query parameters
#[derive(Debug, Deserialize)]
pub struct DepictQuery {
    smiles: String,
}

// The core function for handling /chemistry GET requests
pub async fn get_chemistry(
    Query(params): Query<DepictQuery>,
) -> Result<impl IntoResponse, AppError> {
    // Use the function we encapsulated in renderer.rs
    let svg_data = renderer::render_smiles(&params.smiles)?;

    // Set the HTTP response headers to tell the browser that this is an SVG image
    let mut headers = HeaderMap::new();

    headers.insert(header::CONTENT_TYPE, "image/svg+xml".parse().unwrap());
    headers.insert(
        header::CACHE_CONTROL,
        "public, max-age=31536000, immutable".parse().unwrap(),
    );

    Ok((StatusCode::OK, headers, svg_data))
}
