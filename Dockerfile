# Workshop environment: Node.js LTS + native circom compiler.
# Build for both architectures (Intel/Windows and Apple Silicon/ARM):
#   docker buildx build --platform linux/amd64,linux/arm64 -t vani0xff/zk-workshop:latest --push .

# ---- Stage 1: build circom from source (official iden3 repo, pinned tag) ----
FROM rust:1-slim-bookworm AS circom-builder

# Must match `zkit.compilerVersion` in hardhat.config.ts
ARG CIRCOM_VERSION=v2.2.2

RUN apt-get update && apt-get install -y --no-install-recommends git ca-certificates \
    && rm -rf /var/lib/apt/lists/*

RUN git clone --depth 1 --branch ${CIRCOM_VERSION} https://github.com/iden3/circom.git /circom \
    && cargo install --locked --path /circom/circom --root /out \
    && /out/bin/circom --version

# ---- Stage 2: runtime ----
FROM node:24-slim

RUN apt-get update && apt-get install -y --no-install-recommends git ca-certificates \
    && rm -rf /var/lib/apt/lists/*

COPY --from=circom-builder /out/bin/circom /usr/local/bin/circom
RUN circom --version

# The repository is mounted here at runtime (docker run -v $(pwd):/workspace ...).
# Dependencies are installed into the mounted folder with `npm ci` (see README).
WORKDIR /workspace

CMD ["/bin/bash"]
