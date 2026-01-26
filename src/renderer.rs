// src/renderer.rs

use crate::error::AppError;

// Define FFI bridge
#[cxx::bridge(namespace = "chemistry")]
mod ffi {
    unsafe extern "C++" {
        // The include here is for Cxx to generate code
        // As long as we have configured the search path in build.rs, we can just write the filename here
        include!("rdkit_draw.h");

        // Import two C++ functions
        fn get_svg(smiles: &String, width: i32, height: i32) -> Result<String>;
        fn get_rxn_svg(smiles: &String, width: i32, height: i32) -> Result<String>;
    }
}

// Public Rust function
pub fn render_smiles(smiles: &str) -> Result<String, AppError> {
    // check: whether it contains ">>"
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
