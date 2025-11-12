# Instrukcja kompilacji
+ Do kompilacji wymagane są: `uv`,`cargo` i `just`
+ `uv` i `just` można pobrać za pomocą `cargo`:
    + `cargo install --git https://github.com/astral-sh/uv uv`
    + `cargo install just`


Kompilacja biblioteki do .whl:
```bash
just build-whole
```
Plik .whl znajduje się w frontend/dist 