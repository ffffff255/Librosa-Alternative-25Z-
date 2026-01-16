set windows-shell := ["cmd.exe", "/c"]


# 1️⃣ Build Rust backend and generate Python stubs
[working-directory: 'frontend']
build-backend:
    uv sync --no-install-project
    cargo run --bin stub_gen --manifest-path ../backend/Cargo.toml --release --features python
    uv run --only-dev maturin build --release --manifest-path ../backend/Cargo.toml

# 2️⃣ Copy Rust .so/.pyd into frontend package
copy-backend:
    # Remove old backend folder
    rm -rf frontend/_backend
    mkdir -p frontend/_backend
    touch frontend/_backend/__init__.py
    # Copy the compiled extension
    cp backend/target/maturin/liblibrosa_alternative_backend*.so frontend/_backend/librosa_alternative_backend.so  2>/dev/null || true
    cp backend/target/maturin/liblibrosa_alternative_backend*.pyd frontend_backend/librosa_alternative_backend.pyd 2>/dev/null || true

# 3️⃣ Build the frontend wheel
build-frontend: 
    just copy-backend
    uv build --wheel --sdist --out-dir dist --config-setting="--egg-base=dist"

# 4️⃣ Full build
build-whole:
    just build-backend
    just build-frontend

# 5️⃣ Run backend tests
test-backend:
    cargo test --manifest-path ../backend/Cargo.toml --release --no-default-features

# 6️⃣ Run frontend tests
test-frontend:
    uv run pytest

# 7️⃣ Run all tests
test-all:
    just test-backend
    just test-frontend

# 8️⃣ Clean build artifacts
clean:
    rm -rf backend/target
    rm -rf .venv
    rm -rf librosa_alternative/_backend
    rm -rf dist
    rm -rf librosa_alternative.egg-info
    rm -rf librosa_alternative
    rm -rf frontend/backend
    rm -rf frontend/dist
    rm -rf build
    rm -rf frontend/_backend

clean-caches:
    rm -rf __pycache__
    rm -rf tests/__pycache__
    rm -rf visualization/__pycache__
    rm -rf .pytest_cache

clean-all:
    just clean
    just clean-caches
    cargo update --manifest-path ../backend/Cargo.toml
