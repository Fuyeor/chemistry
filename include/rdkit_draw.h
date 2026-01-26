// include/rdkit_draw.h

#pragma once
#include <memory>

#include "rust/cxx.h"

namespace chemistry {

// Render ordinary molecules
rust::String get_svg(const rust::String &smiles, int width, int height);

// Render chemical reactions (new)
rust::String get_rxn_svg(const rust::String &smiles, int width, int height);

}  // namespace chemistry