# data-processing

Exercises of the data processing course, in Rust.

- `src/bin/exNN`: one binary per exercise, with its tests beside it.
- `src/lcg.rs`, `src/sound.rs`: the random number generator and the sound card access, shared between exercises.
- `docs/`: one note per exercise on the method and what the results mean.
- `typst/`: the plots, reading what the binaries write to `out/`.
- `scripts/bundle.nu`: builds the hand-in folder `submit/` for the course server.

## Exercises

Sheets are in `exercises/`.

| # | Topic | Sheet | Due |
|---|---|---|---|
| 1 | Sudoku, GPS plot, curved mirror or meteorite (pick one) | `Angaben01-02.pdf`, Beispiel 1 | 2026-10-19 |
| 2 | CPU load counter from `/proc/stat` | `Angaben01-02.pdf`, Beispiel 2 | 2026-11-09 |
| 3 | Matrix multiplication, threading vs multiprocessing | `Angaben03.pdf` | 2026-11-16 |
| 4 | Linear congruential RNG and Monte Carlo integration | `Angaben04.pdf` | 2026-11-23 |
| 5 | Loaded dice over a socket, statistics | `Angaben05.pdf` | 2026-11-30 |
| 6 | Sound generation, recording and Fourier analysis | `Angaben06.pdf` | 2026-12-07 |
| 7 | Laplace equation by relaxation, potential and E-field | `Angaben07.pdf` | 2026-12-14 |
