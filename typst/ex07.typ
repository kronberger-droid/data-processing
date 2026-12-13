// Aufgabe 7. First page: sweeps to convergence against ω for the scanned
// layouts, next to the optimum for an empty square. Then one page per
// layout: the potential with equipotential lines and the direction of E,
// and |E| on a logarithmic scale. Row 0 of a layout file is at the top, as
// in the file. Data from `cargo run --release --bin ex07 -- data`, compile
// from the repo root:
//   typst compile --root . typst/ex07.typ
#import "@preview/lilaq:0.5.0" as lq

#set page(width: auto, height: auto, margin: 1em)
#set text(size: 9pt)

// Distance between grid points in mm, `SPACING` in `field.rs`.
#let spacing = 1

#let read(name) = csv("/out/ex07_" + name + ".dat", delimiter: " ", row-type: dictionary)
#let matrix(name) = csv("/out/ex07_" + name + ".dat", delimiter: " ").map(row => row.map(float))

#let colors = (blue, red, green.darken(30%))
#let scans = read("scans")

= Optimal over-relaxation factor

#lq.diagram(
  width: 12cm,
  height: 6cm,
  yscale: "log",
  xlabel: $omega$,
  ylabel: [sweeps until no cell moves by $10^(-6)$ V],
  legend: (position: top + left),
  ..scans
    .enumerate()
    .map(((k, scan)) => {
      let rows = read(scan.name + "_scan")
      (
        lq.plot(
          rows.map(r => float(r.omega)),
          rows.map(r => float(r.sweeps)),
          mark: none,
          color: colors.at(k),
          label: raw(scan.name),
        ),
        lq.vlines(float(scan.theory), stroke: (paint: colors.at(k), dash: "dashed")),
      )
    })
    .flatten(),
)

#table(
  columns: 3,
  align: (left, right, right),
  table.header[layout][best $omega$ found][$2 / (1 + sin(pi / n))$],
  ..scans.map(s => (raw(s.name), s.best, str(calc.round(float(s.theory), digits: 3)))).flatten(),
)

#block(width: 12cm)[
  Dashed: the optimum for an empty $n times n$ square. The measured optimum
  lies below it, since the electrodes split the box into smaller regions and
  the slowest mode of the error spans only those.
]

// One page per layout. `run` is a row of `out/ex07_runs.dat`.
#let layout(run) = {
  let volts = matrix(run.name + "_potential")
  let (m, n) = (volts.len(), volts.at(0).len())
  let xs = range(n).map(j => j * spacing)
  let ys = range(m).map(i => i * spacing)

  // E per cell, keyed by "i,j". Fixed cells and the border have none.
  let field = (:)
  for r in read(run.name + "_field") {
    let i = int(calc.round(float(r.y) * 1000 / spacing))
    let j = int(calc.round(float(r.x) * 1000 / spacing))
    field.insert(str(i) + "," + str(j), (float(r.ex), float(r.ey)))
  }
  let at(i, j) = field.at(str(i) + "," + str(j), default: none)

  // About 25 arrows across, all of one length: the direction only.
  let step = calc.max(1, calc.ceil(n / 25))
  let qi = range(step, m - 1, step: step)
  let qj = range(step, n - 1, step: step)
  let directions = qi.map(i => qj.map(j => {
    let e = at(i, j)
    if e == none { return (float.nan, float.nan) }
    let size = calc.sqrt(e.at(0) * e.at(0) + e.at(1) * e.at(1))
    if size == 0 { (float.nan, float.nan) } else { (e.at(0) / size, e.at(1) / size) }
  }))

  let magnitude = range(m).map(i => range(n).map(j => {
    let e = at(i, j)
    if e == none { float.nan } else {
      let size = calc.sqrt(e.at(0) * e.at(0) + e.at(1) * e.at(1))
      if size == 0 { float.nan } else { size }
    }
  }))

  let height = 7cm * m / n
  let frame = (
    width: 7cm,
    height: height,
    xlabel: [$x$ in mm],
    ylabel: [$y$ in mm],
    yaxis: (inverted: true),
  )
  let potential = lq.colormesh(xs, ys, volts, map: color.map.vlag)
  let strength = lq.colormesh(xs, ys, magnitude, map: color.map.viridis, norm: "log")

  page[
    == #raw(run.name)
    Relaxed in #run.sweeps sweeps at $omega = #calc.round(float(run.omega), digits: 3)$.

    #grid(
      columns: 4,
      column-gutter: 1.2em,
      row-gutter: 0.6em,
      align: horizon,
      [potential $phi$, direction of $bold(E)$], [], [$|bold(E)|$], [],
      lq.diagram(
        ..frame,
        potential,
        lq.contour(xs, ys, volts, levels: 20, stroke: 0.4pt + black),
        lq.quiver(
          qj.map(j => j * spacing),
          qi.map(i => i * spacing),
          directions,
          scale: 0.6 * step * spacing,
          pivot: center,
          color: black,
        ),
      ),
      lq.colorbar(potential, label: [$phi$ in V], height: height),
      lq.diagram(..frame, strength),
      lq.colorbar(strength, label: [$|bold(E)|$ in V/m], height: height),
    )
  ]
}

#for run in read("runs") { layout(run) }
