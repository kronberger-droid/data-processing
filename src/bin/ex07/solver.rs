//! Successive over-relaxation (SOR) of the discrete Laplace equation.
//!
//! On the grid, ∇²φ = 0 says each free cell equals the mean of its four
//! neighbours. SOR sweeps the grid in place and moves every free cell past
//! that mean by the factor ω: 1 is Gauss-Seidel, 1 < ω < 2 converges faster,
//! ω ≥ 2 diverges.

use anyhow::Result;

use crate::grid::Grid;

#[cfg(test)]
mod tests;

/// Relaxes `grid` in place until no free cell moves by more than
/// `tolerance` in one sweep, and returns how many sweeps that took.
///
/// Fails if `max_sweeps` pass first, which is what an ω of 2 or more does.
pub(crate) fn relax(grid: &mut Grid, omega: f64, tolerance: f64, max_sweeps: usize) -> Result<usize> {
    todo!()
}

/// One in-place sweep over the interior: each free cell moves by ω times
/// its distance to the mean of its four neighbours, reading the neighbours
/// this sweep already updated. Returns the largest |change| of any cell.
fn sweep(grid: &mut Grid, omega: f64) -> f64 {
    todo!()
}

/// Relaxes a fresh copy of `grid` once per ω and pairs each ω with its
/// sweep count, `None` where it did not converge within `max_sweeps`.
pub(crate) fn scan_omega(
    grid: &Grid,
    omegas: &[f64],
    tolerance: f64,
    max_sweeps: usize,
) -> Vec<(f64, Option<usize>)> {
    todo!()
}

/// The optimal ω for an n × n square with a fixed border,
/// 2 / (1 + sin(π / n)), to set the scan's minimum against.
pub(crate) fn omega_theory(n: usize) -> f64 {
    todo!()
}
