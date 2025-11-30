# Instrukcja kompilacji
Wszystkie instrukcje zakładają rozpoczęcie w folderze, w którym znajduje się plik README.  
W przypadku Windowsa zalecane jest użycie `cmd.exe` ze względu na możliwy brak uprawnień do wykonania skryptu w PowerShell.
## Wymagane oprogramowanie
+ Do kompilacji wymagane są: `uv`,`cargo` i `just`
+ `uv` i `just` można pobrać za pomocą `cargo`:
    + `cargo install --git https://github.com/astral-sh/uv uv`
    + `cargo install just`


## Kompilacja biblioteki do .whl:
### Linux
```bash
cd frontend
uv sync
source .venv/bin/activate
cd ..
just build-whole
```
### Windows
```bash
cd frontend
uv sync
.venv\Scripts\activate
cd ..
just build-whole
```
Plik .whl znajduje się w frontend/dist 

## Generowanie dokumentacji
### Linux
#### Rust
```shell
cd backend
RUSTDOCFLAGS="--crate-type rlib" cargo doc
python3 -m http.server -d target/doc/backend
```
#### Python
```shell
cd frontend
uv sync
source .venv/bin/activate # Można pominąć jeśli znajdujemy się już w środowisku wirtualnym
cd docs
make html
python3 -m http.server -d _build/html 8000
```
### Windows
#### Rust
```shell
cd backend
cargo doc --no-deps
python -m http.server -d target\doc\backend
```
#### Python
```shell
cd frontend
cd docs
make html
python -m http.server -d _build\html 8000
```
Uzyskaną dokumentację można przeglądać poprzez połączenie się z `localhost:8000` w przeglądarce.