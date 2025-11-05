# Dokumentacja wstępna projektu ZPR
## Opis zadania do wykonania
Niskopoziomowa biblioteka do analizy audio, realizująca najważniejsze funkcjonalności `librosa`.  
## Wybrane technologie
### Realizacja API
- Python
- `matplotlib` do wizualizacji
### Realizacja backendu 
- Rust
- `rustfft` — biblioteka do FFT
- `symphonia` — wczytywanie plików audio
- `rayon` — zrównoleglenie obliczeń
### Łączenie języków
Łączenie Pythona i Rusta zostanie zrealizowane przy użyciu `PyO3` i `maturin` do generowania wiązań.
## Podzadania i sposoby ich rozwiązania
*Przykładowe nazwy funkcji odwołują się do funkcji z `librosa`.*  
- **Odpowiednia obsługa wejścia**  
  - Implementacja funkcji `load` do ładowania plików audio; 
  - Wsparcie dla plików audio w formacie: MP3, WAV, FLAC; 
- **Przetwarzanie sygnału dźwiękowego**  
  - Implementacja FFT, np. funkcja `stft` — poprzez wykorzystanie biblioteki do FFT, np. `rustfft`;  
- **Wyświetlanie wyników analizy**  
  - Wizualizacja spektrogramu Mela;
  - Wizualizacja chromagramu.
