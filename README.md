# Instrukcja kompilacji
Wszystkie instrukcje zakładają rozpoczęcie w folderze, w którym znajduje się plik `README.md`.  
W przypadku Windowsa zalecane jest użycie `cmd.exe` ze względu na możliwy brak uprawnień do wykonania skryptu w PowerShell.
## Wymagane oprogramowanie
+ Do kompilacji wymagane są: `cargo`, `uv` i `just`.
+ Opis instalacji Rust i `cargo`: https://rust-lang.org/learn/get-started/.
+ `uv` i `just` można pobrać za pomocą `cargo`:
    + `cargo install --git https://github.com/astral-sh/uv uv`
    + `cargo install just`


## Kompilacja biblioteki do .whl:
1. Po wykonaniu polecenia `just build-whole` plik .whl znajduje się w `dist`.
2. Bibliotekę instalujemy poleceniem `pip install nazwa_pliku.whl` w środowisku wirtualnym (na potrzeby uruchomienia przykładowego skryptu `main.py` wystarczy `uv sync`).


## Generowanie dokumentacji
Dokumentację powinno się generować po zbudowaniu aplikacji komendą `just build-whole`.
### Linux
#### Rust
```shell
cd backend
RUSTDOCFLAGS="--crate-type rlib" cargo doc --release --no-default-features
python3 -m http.server -d target/doc
```
Dokumentację można przeglądać pod adresem http://localhost:8000/librosa_alternative_backend/.
#### Python
```shell
uv sync
source .venv/bin/activate
cd frontend/docs
make html
python3 -m http.server -d _build/html 8000
```
Dokumentację można przeglądać pod adresem http://localhost:8000/.

---
### Windows
#### Rust
```console
cd backend
cargo doc --no-deps --release --no-default-features
python -m http.server -d target\doc
```
Dokumentację można przeglądać pod adresem http://localhost:8000/librosa_alternative_backend/.
#### Python
```console
uv sync
.venv\Scripts\activate
cd frontend\docs
make html
python -m http.server -d _build\html 8000
```
Dokumentację można przeglądać pod adresem http://localhost:8000/.
## Testowanie aplikacji
### Backend
```shell
just test-backend
```
### Frontend
Komenda działa przy założeniu, że jesteśmy w środowisku wirtualnym:
```shell
just test-frontend
```
