# Instrukcja kompilacji
## Wymagane oprogramowanie
+ Do kompilacji wymagane są: `uv`,`cargo` i `just`
+ `uv` i `just` można pobrać za pomocą `cargo`:
    + `cargo install --git https://github.com/astral-sh/uv uv`
    + `cargo install just`


## Kompilacja biblioteki do .whl:
```bash
cd frontend
uv sync
source .venv/bin/activate
cd ..
just build-whole
```
Plik .whl znajduje się w frontend/dist 

## Generowanie dokumentacji
### Rust
```shell
cd backend
RUSTDOCFLAGS="--crate-type rlib" cargo doc
python3 -m http.server -d target/doc/backend```
### Python