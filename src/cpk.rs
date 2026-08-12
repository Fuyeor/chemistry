// src/cpk.rs

/// Standard CPK color map:
/// RDKit raw Hex, CSS variable name, default fallback value
pub const CPK_COLOR_MAPPINGS: &[(&str, &str, &str)] = &[
    ("#FFFFFF", "bg", "transparent"),
    ("#000000", "c", "#000000"),
    ("#FF0000", "o", "#FF0000"),
    ("#0000FF", "n", "#0000FF"),
    ("#CCCC00", "s", "#CCCC00"),
    ("#FF7F00", "p", "#FF7F00"),
    ("#008000", "cl", "#008000"),
    ("#7F4C19", "br", "#7F4C19"),
    ("#1FF01F", "f", "#1FF01F"),
    ("#90E0E0", "i", "#90E0E0"),
];

// Batch replace RDKit hardcoded Hexes with CSS variables
pub fn apply_cpk_variables(svg: &str) -> String {
    let mut result = svg.to_string();
    for (hex, var, default_val) in CPK_COLOR_MAPPINGS {
        let replacement = format!("var(--smiles-{}, {})", var, default_val);
        result = result.replace(hex, &replacement);
    }
    result
}
