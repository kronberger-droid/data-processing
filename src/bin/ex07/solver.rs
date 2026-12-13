//! Successive over-relaxation (SOR) of the discrete Laplace equation.
//!
//! On the grid, ∇²φ = 0 says each free cell equals the mean of its four
//! neighbours. SOR sweeps the grid in place and moves every free cell past
//! that mean by the factor ω: 1 is Gauss-Seidel, 1 < ω < 2 converges faster,
//! ω ≥ 2 diverges.

use std::f64::consts::PI;

use anyhow::{Result, anyhow, bail};

use crate::grid::Grid;

#[cfg(test)]
mod tests;

/// Relaxes `grid` in place until no free cell moves by more than
/// `tolerance` in one sweep, and returns how many sweeps that took.
///
/// Fails if `max_sweeps` pass first, which is what an ω of 2 or more does.
pub(crate) fn relax(
    grid: &mut Grid,
    omega: f64,
    tolerance: f64,
    max_sweeps: usize,
) -> Result<usize> {
    for i in 1..max_sweeps + 1 {
        let max_change = sweep(grid, omega);
        if !max_change.is_finite() {
            bail!("diverged after {i} sweeps at {omega}");
        }
        if max_change <= tolerance {
            return Ok(i);
        }
    }
    Err(anyhow!("did not converge in {max_sweeps} sweeps"))
}

/// One in-place sweep over the interior: each free cell moves by ω times
/// its distance to the mean of its four neighbours, reading the neighbours
/// this sweep already updated. Returns the largest |change| of any cell.
fn sweep(grid: &mut Grid, omega: f64) -> f64 {
    let mut max_change: f64 = 0.;
    for (i, j) in grid.interior() {
        if grid.is_fixed((i, j)) {
            continue;
        }
        let dist: f64 = omega * (grid.neighbour_mean((i, j)) - grid[(i, j)]);
        grid[(i, j)] += dist;
        max_change = max_change.max(dist.abs());
    }
    max_change
}

/// Relaxes a fresh copy of `grid` once per ω and pairs each ω with its
/// sweep count, `None` where it did not converge within `max_sweeps`.
pub(crate) fn scan_omega(
    grid: &Grid,
    omegas: &[f64],
    tolerance: f64,
    max_sweeps: usize,
) -> Vec<(f64, Option<usize>)> {
    omegas
        .iter()
        .map(|&omega| {
            let mut run = grid.clone();
            (omega, relax(&mut run, omega, tolerance, max_sweeps).ok())
        })
        .collect()
}

/// The optimal ω for an n × n square with a fixed border,
/// 2 / (1 + sin(π / n)), to set the scan's minimum against.
pub(crate) fn omega_theory(n: usize) -> f64 {
    2. / (1. + (PI / n as f64).sin())
}
