set windows-shell := ["cmd.exe", "/c"]


[working-directory: 'frontend']
build-backend:
    uv sync --no-install-project
    cargo run --bin stub_gen --manifest-path ../backend/Cargo.toml --release --features python
    uv run --only-dev maturin build --release --manifest-path ../backend/Cargo.toml

copy-backend:
    # Remove old backend folder
    rm -rf frontend/_backend
    mkdir -p frontend/_backend
    touch frontend/_backend/__init__.py
    # Copy the compiled extension
    cp backend/target/maturin/liblibrosa_alternative_backend*.so frontend/_backend/librosa_alternative_backend.so  2>/dev/null || true
    cp backend/target/maturin/liblibrosa_alternative_backend*.pyd frontend_backend/librosa_alternative_backend.pyd 2>/dev/null || true
    cp backend/librosa_alternative_backend.pyi frontend/_backend/backend.pyi

build-frontend: 
    just copy-backend
    uv build --wheel --sdist --out-dir dist --config-setting="--egg-base=dist"

build-whole:
    just build-backend
    just build-frontend
    
[working-directory: 'backend']
test-backend:
    cargo test --release --no-default-features

[working-directory: 'frontend']
test-frontend:
    uv run pytest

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
