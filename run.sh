#!/bin/bash

# 1. Force specify the RDKit location
export RDKIT_DIR=$HOME/rdkit

# 2. Force RDKit library path to be at the very beginning!
# This will make the system prioritize library over the system's unreliable libraries
export LD_LIBRARY_PATH=$RDKIT_DIR/build/lib:$LD_LIBRARY_PATH

# 3. Print confirmation (for debugging)
echo "Running with RDKit libs from: $RDKIT_DIR/build/lib"

# 4. Start
./target/debug/chemistry-fuyeor-net