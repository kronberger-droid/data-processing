// Aufgabe 6. First page: the five test signals as generated, before any
// loudspeaker, the start of each next to its power spectrum. Further pages:
// the recordings in `data/sound`, grouped by the start of their names.
//   speaker*, background*  loudspeaker to microphone, and the room alone
//   tube*                  the tube, also against the `speaker` take of the
//                          same ending (`tube_ramp_2` over `speaker_ramp_2`)
//   fork*                  tuning forks, their line and their loudness
// A group without recordings is left out, and so is any other name. The
// numbers written on these pages (resonance spacing, tube length, the lines
// of two forks and their beat) are worked out here from the data, so they
// follow new takes. The last page has the formulas and the quirks. Data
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

// The lab's temperature in °C, for the speed of sound. 20 until the
// measured one is filled in.
#let celsius = 20
#let sound-speed = 331.3 + 0.606 * celsius

#let section(title, ..diagrams) = {
  pagebreak()
  text(weight: "bold", title)
  v(0.5em)
  stack(spacing: 1em, ..diagrams.pos())
}

// A line of text under a diagram, as wide as the widest diagram.
#let note(body) = block(width: 15cm, text(size: 8.5pt, body))

#let dashed = (paint: gray, thickness: 0.5pt, dash: "dashed")

// The spectra of several recordings over each other up to `limit` kHz, in
// the units of the transform, so a signal can be told from the room.
// `extra` goes into the same diagram, for marks.
#let spectra(names, limit, ..extra) = lq.diagram(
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
  ..extra,
)

// The `speaker` take that answers to a `tube` take: the same ending.
#let reference(name) = "speaker" + name.slice("tube".len())

// What the tube adds: its spectrum over that of the bare loudspeaker, which
// takes the response of loudspeaker and microphone out, as (Hz, ratio)
// pairs. None if no `speaker` take answers to this one.
//
// Two takes rarely have the same length, so their rows stand for slightly
// different frequencies: takes 0.125 s apart had drifted two rows, 24 Hz,
// apart by 4 kHz. Each tube row is therefore divided by the speaker row
// nearest to it in frequency, found from the even spacing of the rows.
#let over-speaker(name) = {
  if reference(name) not in takes { return none }
  let speaker = read(reference(name) + "_plot")
  let first = float(speaker.at(0).f)
  let step = float(speaker.at(1).f) - first
  read(name + "_plot")
    .map(tube => (tube, calc.round((float(tube.f) - first) / step)))
    .filter(((tube, i)) => i >= 0 and i < speaker.len())
    .map(((tube, i)) => (
      float(tube.f),
      calc.max(float(tube.mean), tiny) / calc.max(float(speaker.at(int(i)).mean), tiny),
    ))
}

// The frequencies in Hz of the rows of `pairs` that rise above the two rows
// to either side, between `from` and `to` Hz. Below `from` the loudspeaker
// gives too little for the ratio to mean anything.
#let resonances(pairs, from: 150, to: 4000) = {
  let inner = pairs.filter(((f, r)) => f >= from and f <= to)
  range(2, inner.len() - 2)
    .filter(i => (-2, -1, 1, 2).all(d => inner.at(i + d).at(1) < inner.at(i).at(1)))
    .map(i => inner.at(i).at(0))
}

// The median gap between neighbouring resonances. A median, since noise
// adds the odd small peak between two resonances.
#let spacing(peaks) = {
  let gaps = peaks.slice(1).zip(peaks).map(((b, a)) => b - a).sorted()
  gaps.at(calc.div-euclid(gaps.len(), 2))
}

// The two strongest lines of a recording within `PEAK_HZ` of the strongest,
// as (Hz, relative power). The second is none unless it is a separate
// maximum at least a fifth as strong and more than a hertz away, which
// leaves out the side lobes of a single line.
#let fork-lines(name) = {
  let rows = read(name + "_peak").map(r => (float(r.f), float(r.p)))
  if rows.len() < 3 { return none }
  let largest = calc.max(tiny, ..rows.map(r => r.at(1)))
  let maxima = range(1, rows.len() - 1)
    .filter(i => rows.at(i).at(1) > rows.at(i - 1).at(1) and rows.at(i).at(1) >= rows.at(i + 1).at(1))
    .map(i => (rows.at(i).at(0), rows.at(i).at(1) / largest))
    .sorted(key: m => -m.at(1))
  let first = maxima.first()
  let second = maxima.find(m => calc.abs(m.at(0) - first.at(0)) > 1 and m.at(1) > 0.2)
  (rows: rows, largest: largest, first: first, second: second)
}

#let hz(f) = [#calc.round(f, digits: 1) Hz]

