---
tags: [ex06, sound, fourier]
sheet: "[[exercises/Angaben06.pdf]]"
due: 2026-12-07
code: src/bin/ex06/main.rs
---

# Ex06: sound and Fourier analysis

Five test signals (sine, square, triangle, sweep, white noise) are played through a loudspeaker, a tube and the room, recorded, and compared by their power spectra. Tuning forks are recorded on their own. The recordings sit in `data/sound`, and the plot groups them by how their names start (`speaker*`, `tube*`, `fork*`, `background*`).

## Dividing out the loudspeaker

A recording is the signal times the response of everything on the way: loudspeaker, room, tube, microphone. A take straight from loudspeaker to microphone measures all of it but the tube, so dividing the tube's spectrum by that take at each frequency leaves the tube alone. That only works if the chain is linear and steady, which noise suppression and automatic gain are not: they remove steady sound and pull levels together. `ex06 check` tests for both:

- Five seconds of noise, rms per second: a suppressor makes the level sink after the first second.
- A 1000 Hz tone at amplitude 0.8 and 0.2: the ratio of the two levels must be 4. Below is automatic gain, above is a gate. The ratio is read off the tone's own bins, so the hum of a room does not spoil it.

## For the write-up

- **Generated signals.** The square has only odd harmonics with powers falling as $1 slash n^2$, the triangle the same harmonics as $1 slash n^4$. The small lines next to the square's harmonics are aliases: harmonics above half the sample rate, $11025 "Hz"$, folded back.
- **Speaker EQ.** The laptop's own speakers run through an equaliser, a high-pass at $130 "Hz"$ and four peaks. It is part of the loudspeaker's response in the reference take and cancels in tube over speaker.
- **Tube.** Resonances at multiples of $c slash (2 L)$ with both ends open, at odd multiples of $c slash (4 L)$ with one closed.
- **Forks.** A bin is $1 slash T$ wide for a recording of length $T$, so a line is known to about half of that. Two forks $Delta f$ apart beat at $Delta f$, which shows in the loudness over time and not as a line in the spectrum.
- **Normalisation.** The spectrum is the bare squared magnitude, so heights of recordings of different length do not compare.
