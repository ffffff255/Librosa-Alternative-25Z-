# Dokumentacja wstępna projektu ZPR
## Opis zadania do wykonania
Niskopoziomowa biblioteka do analizy audio, realizująca najważniejsze funkcjonalności `librosa`.  
## Wybrane języki programowania
API w Pythonie, backend w Ruście.
## Podzadania i sposoby ich rozwiązania
*Przykładowe nazwy funkcji odwołują się do funkcji z `librosa`.*  
- **Odpowiednia obsługa wejścia**  
  - Implementacja funkcji `load` do ładowania plików audio;  
- **Przetwarzanie sygnału dźwiękowego**  
  - Implementacja FFT, np. funkcja `stft` — poprzez wykorzystanie biblioteki do FFT, np. `rustfft`;  
- **Wyświetlanie wyników analizy**  
  - Np. spektrogram, jak w funkcji `specshow`.
