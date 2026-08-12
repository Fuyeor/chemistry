// src/renderer.rs
use crate::{config::Config, cpk::apply_cpk_variables, error::AppError, handlers::RenderConfig};
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};
use svag::minify;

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
pub fn render_smiles(smiles: &str, config: Option<RenderConfig>) -> Result<String, AppError> {
    // Get global configuration
    let global_config = Config::global();

    // Normalization is only calculated when caching is enabled
    let raw_svg_data = if let Some(cache_dir) = &global_config.cache_dir {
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

        // Ensure the parent directory exists
        if let Some(parent) = cache_path.parent() {
            fs::create_dir_all(parent).ok();
        }

        // Attempt to read the cache
        if cache_path.exists() {
            if let Ok(data) = fs::read_to_string(&cache_path) {
                // Hit! Use directly
                data
            } else {
                // Read failed (rare), recalculate
                let data = generate(&canonical_smiles)?;
                fs::write(&cache_path, &data).ok(); // Fix cache
                data
            }
        } else {
            // Missed, recalculate
            let data = generate(&canonical_smiles)?;
            fs::write(&cache_path, &data).ok();
            data
        }
    } else {
        // Disable caching mode
        generate(smiles)?
    };

    // Response-time processing:
    // If config exists, inject <style> overridden variables.
    if let Some(cfg) = config {
        if let Some(colors) = cfg.color {
            let mut style_vars = String::new();
            for (atom, hex) in colors {
                let safe_hex = if hex.starts_with('#') {
                    hex
                } else {
                    format!("={}", hex).replace('=', "#")
                };
                // Convert to lowercase to match variables such as --smiles-o / --smiles-c
                style_vars.push_str(&format!("--smiles-{}: {}; ", atom.to_lowercase(), safe_hex));
            }
            if !style_vars.is_empty() {
                let inject_style = format!("<style>:root {{ {} }}</style>", style_vars);
                return Ok(raw_svg_data.replacen('>', &format!(">{}", inject_style), 1));
            }
        }
    }

    Ok(raw_svg_data)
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
fn generate(smiles: &str) -> Result<String, AppError> {
    let is_reaction = smiles.contains(">>");

    let raw_result = if is_reaction {
        // Reactions are usually quite long, so we give them a wider canvas.
        // A slightly higher canvas is fine, SVG will scale.
        ffi::get_rxn_svg(&smiles.to_string(), 800, 300)
    } else {
        // Use a square canvas for ordinary molecules.
        ffi::get_svg(&smiles.to_string(), 400, 400)
    };

    let raw_svg = raw_result.map_err(|e| {
        // Unified error handling
        if e.what().contains("SMILES") || e.what().contains("Reaction") {
            AppError::SmilesParsingError
        } else {
            tracing::error!("RDKit Internal Error: {}", e.what());
            AppError::RenderingError
        }
    })?;

    // Extract `<svg`` node
    let svg_start = raw_svg.find("<svg").unwrap_or(0);
    let mut clean_svg = raw_svg[svg_start..].to_string();

    // Clear unused namespaces and deprecated attributes
    clean_svg = clean_svg
        .replace("xmlns:rdkit='http://www.rdkit.org/xml'", "")
        .replace("xml:space='preserve'", "")
        .replace("version='1.1'", "")
        .replace("baseProfile='full'", "")
        .replace("fill-rule:evenodd;", "")
        .replace("fill:none;", "")
        .replace("stroke-linecap:butt;", "")
        .replace("stroke-linejoin:miter;", "")
        .replace("stroke-opacity:1", "")
        .replace(".0px", "");

    // Inject CPK dynamic CSS variables
    clean_svg = apply_cpk_variables(&clean_svg);

    // Compress SVG
    let final_svg = minify(&clean_svg).unwrap_or(clean_svg);

    Ok(final_svg)
}
