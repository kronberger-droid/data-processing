//! Aufgabe 7, `exercises/Angaben07.pdf`: potential and E-field of an electrode
//! layout from the Laplace equation, solved by successive over-relaxation.
//!
//! The layouts are in `data/laplace_daten/*.dat`. Output goes to
//! `out/ex07_<layout>_*.dat`, space separated.

use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
};

use anyhow::{Context, Result, bail};

mod field;
mod grid;
mod solver;

#[cfg(test)]
mod tests;

use field::{FieldPoint, SPACING};
use grid::Grid;

/// Largest change of any cell in one sweep, in volts, below which the
/// potential counts as settled. The electrodes sit at ±10 V.
const TOLERANCE: f64 = 1e-6;

/// Sweeps after which a run counts as diverged.
const MAX_SWEEPS: usize = 100_000;

/// The layouts `data` solves. Left out: the 1040 × 1040 cylinder, whose
/// potential alone would be a 10 MB file, and `zyl-100x100-40-50-0`, whose
/// outer cylinder of radius 50 is cut off by the grid and leaves free cells
/// on the border.
const LAYOUTS: [&str; 9] = [
    "pl_ko30x30",
    "pl_ko60x60",
    "dach_ko60x60",
    "dach_l_ko60x60",
    "loch_ko60x60",
    "zyl-100x100-20-49-0",
    "zyl-100x100-20-49-20",
    "zyl-200x200-40-98-40",
    "zyl-260x260-100-125-0",
];

/// The layouts `data` scans for the optimal ω.
const SCANNED: [&str; 3] = ["pl_ko30x30", "pl_ko60x60", "zyl-100x100-20-49-0"];

/// Relaxes one layout, writes its potential and E-field and returns the
/// sweeps it took.
fn solve(path: &str, omega: f64) -> Result<usize> {
    let mut grid = Grid::from_file(path)?;
    let sweeps = solver::relax(&mut grid, omega, TOLERANCE, MAX_SWEEPS)?;
    println!("{path}: settled after {sweeps} sweeps at ω = {omega:.3}");

    let name = layout_name(path)?;
    write_potential(&name, &grid)?;
    write_field(&name, &field::e_field(&grid))?;
    Ok(sweeps)
}

/// Counts the sweeps per ω for one layout, writes them and returns the ω
/// with the fewest.
fn scan(path: &str) -> Result<f64> {
    let grid = Grid::from_file(path)?;
    let omegas: Vec<f64> = (100..200).map(|k| k as f64 / 100.).collect();
    let runs = solver::scan_omega(&grid, &omegas, TOLERANCE, MAX_SWEEPS);

    let (best, sweeps) = runs
        .iter()
        .filter_map(|&(omega, sweeps)| Some((omega, sweeps?)))
        .min_by_key(|&(_, sweeps)| sweeps)
        .context("no ω converged")?;
    println!(
        "{path}: fewest sweeps ({sweeps}) at ω = {best}, theory for a square of {} gives {:.3}",
        grid.rows(),
        solver::omega_theory(grid.rows())
    );

    write_scan(&layout_name(path)?, &runs)?;
    Ok(best)
}

/// Everything `typst/ex07.typ` reads: every layout of [`LAYOUTS`] relaxed at
/// the theoretical ω of its size, the scans of [`SCANNED`], and an index of
/// each, `out/ex07_runs.dat` (`name omega sweeps`) and `out/ex07_scans.dat`
/// (`name best theory`).
fn data() -> Result<()> {
    let path = |name: &str| format!("data/laplace_daten/{name}.dat");

    let mut runs = create("runs")?;
    writeln!(runs, "name omega sweeps")?;
    for name in LAYOUTS {
        let omega = solver::omega_theory(Grid::from_file(path(name))?.rows());
        let sweeps = solve(&path(name), omega)?;
        writeln!(runs, "{name} {omega} {sweeps}")?;
    }
    runs.flush()?;

    let mut scans = create("scans")?;
    writeln!(scans, "name best theory")?;
    for name in SCANNED {
        let best = scan(&path(name))?;
        let theory = solver::omega_theory(Grid::from_file(path(name))?.rows());
        writeln!(scans, "{name} {best} {theory}")?;
    }
    scans.flush()?;
    Ok(())
}

/// The layout's file stem, `pl_ko30x30` for `data/laplace_daten/pl_ko30x30.dat`.
fn layout_name(path: &str) -> Result<String> {
    Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(str::to_owned)
        .with_context(|| format!("no file name in {path}"))
}

fn create(stem: &str) -> Result<BufWriter<File>> {
    fs::create_dir_all("out")?;
    let path = format!("out/ex07_{stem}.dat");
    Ok(BufWriter::new(
        File::create(&path).with_context(|| format!("creating {path}"))?,
    ))
}

/// `out/ex07_<name>_potential.dat`: φ in volts as a bare matrix, one grid
/// row per line and no header, the 2-D array lilaq's `colormesh` and
/// `contour` take. Positions follow from the indices and [`SPACING`].
fn write_potential(name: &str, grid: &Grid) -> Result<()> {
    let mut file = create(&format!("{name}_potential"))?;
    for i in 0..grid.rows() {
        let row: Vec<String> = (0..grid.cols()).map(|j| grid[(i, j)].to_string()).collect();
        writeln!(file, "{}", row.join(" "))?;
    }
    file.flush()?;
    Ok(())
}

/// `out/ex07_<name>_field.dat`: columns `x y ex ey`, positions in metres
/// with x along the columns, E in V/m.
fn write_field(name: &str, field: &[FieldPoint]) -> Result<()> {
    let mut file = create(&format!("{name}_field"))?;
    writeln!(file, "x y ex ey")?;
    for p in field {
        let (x, y) = (p.j as f64 * SPACING, p.i as f64 * SPACING);
        writeln!(file, "{x} {y} {:e} {:e}", p.ex, p.ey)?;
    }
    file.flush()?;
    Ok(())
}

/// `out/ex07_<name>_scan.dat`: columns `omega sweeps`, leaving out the ω
/// that did not converge.
fn write_scan(name: &str, runs: &[(f64, Option<usize>)]) -> Result<()> {
    let mut file = create(&format!("{name}_scan"))?;
    writeln!(file, "omega sweeps")?;
    for &(omega, sweeps) in runs {
        if let Some(sweeps) = sweeps {
            writeln!(file, "{omega} {sweeps}")?;
        }
    }
    file.flush()?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        // One layout at a given ω: potential and field.
        ["solve", path, omega] => solve(path, omega.parse()?).map(drop),
        // Sweep count per ω, for the optimum.
        ["scan", path] => scan(path).map(drop),
        // All the plots read.
        ["data"] => data(),
        _ => bail!("usage: ex07 solve <layout> <omega> | scan <layout> | data"),
    }
}
