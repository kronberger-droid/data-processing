// The five test signals of Aufgabe 6 as generated, before any loudspeaker:
// the start of each next to its power spectrum. Data from
// `cargo run --release --bin ex06 -- synth`, compile from the repo root:
//   typst compile --root . typst/ex06.typ
#import "@preview/lilaq:0.5.0" as lq

#set page(width: auto, height: auto, margin: 1em)
#set text(size: 9pt)

// Frequency of the periodic signals in kHz, as `signal` in the binary sets it.
#let tone = 0.44
#let nyquist = 11.025

#let read(name) = csv("/out/ex06_" + name + ".dat", delimiter: " ", row-type: dictionary)

// The first `ms` milliseconds of a signal.
#let wave(kind, ms) = {
  let rows = read(kind + "_wave").filter(r => 1000 * float(r.t) <= ms)
  lq.diagram(
    width: 6cm,
    height: 2.8cm,
    xlim: (0, ms),
    ylim: (-1.1, 1.1),
    xlabel: [time in ms],
    ylabel: [#kind],
    lq.plot(rows.map(r => 1000 * float(r.t)), rows.map(r => float(r.x)), mark: none),
  )
}

// The spectrum relative to its largest value. `column` is `max` for a tone,
// whose lines would sink in a mean over their empty neighbours, and `mean`
// for a signal that fills the band. Values below `floor` sit on it, so the
// logarithmic axis has an end.
#let spectrum(kind, column, floor, ..overlay) = {
  let rows = read(kind + "_plot")
  let powers = rows.map(r => float(r.at(column)))
  let largest = calc.max(..powers)
  lq.diagram(
    width: 9cm,
    height: 2.8cm,
    yscale: "log",
    xlim: (0, nyquist),
    ylim: (floor, 5),
    xlabel: [frequency in kHz],
    ylabel: [relative power],
    legend: (position: top + right),
    lq.plot(rows.map(r => float(r.f) / 1000), powers.map(p => calc.max(p / largest, floor)), mark: none),
    ..overlay,
  )
}

// What the Fourier series gives for the odd harmonics below half the sample
// rate: amplitudes falling as `1 / n` for the square and as `1 / n^2` for the
// triangle, so powers with twice the exponent.
#let odd = range(1, 26, step: 2)
#let harmonics(exponent, label) = lq.plot(
  odd.map(n => n * tone),
  odd.map(n => 1 / calc.pow(n, exponent)),
  stroke: none,
  mark: "o",
  mark-size: 4pt,
  color: red,
  label: label,
)

#grid(
  columns: 2,
  column-gutter: 1em,
  row-gutter: 0.8em,
  wave("sine", 10), spectrum("sine", "max", 1e-10),
  wave("square", 10), spectrum("square", "max", 1e-10, harmonics(2, $1 slash n^2$)),
  wave("triangle", 10), spectrum("triangle", "max", 1e-10, harmonics(4, $1 slash n^4$)),
  wave("ramp", 100), spectrum("ramp", "mean", 1e-6),
  wave("noise", 10), spectrum("noise", "mean", 1e-6),
)
