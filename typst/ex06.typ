// Aufgabe 6. First page: the five test signals as generated, before any
// loudspeaker, the start of each next to its power spectrum. Further pages:
// the recordings in `data/sound`, grouped by the start of their names.
//   speaker*, background*  loudspeaker to microphone, and the room alone
//   tube*                  the tube, also against the `speaker` take of the
//                          same ending (`tube_ramp_2` over `speaker_ramp_2`)
//   fork*                  tuning forks, their line and their loudness
// A group without recordings is left out, and so is any other name. Data
// from `cargo run --release --bin ex06 -- data`, compile from the repo root:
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

// The recordings. `ex06 data` lists the ones it found, since Typst cannot
// ask whether a file exists and stops at one that does not.
#let takes = read("takes").map(r => r.name)
#let group(prefix) = takes.filter(name => name.starts-with(prefix))

// A recording with the microphone muted is all zeros, which a logarithmic
// axis cannot place.
#let tiny = 1e-12

#let section(title, ..diagrams) = {
  pagebreak()
  text(weight: "bold", title)
  v(0.5em)
  stack(spacing: 1em, ..diagrams.pos())
}

// The spectra of several recordings over each other up to `limit` kHz, in
// the units of the transform, so a signal can be told from the room.
#let spectra(names, limit) = lq.diagram(
  width: 15cm,
  height: 6cm,
  yscale: "log",
  xlim: (0, limit),
  xlabel: [frequency in kHz],
  ylabel: [power],
  legend: (position: top + right),
  ..names.map(name => {
    let rows = read(name + "_plot")
    lq.plot(
      rows.map(r => float(r.f) / 1000),
      rows.map(r => calc.max(float(r.mean), tiny)),
      mark: none,
      label: raw(name),
    )
  }),
)

// What the tube adds: its spectrum over that of the bare loudspeaker, which
// takes the response of loudspeaker and microphone out. Nothing if no
// `speaker` take answers to this one.
//
// Two takes rarely have the same length, so their rows stand for slightly
// different frequencies: takes 0.125 s apart had drifted two rows, 24 Hz,
// apart by 4 kHz. Each tube row is therefore divided by the speaker row
// nearest to it in frequency, found from the even spacing of the rows.
#let over-speaker(name) = {
  let reference = "speaker" + name.slice("tube".len())
  if reference in takes {
    let speaker = read(reference + "_plot")
    let first = float(speaker.at(0).f)
    let step = float(speaker.at(1).f) - first
    let pairs = read(name + "_plot")
      .map(tube => (tube, calc.round((float(tube.f) - first) / step)))
      .filter(((tube, i)) => i >= 0 and i < speaker.len())
      .map(((tube, i)) => (tube, speaker.at(int(i))))
    lq.plot(
      pairs.map(((tube, speaker)) => float(tube.f) / 1000),
      pairs.map(((tube, speaker)) => calc.max(float(tube.mean), tiny) / calc.max(float(speaker.mean), tiny)),
      mark: none,
      label: [#raw(name) over #raw(reference)],
    )
  }
}

// The strongest line of a recording, bin by bin.
#let line(name) = {
  let rows = read(name + "_peak")
  if rows.len() == 0 { return [] }
  let fs = rows.map(r => float(r.f))
  let powers = rows.map(r => float(r.p))
  let largest = calc.max(tiny, ..powers)
  let at = fs.at(powers.position(p => p == calc.max(..powers)))
  lq.diagram(
    width: 7cm,
    height: 4.5cm,
    title: [#raw(name), strongest at #calc.round(at, digits: 1) Hz],
    xlabel: [frequency in Hz],
    ylabel: [relative power],
    lq.plot(fs, powers.map(p => p / largest), mark: none),
  )
}

// How loud a recording is over its length, where two forks beat.
#let loudness(name) = {
  let rows = read(name + "_envelope")
  lq.diagram(
    width: 7cm,
    height: 4.5cm,
    title: raw(name),
    xlabel: [time in s],
    ylabel: [largest magnitude],
    lq.plot(rows.map(r => float(r.t)), rows.map(r => float(r.peak)), mark: none),
  )
}

#{
  let speaker = group("speaker") + group("background")
  if speaker.len() > 0 {
    section([Loudspeaker to microphone], spectra(speaker, nyquist))
  }

  let tube = group("tube")
  if tube.len() > 0 {
    let ratios = tube.map(over-speaker).filter(plot => plot != none)
    section(
      [Tube],
      spectra(tube, nyquist),
      ..if ratios.len() > 0 {
        (
          lq.diagram(
            width: 15cm,
            height: 6cm,
            yscale: "log",
            xlim: (0, 4),
            xlabel: [frequency in kHz],
            ylabel: [power relative to the loudspeaker alone],
            legend: (position: top + right),
            ..ratios,
          ),
        )
      },
    )
  }

  let forks = group("fork")
  if forks.len() > 0 {
    section(
      [Tuning forks],
      ..forks.map(name => grid(columns: 2, column-gutter: 1em, line(name), loudness(name))),
    )
  }
}
