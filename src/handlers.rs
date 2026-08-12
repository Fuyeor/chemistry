// src/handlers.rs
use crate::{error::AppError, renderer};
use axum::{
    extract::Query,
    http::{HeaderMap, StatusCode, header},
    response::IntoResponse,
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use tracing::info;

// configuration from URL
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RenderConfig {
    pub color: Option<HashMap<String, String>>,
}

// Define the structure for the URL query parameters
#[derive(Debug, Deserialize)]
pub struct DepictQuery {
    pub smiles: Option<String>,
    pub name: Option<String>,
    pub config: Option<String>,
}

// The core function for handling /chemistry GET requests
pub async fn get_chemistry(
    Query(params): Query<DepictQuery>,
) -> Result<impl IntoResponse, AppError> {
    // Obtain the final SMILES
    let target_smiles = match (params.smiles, params.name) {
        // User sent SMILES
        (Some(s), None) => s,
        // User provided name ->  call PubChem to convert it
        (None, Some(n)) => fetch_smiles_from_pubchem(&n).await?,
        (Some(_), Some(_)) => {
            return Err(AppError::InvalidInput(
                "Cannot provide both 'smiles' and 'name'".into(),
            ));
        }
        (None, None) => {
            return Err(AppError::InvalidInput(
                "Must provide either 'smiles' or 'name'".into(),
            ));
        }
    };

    // parse JSON configuration
    let parsed_config = match params.config {
        Some(json_str) => Some(
            serde_json::from_str::<RenderConfig>(&json_str)
                .map_err(|_| AppError::InvalidInput("Invalid JSON config format".into()))?,
        ),
        None => None,
    };

    // Use the function we encapsulated in renderer.rs
    let svg_data = renderer::render_smiles(&target_smiles, parsed_config)?;

    // Set the HTTP response headers to tell the browser that this is an SVG image
    let mut headers = HeaderMap::new();

    headers.insert(header::CONTENT_TYPE, "image/svg+xml".parse().unwrap());
    headers.insert(
        header::CACHE_CONTROL,
        "public, max-age=31536000, immutable".parse().unwrap(),
    );

    Ok((StatusCode::OK, headers, svg_data))
}

async fn fetch_smiles_from_pubchem(name: &str) -> Result<String, AppError> {
    // For simplicity, we'll use URL encoding here;
    // PubChem will handle many situations automatically.
    let url = format!(
        "https://pubchem.ncbi.nlm.nih.gov/rest/pug/compound/name/{}/property/IsomericSMILES/JSON",
        name
    );

    // Request PubChem
    let resp = reqwest::get(&url).await.map_err(|e| {
        tracing::error!("PubChem Request Failed: {:?}", e);
        AppError::PubChemError
    })?;

    // Check the status code
    if resp.status().as_u16() == 404 {
        return Err(AppError::NameNotFound);
    }

    if !resp.status().is_success() {
        return Err(AppError::PubChemError);
    }

    // Parsing JSON
    let json: Value = resp.json().await.map_err(|_| AppError::PubChemError)?;

    // Extract SMILES
    // The JSON structure is usually: PropertyTable -> Properties -> [0] -> SMILES
    let smiles = json["PropertyTable"]["Properties"][0]["SMILES"]
        .as_str()
        .ok_or(AppError::NameNotFound)?
        .to_string();

    info!("✅ Found SMILES for '{}': {}", name, smiles);
    Ok(smiles)
}
