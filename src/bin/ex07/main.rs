//! Aufgabe 7, `exercises/Angaben07.pdf`: potential and E-field of an electrode
//! layout from the Laplace equation, solved by successive over-relaxation.
//!
//! The layouts are in `data/laplace_daten/*.dat`. Output goes to
//! `out/ex07_<layout>_*.dat`, space separated with a header row.

use std::path::Path;

use anyhow::{Context, Result, bail};

mod field;
mod grid;
mod solver;

#[cfg(test)]
mod tests;

use field::FieldPoint;
use grid::Grid;

/// Largest change of any cell in one sweep, in volts, below which the
/// potential counts as settled. The electrodes sit at ±10 V.
const TOLERANCE: f64 = 1e-6;

/// Sweeps after which a run counts as diverged.
const MAX_SWEEPS: usize = 100_000;

/// Relaxes one layout and writes its potential and E-field.
fn solve(path: &str, omega: f64) -> Result<()> {
    let mut grid = Grid::from_file(path)?;
    let sweeps = solver::relax(&mut grid, omega, TOLERANCE, MAX_SWEEPS)?;
    println!("{path}: settled after {sweeps} sweeps at ω = {omega}");

    let name = layout_name(path)?;
    write_potential(&name, &grid)?;
    write_field(&name, &field::e_field(&grid))
}

/// Counts the sweeps per ω for one layout and writes them, the data for
/// finding the optimal ω.
fn scan(path: &str) -> Result<()> {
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

    write_scan(&layout_name(path)?, &runs)
}

/// The layout's file stem, `pl_ko30x30` for `data/laplace_daten/pl_ko30x30.dat`.
fn layout_name(path: &str) -> Result<String> {
    Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(str::to_owned)
        .with_context(|| format!("no file name in {path}"))
}

/// `out/ex07_<name>_pot.dat`: columns `x y phi`, x and y in metres
/// (index × [`field::SPACING`]), a blank line after each row so gnuplot
/// and lilaq can read it as a surface.
fn write_potential(name: &str, grid: &Grid) -> Result<()> {
    todo!()
}

/// `out/ex07_<name>_field.dat`: columns `x y ex ey`, positions in metres,
/// E in V/m.
fn write_field(name: &str, field: &[FieldPoint]) -> Result<()> {
    todo!()
}

/// `out/ex07_<name>_scan.dat`: columns `omega sweeps`, leaving out the ω
/// that did not converge.
fn write_scan(name: &str, runs: &[(f64, Option<usize>)]) -> Result<()> {
    todo!()
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        // One layout at a given ω: potential and field.
        ["solve", path, omega] => solve(path, omega.parse()?),
        // Sweep count per ω, for the optimum.
        ["scan", path] => scan(path),
        _ => bail!("usage: ex07 solve <layout> <omega> | scan <layout>"),
    }
}
