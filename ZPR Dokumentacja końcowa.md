# Opis architektury
Kod podzielony jest na dwie części:
+ Backend (odpowiedzialny za "ciężkie" obliczenia):
    + FFT i spektrogram
    + chromagram
    + spektrogram mela
+ Frontend 
    + warstwa wizualizacji 
    + uproszczony interfejs biblioteki

Kod dostępny z poziomu Pythona znajduje się w pliku `backend/src/python.rs` i jest to po prostu zbiór kilku funkcji. Skompilowaną  przy pomocy narzędzia `maturin` bibliotekę backendową dołączamy jako moduł `_backend` we frontendzie.



W kodzie backendowym znajdują się dwie struktury implementujące tę samą cechę `Filter` —     `MelFilter` i `ChromaFilter`. Są to jedyne wykorzystane "klasopodobne" obiekty.

# Zakres wykonanych prac
Całą funkcjonalność założoną w dokumentacji wstępnej udało się zrealizować — tzn.:
+ wczytanie pliku audio w formatach, o których była mowa w dokumentacji wstępnej, czyli MP3, WAV, FLAC  (pozostałe formaty wspierane przez bibliotękę `Symphonia` powinny działać, ale nie były testowane)
+ wygenerowanie spektrogramu liniowego dla wczytanych próbek
+ wygenerowanie chromagramu dla wczytanych próbek
+ wygenerowanie spektrogramu mela dla wczytanych próbek

## Nieprzewidziane przeszkody
Spakowanie biblioteki rustowej do pythonowego .whl sprawiło więcej problemu niż można się było spodziewać.  
Stworzenie odpowiedniego `justfile` dla Windows wymagało rozwiązywania niedorzecznie dużej liczby usterek przez przeróżne obejścia.

## Co się zmieniło względem planowanego rozwiązania
Niektóre obliczenia (np. normalizacja chromagramu) okazały się mieć podobny narzut wykonania przy użyciu `numpy` jak i w niskopoziomowym backendzie, dlatego (również z uwagi na presję czasu powiązaną z innymi projektami) zdecydowaliśmy się na prostszą opcję wykonania ich we frontendzie.

## Czym się możemy pochwalić
+ Nasza biblioteka generuje wykresy 2-3x szybciej niż `librosa`.
+ Przy porównaniu liczenia samych spektrogramów/chromagramów wyniki bardzo zależą od maszyny testowej i jej obciążenia, które nieproporcjonalnie wpływa na nasz (mocno zrównoleglony przy pomocy pakietu `rayon`) kod, ale zazwyczaj różnica między naszą biblioteką a pakietem `librosa` jest rzędu mniejszego niż 0.1s.