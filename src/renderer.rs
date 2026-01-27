// src/renderer.rs

use crate::{config::Config, error::AppError};
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};

// Define FFI bridge
#[cxx::bridge(namespace = "chemistry")]
mod ffi {
    unsafe extern "C++" {
        // The include here is for cxx to generate code
        // As long as we have configured the search path in build.rs, we can just write the filename here
        include!("rdkit_draw.h");

        // Import C++ functions
        fn get_svg(smiles: &String, width: i32, height: i32) -> Result<String>;
        fn get_rxn_svg(smiles: &String, width: i32, height: i32) -> Result<String>;
        fn get_canonical_smiles(smiles: &String) -> Result<String>;
    }
}

// Public Rust function
pub fn render_smiles(smiles: &str) -> Result<String, AppError> {
    // Get global configuration
    let config = Config::global();

    // Normalization is only calculated when caching is enabled
    if let Some(cache_dir) = &config.cache_dir {
        // Obtaining Canonical SMILES
        let canonical_smiles = if smiles.contains(">>") {
            // There is currently no widely accepted standardized method for reactive SMILES
            // so we will skip it for now.
            smiles.to_string()
        } else {
            ffi::get_canonical_smiles(&smiles.to_string())
                .map_err(|_| AppError::SmilesParsingError)?
        };

        let cache_path = get_cache_path(cache_dir, &canonical_smiles);

        // Check the cache
        if cache_path.exists() {
            // Cache hit! Read and return directly
            if let Ok(svg_data) = fs::read_to_string(&cache_path) {
                return Ok(svg_data);
            }
        }

        // Cache miss, call C++ rendering
        let svg_data = render_core(&canonical_smiles)?;

        // Write to file (ignore errors; cache write failure should not affect the main process)
        fs::write(cache_path, &svg_data).ok();

        return Ok(svg_data);
    } else {
        // Disable caching mode
        return render_core(smiles);
    }
}

// Calculate the cache file path based on SMILES
fn get_cache_path(base_dir: &str, smiles: &str) -> PathBuf {
    let mut hasher = Sha256::new();
    hasher.update(smiles.as_bytes());
    let hash = hasher.finalize();
    let hex_hash = hex::encode(hash);

    // Use the first two characters of the hash as the subdirectory
    let sub_dir = &hex_hash[0..2];
    let file_name = format!("{}.svg", hex_hash);

    PathBuf::from(base_dir).join(sub_dir).join(file_name)
}

// Calls the C++ core rendering
fn render_core(smiles: &str) -> Result<String, AppError> {
    let is_reaction = smiles.contains(">>");

    let result = if is_reaction {
        // Reactions are usually quite long, so we give them a wider canvas.
        // A slightly higher canvas is fine, SVG will scale.
        ffi::get_rxn_svg(&smiles.to_string(), 800, 300)
    } else {
        // Use a square canvas for ordinary molecules.
        ffi::get_svg(&smiles.to_string(), 400, 400)
    };

    result.map_err(|e| {
        // Unified error handling
        if e.what().contains("SMILES") || e.what().contains("Reaction") {
            AppError::SmilesParsingError
        } else {
            tracing::error!("RDKit Internal Error: {}", e.what());
            AppError::RenderingError
        }
    })
}
