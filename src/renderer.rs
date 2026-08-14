// src/renderer.rs
use crate::{config::Config, cpk::apply_cpk_variables, error::AppError, handlers::RenderConfig};
use regex::Regex;
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf, sync::LazyLock};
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

const DIMENSION: i32 = 400;
const CACHE_SCHEMA_VERSION: &str = "v2";

static RE_RECT_BG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"<rect[^>]*>\s*</rect>"#).unwrap());
static RE_PATH_D: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"d=['"]([^'"]+)['"]"#).unwrap());
static RE_VIEWBOX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"viewBox=['"][^'"]+['"]"#).unwrap());
static RE_STROKE_WIDTH: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"stroke-width\s*:\s*([^;"]+)"#).unwrap());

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
    hasher.update(CACHE_SCHEMA_VERSION.as_bytes());
    hasher.update([0]);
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
        ffi::get_rxn_svg(&smiles.to_string(), DIMENSION, DIMENSION)
    } else {
        // Use a square canvas for ordinary molecules.
        ffi::get_svg(&smiles.to_string(), DIMENSION, DIMENSION)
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

    // Remove full-screen background <rect> node
    clean_svg = RE_RECT_BG.replace(&clean_svg, "").to_string();

    // Keep the tight viewBox for compact inline embedding. Reaction strokes
    // are marked non-scaling so the compact viewBox does not make them thicker.
    clean_svg = apply_viewbox(&clean_svg);
    if is_reaction {
        clean_svg = apply_non_scaling_strokes(&clean_svg);
    }

    // Attach the background CSS variable directly to the root node of the <svg> tag
    clean_svg = clean_svg.replacen(
        "<svg",
        "<svg style=\"background-color: var(--smiles-bg, transparent);\"",
        1,
    );

    // Remove hard-coded width/height attributes to make the SVG purely vector-responsive.
    let dim_str = DIMENSION.to_string();
    clean_svg = clean_svg
        .replace(&format!("width='{}px'", dim_str), "")
        .replace(&format!("height='{}px'", dim_str), "")
        .replace(&format!("width=\"{}px\"", dim_str), "")
        .replace(&format!("height=\"{}px\"", dim_str), "")
        .replace(&format!("width='{}'", dim_str), "")
        .replace(&format!("height='{}'", dim_str), "")
        .replace(&format!("width=\"{}\"", dim_str), "")
        .replace(&format!("height=\"{}\"", dim_str), "");

    // Clear unused namespaces and deprecated attributes
    clean_svg = clean_svg
        .replace("xmlns:rdkit='http://www.rdkit.org/xml'", "")
        .replace("xml:space='preserve'", "")
        .replace("version='1.1'", "")
        .replace("baseProfile='full'", "")
        .replace("fill-rule:evenodd;", "")
        // In the SVG 1.1/2.0 specification, any `<path>` element without an explicitly specified `fill` attribute
        // will have a default initial value that is black (#000000), so keep it none
        // .replace("fill:none;", "")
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

// Apply tight cropping so both molecules and reactions remain compact when embedded.
fn apply_viewbox(svg: &str) -> String {
    let tight_viewbox = calculate_tight_viewbox(svg);
    RE_VIEWBOX.replace(svg, tight_viewbox.as_str()).to_string()
}

// Keep reaction stroke widths stable when a compact viewBox scales the SVG.
fn apply_non_scaling_strokes(svg: &str) -> String {
    RE_STROKE_WIDTH
        .replace_all(svg, "stroke-width:$1;vector-effect:non-scaling-stroke")
        .into_owned()
}

// Calculate the SVG tight bounding box and return a precise viewBox attribute.
fn calculate_tight_viewbox(svg: &str) -> String {
    let mut min_x = 400.0f64;
    let mut min_y = 400.0f64;
    let mut max_x = 0.0f64;
    let mut max_y = 0.0f64;
    let mut found = false;

    // Extract the extreme coordinates of the d attribute of all paths
    for cap in RE_PATH_D.captures_iter(svg) {
        let path_d = &cap[1];
        let clean_d = path_d.replace(',', " ");
        let mut is_x = true;

        for token in clean_d.split_whitespace() {
            // Skip single-letter SVG instructions (M, L, Q, C, etc.)
            if token.len() == 1 && token.chars().next().map_or(false, |c| c.is_alphabetic()) {
                continue;
            }

            if let Ok(val) = token.parse::<f64>() {
                if (0.0..=400.0).contains(&val) {
                    found = true;
                    if is_x {
                        if val < min_x {
                            min_x = val;
                        }
                        if val > max_x {
                            max_x = val;
                        }
                    } else {
                        if val < min_y {
                            min_y = val;
                        }
                        if val > max_y {
                            max_y = val;
                        }
                    }
                    is_x = !is_x;
                }
            }
        }
    }

    if !found {
        return "viewBox=\"0 0 400 400\"".to_string();
    }

    // Add 6px safe padding margin
    let pad = 6.0;
    let x0 = (min_x - pad).max(0.0);
    let y0 = (min_y - pad).max(0.0);
    let w = (max_x + pad - x0).min(400.0);
    let h = (max_y + pad - y0).min(400.0);

    format!("viewBox=\"{:.1} {:.1} {:.1} {:.1}\"", x0, y0, w, h)
}
