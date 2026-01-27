# ==========================================
# Stage 1: The Builder - Ubuntu based (Matched to RDKit)
# ==========================================

# Ensure system library versions and RDKit are perfectly matched using Ubuntu 22.04
FROM ubuntu:22.04 AS builder

# Avoid interactive prompts during apt installation
ENV DEBIAN_FRONTEND=noninteractive

# Install build tools, Rust dependencies, and Boost 1.74
RUN apt-get update && apt-get install -y \
    curl \
    wget \
    tar \
    build-essential \
    pkg-config \
    libssl-dev \
    libboost-all-dev \
    && rm -rf /var/lib/apt/lists/*

# Manually install Rust
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
# Add cargo to PATH
ENV PATH="/root/.cargo/bin:${PATH}"

# Download and extract RDKit
WORKDIR /opt
ARG RDKIT_URL="https://github.com/Fuyeor/chemistry/releases/download/v2024.09.1/rdkit_2024_09_1_ubuntu_22_04_amd64.tar.gz"
RUN wget -q -O rdkit.tar.gz ${RDKIT_URL} && \
    mkdir rdkit && \
    tar -xzf rdkit.tar.gz -C rdkit --strip-components=1 && \
    rm rdkit.tar.gz

# Set environment variables
ENV RDKIT_DIR=/opt/rdkit
ENV LD_LIBRARY_PATH=/opt/rdkit/build/lib

# Compile the project
WORKDIR /app
COPY . .
RUN cargo build --release

# ==========================================
# Stage 2: The Runtime
# ==========================================

FROM ubuntu:22.04

# Install the required Boost libraries for runtime
RUN apt-get update && apt-get install -y \
    libboost-serialization1.74.0 \
    libboost-iostreams1.74.0 \
    libboost-system1.74.0 \
    libboost-regex1.74.0 \
    libfreetype6 \
    libpixman-1-0 \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy the RDKit library
COPY --from=builder /opt/rdkit/build/lib/*.so* /usr/local/lib/

# Copy the compiled program
COPY --from=builder /app/target/release/chemistry-fuyeor-net /usr/local/bin/

# Set the dynamic link path
ENV LD_LIBRARY_PATH=/usr/local/lib

# Start app
EXPOSE 30001
CMD ["chemistry-fuyeor-net"]