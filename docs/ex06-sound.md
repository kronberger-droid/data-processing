---
tags: [ex06, sound, fourier]
sheet: "[[exercises/Angaben06.pdf]]"
due: 2026-12-07
code: src/bin/ex06/main.rs
---

# Ex06: sound and Fourier analysis

## Todo

- [ ] `ex06 check` once per microphone, see below
- [ ] `record 6 background`, the room alone
- [ ] `play ramp speaker_ramp`, `play noise speaker_noise`
- [ ] `play ramp tube_ramp`, `play noise tube_noise`, with volume and gain untouched since the speaker takes
- [ ] `record 8 fork_single`, `record 10 fork_pair`, strike first and then start
- [ ] note the tube's length, which ends are open, and the room temperature
- [ ] `ex06 data`, then `typst compile --root . typst/ex06.typ`
- [ ] commit `data/sound`
- [ ] hand in by 2026-12-07

The names matter: the plot groups recordings by how their names start. A repeated name becomes `_2`, `_3`, so nothing is overwritten.

## Making sure nothing suppresses the noise

Noise suppression removes steady sound, and white noise and a slow sweep are steady sound. It also does not scale with the level, so it cannot be divided out afterwards the way a loudspeaker's response can. It has to be ruled out before recording.

Where it can sit:

1. **In the microphone.** USB conference microphones, headsets and webcams often filter in firmware, which the computer can neither see nor switch off. An analog microphone on the jack has none. Prefer that one.
2. **In the mixer.** `alsamixer`, F6 for the card, F4 for capture: switch "Auto Gain Control" off.
3. **In PipeWire.** `wpctl status` should list only the Speaker EQ under Filters. Nothing in the nixos config filters the microphone.

Case 1 only shows in a measurement, which is what `ex06 check` is for:

- It plays five seconds of noise and prints the rms of each second. Seconds 0 to 4 should agree within a few percent. A level that sinks after the first second is a suppressor at work. The last, shorter row is the room after the signal ended.
- It plays a 1000 Hz tone at 0.8 and at 0.2 and prints the ratio of the two levels, which should be 4. Clearly below 4 is automatic gain pulling the levels together, above 4 is a gate pushing the quiet tone down.

The ratio is read off the tone's own bins, so the hum of a room does not spoil it. If the quiet tone is close to the room's level it still comes out below 4 for an innocent reason, so turn the loudspeaker up before trusting a bad ratio.

## Levels

The first takes in the lecture hall were too quiet: the tone at about 0.015 of full scale, an rms of 0.02 both while playing and in the silence after, and a hum at 48.9 Hz as strong as the tone. `play` prints `rms` and `last quarter second` for every take. The first should be several times the second, and the peak below 0.99.

## For the write-up

- **Generated signals.** The square has only odd harmonics with powers falling as $1 slash n^2$, the triangle the same harmonics as $1 slash n^4$. The small lines next to the square's harmonics are aliases: harmonics above half the sample rate, $11025 "Hz"$, folded back.
- **Speaker EQ.** On the laptop's own speakers, `hosts/P14E/speaker-eq.nix` puts a high-pass at $130 "Hz"$ and four peaks in front of them. It is part of the loudspeaker's response in the reference take and cancels in tube over speaker. An external loudspeaker bypasses it.
- **Tube.** Resonances at multiples of $c slash (2 L)$ with both ends open, at odd multiples of $c slash (4 L)$ with one closed.
- **Forks.** A bin is $1 slash T$ wide for a recording of length $T$, so a line is known to about half of that. Two forks $Delta f$ apart beat at $Delta f$, which shows in the loudness over time and not as a line in the spectrum.
- **Normalisation.** The spectrum is the bare squared magnitude, so heights of recordings of different length do not compare.