// The strongest line of a recording, bin by bin, and a second one if two
// forks sound.
#let line(name, lines) = {
  let (first, second) = (lines.first, lines.second)
  lq.diagram(
    width: 7cm,
    height: 4.5cm,
    title: if second == none [#raw(name), at #hz(first.at(0))] else [
      #raw(name), #hz(calc.min(first.at(0), second.at(0))) and #hz(calc.max(first.at(0), second.at(0)))
    ],
    xlabel: [frequency in Hz],
    ylabel: [relative power],
    lq.plot(lines.rows.map(r => r.at(0)), lines.rows.map(r => r.at(1) / lines.largest), mark: none),
    ..if second != none {
      (
        // A percentage `y` counts from the top of the data area.
        lq.place(
          4%,
          6%,
          align: top + left,
          text(size: 8pt)[$Delta f = #calc.round(calc.abs(first.at(0) - second.at(0)), digits: 2)$ Hz],
        ),
      )
    },
  )
}

// How loud a recording is over its length, where two forks beat. With two
// lines the beat period `1 / Δf` is marked from the first loud moment on.
#let loudness(name, lines) = {
  let rows = read(name + "_envelope").map(r => (float(r.t), float(r.peak)))
  let beat = if lines != none and lines.second != none {
    1 / calc.abs(lines.first.at(0) - lines.second.at(0))
  }
  let duration = rows.last().at(0)
  lq.diagram(
    width: 7cm,
    height: 4.5cm,
    title: if beat == none { raw(name) } else [#raw(name), beat every $1 slash Delta f = #calc.round(beat, digits: 2)$ s],
    xlabel: [time in s],
    ylabel: [largest magnitude],
    lq.plot(rows.map(r => r.at(0)), rows.map(r => r.at(1)), mark: none),
    ..if beat != none {
      // The first maximum of the loudness after the strike settles, half a
      // second in, anchors the marks so they sit on the beats.
      let settled = rows.filter(r => r.at(0) >= 0.5 and r.at(0) < 0.5 + beat)
      let start = settled.sorted(key: r => -r.at(1)).first().at(0)
      let count = int((duration - start) / beat)
      (lq.vlines(..range(count + 1).map(k => start + k * beat), stroke: dashed),)
    },
  )
}

#{
  let speaker = group("speaker") + group("background")
  if speaker.len() > 0 {
    section(
      [Loudspeaker to microphone],
      spectra(
        speaker,
        nyquist,
        lq.vlines(8, stroke: dashed, label: [the ramp ends]),
      ),
      note[
        The ramp gives the same power per hertz from 30 Hz to 8 kHz and nothing above, the noise fills the whole
        band. Where both dip together, at 4.2 and 6.5 kHz, the dip belongs to loudspeaker, room and microphone,
        not to the signal. The room alone (`background`) is loudest below 0.6 kHz, the hum of the mains and its
        harmonics.
      ],
    )
  }

  let tube = group("tube")
  if tube.len() > 0 {
    // Noise first: its ratio is the one the resonances are read from.
    let ratios = tube
      .sorted(key: name => if name.contains("noise") { 0 } else { 1 })
      .map(name => (name, over-speaker(name)))
      .filter(((name, pairs)) => pairs != none)
    section(
      [Tube],
      spectra(tube, nyquist),
      ..if ratios.len() > 0 {
        let gap = spacing(resonances(ratios.first().at(1)))
        let length = sound-speed / (2 * gap)
        (
          lq.diagram(
            width: 15cm,
            height: 6cm,
            yscale: "log",
            xlim: (0, 4),
            xlabel: [frequency in kHz],
            ylabel: [power relative to the loudspeaker alone],
            legend: (position: top + right),
            ..ratios.map(((name, pairs)) => lq.plot(
              pairs.map(p => p.at(0) / 1000),
              pairs.map(p => p.at(1)),
              mark: none,
              label: [#raw(name) over #raw(reference(name)), every #calc.round(spacing(resonances(pairs))) Hz],
            )),
            lq.vlines(
              ..range(1, int(4000 / gap) + 1).map(n => (n - 0.5) * gap / 1000),
              stroke: dashed,
              label: [one end closed, $(2n - 1) c slash 4L$],
            ),
          ),
          note[
            The resonances lie $Delta f = #calc.round(gap) "Hz"$ apart, so the tube is acoustically
            $L = c slash (2 Delta f) = #calc.round(length, digits: 2) "m"$ long, with
            $c = #calc.round(sound-speed, digits: 1) "m/s"$ at #celsius °C. Both ends open would put them at
            $n c slash 2L$, one end closed at the dashed lines. They sit a little above the dashed lines, since
            the floor in front of the lower end closes it only in part. The ratio's level is set by where the
            microphone stood in each take, so only its shape counts, and below 150 Hz the loudspeaker gives
            too little for the ratio to mean anything.
          ],
        )
      },
    )
  }

  let forks = group("fork")
  if forks.len() > 0 {
    section(
      [Tuning forks],
      ..forks.map(name => {
        let lines = fork-lines(name)
        if lines == none { return [] }
        grid(columns: 2, column-gutter: 1em, line(name, lines), loudness(name, lines))
      }),
      note[
        A bin is $1 slash T$ wide, 0.1 Hz for ten seconds, so each line is known to about 0.05 Hz. Two forks
        $Delta f$ apart add to $2 cos(pi Delta f t) sin(2 pi macron(f) t)$: one tone at the mean frequency
        whose loudness rises and falls $Delta f$ times a second. The dashed lines mark that period. The single
        forks grow louder over the first second or two instead of only fading, so their loudness is no decay
        curve.
      ],
    )
  }
}

