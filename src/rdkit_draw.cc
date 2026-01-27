// src/rdkit_draw.cc

#include "rdkit_draw.h"

#include <GraphMol/GraphMol.h>
#include <GraphMol/MolDraw2D/MolDraw2DSVG.h>
#include <GraphMol/SmilesParse/SmilesParse.h>

// Include the header files related to reaction
#include <GraphMol/ChemReactions/Reaction.h>
#include <GraphMol/ChemReactions/ReactionParser.h>

#include <string>

namespace chemistry {

// Ordinary molecular rendering
rust::String get_svg(const rust::String &smiles, int width, int height) {
    // Convert rust::String to C++ std::string for RDKit
    std::string cpp_smiles(smiles.data(), smiles.size());

    // Regular RDKit operations
    std::unique_ptr<RDKit::ROMol> mol(RDKit::SmilesToMol(cpp_smiles));

    if (!mol) {
        throw std::runtime_error("Invalid SMILES string");
    }

    RDKit::MolDraw2DSVG drawer(width, height);

    drawer.drawMolecule(*mol);
    drawer.finishDrawing();

    // Get the SVG result (std::string)
    std::string svg_text = drawer.getDrawingText();

    // Convert std::string back to rust::String and return it to Rust
    return rust::String(svg_text);
}

// Chemical Reaction Rendering
rust::String get_rxn_svg(const rust::String &smiles, int width, int height) {
    std::string cpp_smiles(smiles.data(), smiles.size());

    // parse the reaction
    std::unique_ptr<RDKit::ChemicalReaction> rxn(
        RDKit::v2::ReactionParser::ReactionFromSmiles(cpp_smiles));

    if (!rxn) {
        throw std::runtime_error("Invalid Reaction SMILES");
    }

    RDKit::MolDraw2DSVG drawer(width, height);

    // draw the reaction
    drawer.drawReaction(*rxn);
    drawer.finishDrawing();

    return rust::String(drawer.getDrawingText());
}

// Get Canonical SMILES
rust::String get_canonical_smiles(const rust::String &smiles) {
    std::string cpp_smiles(smiles.data(), smiles.size());

    // Parsing SMILES
    std::unique_ptr<RDKit::ROMol> mol(RDKit::SmilesToMol(cpp_smiles));

    // If parsing fails, return the original value as is
    // allowing the upper layer to handle the error.
    if (!mol) {
        return smiles;
    }

    // Convert back to canonical SMILES
    std::string canonical_smiles = RDKit::MolToSmiles(*mol, true);

    return rust::String(canonical_smiles);
}

}  // namespace chemistry