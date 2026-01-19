# Opis architektury
Kod podzielony jest na dwie części:
+ Backend (odpowiedzialny za "ciężkie" obliczenia):
    + FFT i spektrogram
    + chromagram
    + spektrogram mela
+ Frontend 
    + warstwa wizualizacji 
    + uproszczony (łatwiejszy w użyciu) interfejs biblioteki

Kod dostępny z poziomu Pythona znajduje się w pliku `backend/src/python.rs` i jest to po prostu zbiór kilku funkcji. Skompilowaną  przy pomocy narzędzia `maturin` bibliotekę backendową dołączamy jako moduł `_backend` we frontendzie.



W kodzie backendowym znajdują się dwie struktury implementujące tę samą cechę `Filter` —     `MelFilter` i `ChromaFilter`. Są to jedyne wykorzystane "klasopodobne" obiekty.
# Narzędzia do statycznej analizy kodu
## Backend
+ linter - `cargo clippy`
+ formater - `cargo fmt`
## Frontend:
+ linter - `ruff`
+ formater - `black-formatter`
# Metryki kodu:
## Backend - narzędzie tarpaulin:
```
|| Tested/Total Lines:
|| src/fft.rs: 117/117 +0.00%
|| src/io.rs: 40/48 +0.00%
|| src/lib.rs: 0/1 +0.00%
|| src/python.rs: 0/14 +0.00%
|| src/utils.rs: 27/27 +0.00%
|| 
88.89% coverage, 184/207 lines covered, +0.00% change in coverage
```
Modułów `lib.rs` i `python.rs` nie ma sensu testować, ponieważ `lib.rs` tylko reeksportuje funkcje, a `python.rs` zawiera tylko wrappery na rustowe funkcje do pythona.
## Frontend:
Frontend zawiera tylko wrappery na funkcje backendowe, które już są przetestowane na backendzie — nie ma sensu ich testować, i funkcje do wizualizacji - trudne do przetestowania jednostkowo. Funkcje pomocnicze w `display.py` na frontendzie zostały przetestowane.
### Wyniki narzędzia cloc:
```
-------------------------------------------------------------------------------
Language                     files          blank        comment           code
-------------------------------------------------------------------------------
Python                           3             51            171            183
-------------------------------------------------------------------------------
SUM:                             3             51            171            183
```

# Zakres wykonanych prac
Całą funkcjonalność założoną w dokumentacji wstępnej udało się zrealizować — tzn.:
+ wczytanie pliku audio w formatach, o których była mowa w dokumentacji wstępnej, czyli MP3, WAV, FLAC  (pozostałe formaty wspierane przez bibliotękę `Symphonia` powinny działać, ale nie były testowane)
+ wygenerowanie spektrogramu liniowego dla wczytanych próbek
+ wygenerowanie chromagramu dla wczytanych próbek
+ wygenerowanie spektrogramu mela dla wczytanych próbek

## Nieprzewidziane przeszkody
+ Nieuruchomienie komendy `cargo update` skutkowało niebudującą się biblioteką na niektórych urządzeniach.
+ Spakowanie biblioteki rustowej jako zależności pythonowego .whl sprawiło więcej problemów niż można się było spodziewać.  
+ Stworzenie odpowiedniego `justfile` dla Windows wymagało rozwiązywania niedorzecznie dużej liczby usterek przez przeróżne obejścia.
+ Względna optymalizacja biblioteki tak, aby osiągała ona przynajmniej podobne wyniki do `librosa` była bardziej skomplikowana niż przewidywaliśmy.

## Co się zmieniło względem planowanego rozwiązania
Niektóre obliczenia (np. normalizacja chromagramu) okazały się mieć podobny narzut wykonania przy użyciu `numpy` jak i w niskopoziomowym backendzie, dlatego (również z uwagi na presję czasu powiązaną z innymi projektami) zdecydowaliśmy się na prostszą opcję wykonania ich we frontendzie.

## Czym się możemy pochwalić
+ W większości przypadków nasza biblioteka (na maszynach testowych) generuje wykresy szybciej niż `librosa`.
+ Przy porównaniu liczenia samych spektrogramów/chromagramów wyniki bardzo zależą od maszyny testowej i jej obciążenia, które nieproporcjonalnie wpływa na nasz (mocno zrównoleglony przy pomocy pakietu `rayon`) kod, ale zazwyczaj różnica między naszą biblioteką a pakietem `librosa` jest rzędu mniejszego niż 0.1s.