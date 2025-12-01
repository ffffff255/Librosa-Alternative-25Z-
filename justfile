set windows-shell := ["cmd.exe", "/c"]
[working-directory: 'frontend']
build-backend:
    uv sync
    cargo run --bin stub_gen --manifest-path ../backend/Cargo.toml
    uv run maturin develop --manifest-path ../backend/Cargo.toml 
[working-directory: 'frontend']
build-whole:
    just build-backend
    uv build
test-backend:
    cargo test --manifest-path backend/Cargo.toml
[working-directory: 'frontend']
test-frontend:
    pytest
clean:
    rm -rf backend/target
    rm -rf frontend/.venv
