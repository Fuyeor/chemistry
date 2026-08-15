// build.rs

fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();

    // Monitor these two files
    println!("cargo:rerun-if-changed=src/rdkit_draw.cc");
    println!("cargo:rerun-if-changed=include/rdkit_draw.h");

    let rdkit_dir = std::env::var("RDKIT_DIR").unwrap_or_else(|_| {
        let home = std::env::var("HOME").expect("HOME not set");
        format!("{}/rdkit", home)
    });

    cxx_build::bridge("src/renderer.rs")
        .file("src/rdkit_draw.cc")
        .include(format!("{}/include/rdkit", rdkit_dir))
        // Add the include folder in the project root directory to the search path
        .include(format!("{}/include", manifest_dir))
        // Tell the compiler: Look for header files in the source code directory Code
        .include(format!("{}/Code", rdkit_dir))
        // Local src directory
        .include(format!("{}/src", manifest_dir))
        // RDKit 2025.03 and newer require C++20; C++20 remains compatible with the older artifact.
        .flag_if_supported("-std=c++20")
        .compile("rdkit_bridge");

    println!("cargo:rustc-link-search=native={}/build/lib", rdkit_dir);

    let libs = vec![
        "RDKitMolDraw2D",   // Graph drawing (top layer)
        "RDKitSmilesParse", // Parses SMILES (depends on GraphMol)
        "RDKitChemReactions",
        "RDKitGraphMol",    // Core graph structure (depends on below)
        "RDKitDataStructs", // Data structure
        "RDKitRDGeneral",   // General foundation (bottom layer)
    ];

    for lib in libs {
        println!("cargo:rustc-link-lib=dylib={}", lib);
    }
}
