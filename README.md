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
### Linux
```shell
cd frontend
uv sync --inexact
source .venv/bin/activate
cd ..
just build-whole
```
Plik .whl znajduje się w `frontend/dist`.

---
### Windows
```console
cd frontend
uv sync --inexact
.venv\Scripts\activate
cd ..
just build-whole
```
Plik .whl znajduje się w `frontend\dist`.

## Generowanie dokumentacji
Dokumentację powinno się generować po zbudowaniu aplikacji komendą `just build-whole`.
### Linux
#### Rust
```shell
cd backend
RUSTDOCFLAGS="--crate-type rlib" cargo doc
python3 -m http.server -d target/doc
```
Dokumentację można przeglądać pod adresem http://localhost:8000/backend.
#### Python
```shell
cd frontend
uv sync --inexact
source .venv/bin/activate # Można pominąć jeśli już jesteśmy w środowisku wirtualnym
cd docs
make html
python3 -m http.server -d _build/html 8000
```
Dokumentację można przeglądać pod adresem http://localhost:8000/.

---
### Windows
#### Rust
```console
cd backend
cargo doc --no-deps
python -m http.server -d target\doc
```
Dokumentację można przeglądać pod adresem http://localhost:8000/backend.
#### Python
```console
cd frontend
uv sync --inexact

:: Poniższą linijkę można pominąć jeśli już jesteśmy w środowisku wirtualnym
.venv\Scripts\activate

cd docs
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
*Ze względu na to, że testy do frontendu są tylko przykładowe, nie wymagają one kompilacji backendu. Zmieni się to, kiedy testy będą rzeczywiście testować funkcjonalność biblioteki.*