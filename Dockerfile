# =============================================================================
# Rav — Multi-stage Docker build
# =============================================================================
# Stage 1: Frontend static export (Next.js via bun)
# Stage 2: Leptonica + Tesseract (static) and OCR language data
# Stage 3: Backend release build (Rust/Axum)
# Stage 4: Minimal runtime image (Debian bookworm-slim)
# =============================================================================

# ---------------------------------------------------------------------------
# Stage 1 — Frontend build
# ---------------------------------------------------------------------------
FROM node:24-bookworm-slim AS frontend-build

ARG NEXT_PUBLIC_BASE_PATH
ENV NEXT_PUBLIC_BASE_PATH=${NEXT_PUBLIC_BASE_PATH}

WORKDIR /app/frontend

# Install bun inside the node image (avoids SIGILL on CI runners)
RUN npm install -g bun

# Copy dependency manifests first for layer caching
COPY frontend/package.json frontend/bun.lock ./
RUN bun install

# The frontend unit tests import rave-office's bridge modules from deploy/office,
# and Next's build type-checks them.
COPY deploy/office /app/deploy/office

# Copy remaining frontend source and build static export
COPY frontend/ .
# Stickers are gitignored assets; only enable the feature if they're actually present.
RUN if [ -f public/stickers/manifest.json ]; then export NEXT_PUBLIC_FEATURE_STICKERS=true; else export NEXT_PUBLIC_FEATURE_STICKERS=false; fi && bun run build

# ---------------------------------------------------------------------------
# Stage 2 — OCR: Leptonica and Tesseract as static libraries, linked into the
# server (cargo feature `ocr`), and tessdata_fast language data
# (OCR_LANGUAGES, see docs/search.md). Only rebuilt when the
# scripts change.
# ---------------------------------------------------------------------------
FROM rust:1-bookworm AS ocr-libs

RUN apt-get update \
    && apt-get install -y --no-install-recommends cmake ninja-build \
    && rm -rf /var/lib/apt/lists/*

COPY scripts/build-tesseract.sh /tmp/build-tesseract.sh
RUN /tmp/build-tesseract.sh /opt/ocr

# Rave's 12 interface languages (OCR_LANGS picks among them).
ARG OCR_LANGUAGES="eng swe dan deu spa fin fra ita nor nld por rus"
COPY scripts/fetch-tessdata.sh /tmp/fetch-tessdata.sh
RUN /tmp/fetch-tessdata.sh /opt/tessdata $OCR_LANGUAGES

# ---------------------------------------------------------------------------
# Stage 3 — Backend build
# ---------------------------------------------------------------------------
FROM rust:1-bookworm AS backend-build

# libclang: the Tesseract and Leptonica bindings are generated at build time.
RUN apt-get update \
    && apt-get install -y --no-install-recommends libclang-dev \
    && rm -rf /var/lib/apt/lists/*
COPY --from=ocr-libs /opt/ocr /opt/ocr
ENV PKG_CONFIG_PATH=/opt/ocr/lib/pkgconfig

WORKDIR /app/backend

# Cargo features: chat (matrix), the built-in OCR (ocr) and HEIC/HEIF
# photos (heic: OCR, thumbnails and previews) are in the published image and
# the release tarballs. --build-arg CARGO_FEATURES= builds without them.
ARG CARGO_FEATURES="matrix ocr heic"

# Copy manifests first for dependency caching
COPY backend/Cargo.toml backend/Cargo.lock backend/build.rs ./
# Patched crates ([patch.crates-io] in Cargo.toml), needed to resolve dependencies.
COPY backend/vendor/ vendor/

# Create a dummy main.rs so cargo can resolve and compile all dependencies.
# This layer is cached as long as Cargo.toml / Cargo.lock don't change. The
# migrations are not copied yet: only the real crate embeds them (refinery's
# embed_migrations!), and copying them here would rebuild every dependency
# whenever a migration is added.
RUN mkdir src && echo "fn main() {}" > src/main.rs \
    && cargo build --release --locked --features "$CARGO_FEATURES" \
    && rm -rf src

# Copy real source and migrations, then rebuild. Cargo detects the source
# change and recompiles only the project crate, reusing cached dependencies.
COPY backend/src/ src/
COPY backend/migrations/ migrations/
COPY backend/migrations_server/ migrations_server/
RUN touch src/main.rs && cargo build --release --locked --features "$CARGO_FEATURES"

# ---------------------------------------------------------------------------
# rave-office-convert (deploy/office/convert): the Word/PowerPoint converter
# of the rave-office image, also in the release tarballs for installs without
# Docker (deploy/lxc: rave-admin office). Standard library only; built on
# bookworm like the server, so it runs on glibc 2.36. Only the release
# export below needs it, so the image build skips it.
# ---------------------------------------------------------------------------
FROM rust:1-bookworm AS office-convert-build
WORKDIR /src
COPY deploy/office/convert/Cargo.toml deploy/office/convert/Cargo.lock ./
COPY deploy/office/convert/src ./src
RUN cargo build --release --locked

# ---------------------------------------------------------------------------
# Release artifacts — only the built binary and the static frontend, for the
# release tarballs (scripts/package-release.sh). CI exports it with
#   docker buildx build --target release-artifacts -o type=local,dest=DIR .
# which reuses the layers of the image build (nothing is compiled twice).
# It sits before the runtime stage so the runtime stays the default target.
# ---------------------------------------------------------------------------
FROM scratch AS release-artifacts
COPY --from=backend-build /app/backend/target/release/rav-email-server /bin/rav-email-server
COPY --from=frontend-build /app/frontend/out /web
COPY --from=ocr-libs /opt/tessdata /tessdata
COPY --from=office-convert-build /src/target/release/rave-office-convert /bin/rave-office-convert

# ---------------------------------------------------------------------------
# Stage 4 — Runtime
# ---------------------------------------------------------------------------
FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the release binary and frontend static files
COPY --from=backend-build /app/backend/target/release/rav-email-server .
COPY --from=frontend-build /app/frontend/out ./static
# OCR language data (OCR_TESSDATA's default): Rave's interface languages.
COPY --from=ocr-libs /opt/tessdata /usr/share/rave/tessdata

# Configure defaults (overridable at runtime)
ENV STATIC_DIR=/app/static
ENV DATA_DIR=/data
ENV PORT=3001
ENV HOST=0.0.0.0
ENV BASE_PATH=

EXPOSE 3001

# The binary asks its own /api/health (HOST, PORT, BASE_PATH as the server
# reads them). Docker only: an OCI image (what CI publishes) drops HEALTHCHECK,
# so Podman needs `HealthCmd=/app/rav-email-server healthcheck` in the Quadlet
# file (docs/virtualmin.md).
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s \
    CMD ["/app/rav-email-server", "healthcheck"]

# Exec form: the server is PID 1 and gets SIGTERM itself (it shuts down
# gracefully, see backend/src/shutdown.rs); no shell or init in between.
CMD ["./rav-email-server"]