// The formulas behind the plots, and what to keep in mind reading them.
#pagebreak()
#block(width: 16cm)[
  #set text(size: 9.5pt)
  #set par(justify: true)
  #show heading: set text(size: 11pt)

  = Formulas and quirks

  == Formulas

  *Sampling.* Every signal is sampled at $f_s = 22050 "Hz"$, the sample $x_k$ at $t_k = k slash f_s$. Frequencies up
  to $f_s slash 2 = 11025 "Hz"$ can be represented.

  *Power spectrum.* For $N$ samples
  $ X_m = sum_(k=0)^(N-1) x_k e^(-2 pi i k m slash N), quad P_m = |X_m|^2, quad f_m = m f_s / N, quad m = 0, dots, N slash 2. $
  The bins above $N slash 2$ mirror these for a real signal. A bin is $f_s slash N = 1 slash T$ wide for a
  recording of length $T$.

  *Square and triangle.* With $omega = 2 pi f$,
  $ "square"(t) = 4 / pi sum_(n "odd") sin(n omega t) / n, quad
    "triangle"(t) = 8 / pi^2 sum_(n "odd") (-1)^((n-1) slash 2) sin(n omega t) / n^2, $
  so both have only odd harmonics, with powers falling as $1 slash n^2$ and $1 slash n^4$. A harmonic above
  $f_s slash 2$ does not vanish: it appears at $|n f - j f_s|$ for the $j$ that brings it below $f_s slash 2$.

  *Ramp.* A sine whose frequency rises linearly from $f_0$ to $f_1$ over $T$ has the phase
  $ phi(t) = 2 pi (f_0 t + (f_1 - f_0) t^2 / (2T)), quad f(t) = (dif phi) / (2 pi dif t) = f_0 + (f_1 - f_0) t / T. $
  It spends the same time at every frequency, so its power spectrum is flat from $f_0$ to $f_1$.

  *Noise.* White noise has a flat spectrum in expectation, but each bin scatters by as much as its mean. The plots
  therefore show the mean over runs of neighbouring bins.

  *What the tube adds.* $H(f) = P_"tube" (f) slash P_"speaker" (f)$: loudspeaker, room and microphone are in both
  and cancel, as long as volume and gain stay the same.

  *Tube resonances.* For a tube of length $L$ and the speed of sound $c = (331.3 + 0.606 thin theta slash "°C") "m/s"$,
  $ f_n = n c / (2L) "  (both ends open)", quad f_n = (2n - 1) c / (4L) "  (one end closed)". $
  Either way neighbouring resonances are $c slash 2L$ apart, which gives $L$. Each open end makes the tube act
  about $0.6 r$ longer for a radius $r$.

  *Beats.* $sin(2 pi f_1 t) + sin(2 pi f_2 t) = 2 cos(pi Delta f t) sin(2 pi macron(f) t)$ with
  $Delta f = f_1 - f_2$ and $macron(f) = (f_1 + f_2) slash 2$. The loudness peaks $Delta f$ times a second, while the
  spectrum still shows two lines, which a recording of length $T$ separates when $Delta f > 1 slash T$.

  *Linearity check.* `ex06 check` plays a tone at 0.8 and at 0.2 and compares $sqrt(sum P_m)$ over the bins of the
  tone. That root is proportional to the amplitude, so the ratio is 4 when nothing adjusts the gain.

  == Quirks of the plots

  - *No normalisation.* $P_m$ is the bare squared magnitude. A tone grows with $N^2$, noise with $N$, so heights of
    recordings of different length do not compare. Only shapes and ratios do.
  - *Reduced rows.* One row per bin would be 55 000 points for five seconds. The broad plots show 1000 rows, each
    the mean over a run of bins for noise and ramp and the maximum for the tones, whose lines would sink in a mean.
  - *Log axes have a floor.* A muted take is all zeros, which a logarithmic axis cannot place, so values below
    $10^(-12)$ sit at $10^(-12)$.
  - *Aliases.* The small lines next to the square's harmonics are harmonics above $f_s slash 2$, folded back. The
    triangle's fall faster, so its aliases stay below the floor.
  - *Hum.* The room's strongest line is the mains hum below 100 Hz. The search for a fork's line starts at 100 Hz
    for that reason.
  - *Tube ratio.* Its level, about 100, is set by where the microphone stood in each take. Below about 150 Hz the
    loudspeaker gives almost nothing, so the ratio there is noise over noise. Rows of the two takes are matched by
    frequency, since takes differ in length.
  - *Above 8 kHz* the ramp takes hold only the room, since the ramp ends there.
  - *Recording window.* A take starts shortly before the signal and runs half a second past it. That half second
    is the room alone, which `play` prints as `last quarter second`.
  - *Single forks* grow louder over the first one or two seconds, a late strike or the gain still settling. The line
    is not affected, the decay is not readable from them.
]
