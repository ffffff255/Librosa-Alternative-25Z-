set windows-shell := ["powershell.exe", "-c"]

[working-directory: 'frontend']
build-backend:
    uv sync --no-install-project
    cargo run --bin stub_gen --manifest-path ../backend/Cargo.toml --release --features python
    uv run --only-dev maturin build --release --manifest-path ../backend/Cargo.toml

[private]
copy-backend-linux:
    rm -rf frontend/_backend
    mkdir -p frontend/_backend
    touch frontend/_backend/__init__.py
    cp backend/target/maturin/liblibrosa_alternative_backend*.so frontend/_backend/librosa_alternative_backend.so
    cp backend/librosa_alternative_backend.pyi frontend/_backend/backend.pyi

[private]
copy-backend-windows:
    if (test-path frontend/_backend) { Get-ChildItem frontend/_backend -File -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Get-ChildItem frontend/_backend -Directory -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Remove-Item frontend/_backend -Force; }
    mkdir -p frontend/_backend
    New-Item frontend/_backend/__init__.py -type file
    cp backend/target/maturin/*librosa_alternative_backend*.dll frontend/_backend/librosa_alternative_backend.pyd
    cp backend/librosa_alternative_backend.pyi frontend/_backend/backend.pyi

copy-backend:
    {{ if os_family() == "windows" { "just copy-backend-windows" } else { "just copy-backend-linux" } }}

build-frontend: 
    just copy-backend
    uv build --wheel --sdist --out-dir dist --config-setting="--egg-base=dist"

[default]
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

[private]
clean-linux:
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

[private]
clean-windows:
    if (test-path backend/target) { Get-ChildItem backend/target -File -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Get-ChildItem backend/target -Directory -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Remove-Item backend/target -Force; }
    if (test-path .venv) { Get-ChildItem .venv -File -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Get-ChildItem .venv -Directory -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Remove-Item .venv -Force; }
    if (test-path librosa_alternative/_backend) { Get-ChildItem librosa_alternative/_backend -File -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Get-ChildItem librosa_alternative/_backend -Directory -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Remove-Item librosa_alternative/_backend -Force; }
    if (test-path dist) { Get-ChildItem dist -File -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Get-ChildItem dist -Directory -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Remove-Item dist -Force; }
    if (test-path librosa_alternative.egg-info) { Get-ChildItem librosa_alternative.egg-info -File -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Get-ChildItem librosa_alternative.egg-info -Directory -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Remove-Item librosa_alternative.egg-info -Force; }
    if (test-path librosa_alternative) { Get-ChildItem librosa_alternative -File -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Get-ChildItem librosa_alternative -Directory -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Remove-Item librosa_alternative -Force; }
    if (test-path frontend/backend) { Get-ChildItem frontend/backend -File -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Get-ChildItem frontend/backend -Directory -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Remove-Item frontend/backend -Force; }
    if (test-path frontend/dist) { Get-ChildItem frontend/dist -File -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false;Get-ChildItem frontend/dist -Directory -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Remove-Item frontend/dist -Force; }
    if (test-path build) { Get-ChildItem build -File -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Get-ChildItem build -Directory -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Remove-Item build -Force; }
    if (test-path frontend/_backend) { Get-ChildItem frontend/_backend -File -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Get-ChildItem frontend/_backend -Directory -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Remove-Item frontend/_backend -Force; }

clean:
    {{ if os_family() == "windows" { "just clean-windows" } else { "just clean-linux" } }}

[private]
clean-caches-linux:
    rm -rf __pycache__
    rm -rf tests/__pycache__
    rm -rf .pytest_cache

[private]
clean-caches-windows:
    if (test-path __pycache__) { Get-ChildItem __pycache__ -File -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Get-ChildItem __pycache__ -Directory -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Remove-Item __pycache__ -Force; }
    if (test-path tests/__pycache__) { Get-ChildItem tests/__pycache__ -File -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Get-ChildItem tests/__pycache__ -Directory -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Remove-Item tests/__pycache__ -Force; }
    if (test-path .pytest_cache) { Get-ChildItem .pytest_cache -File -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Get-ChildItem .pytest_cache -Directory -Recurse | Sort-Object FullName -Descending | Remove-Item -Force -Confirm:$false; Remove-Item .pytest_cache -Force; }

clean-caches:
    {{ if os_family() == "windows" { "just clean-caches-windows" } else { "just clean-caches-linux" } }}

clean-all:
    just clean
    just clean-caches
