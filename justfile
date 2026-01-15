set windows-shell := ["cmd.exe", "/c"]
[working-directory: 'frontend']
build-backend:
    uv sync
    cargo run --bin stub_gen --manifest-path ../backend/Cargo.toml
    uv run maturin develop --manifest-path ../backend/Cargo.toml --release
[working-directory: 'frontend']
build-whole:
    just build-backend
    uv build
test-backend:
    cargo test --manifest-path backend/Cargo.toml --release --no-default-features
[working-directory: 'frontend']
test-frontend:
    uv run pytest
test-all:
    just test-backend
    just test-frontend
clean:
    rm -rf backend/target
    rm -rf frontend/.venv
clean-caches:
    rm -rf frontend/__pycache__
    rm -rf frontend/tests/__pycache__
    rm -rf frontend/visualization/__pycache__
    rm -rf frontend/.pytest_cache
    rm -rf frontend/frontend.egg-info
clean-all:
    just clean
    just clean-caches
    cargo update --manifest-path backend/Cargo.toml
