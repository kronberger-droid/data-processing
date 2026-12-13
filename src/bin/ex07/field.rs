//! The electric field E = −∇φ of a relaxed grid, by central differences.
//!
//! x runs along the columns (index j) and y along the rows (index i).

use crate::grid::Grid;

#[cfg(test)]
mod tests;

/// Distance between neighbouring cells in metres, from the header of the
/// lecturer's `data/laplace_daten/gradient.tmp`.
pub(crate) const SPACING: f64 = 1e-3;

/// E at one cell, in V/m.
pub(crate) struct FieldPoint {
    pub(crate) i: usize,
    pub(crate) j: usize,
    pub(crate) ex: f64,
    pub(crate) ey: f64,
}

/// E at every interior cell:
/// `ex = −(φ[i, j+1] − φ[i, j−1]) / 2h` and `ey` likewise along i.
/// The border lacks a neighbour on its outer side and is left out.
pub(crate) fn e_field(grid: &Grid) -> Vec<FieldPoint> {
    grid.interior()
        .filter(|(i, j)| !grid.is_fixed((*i, *j)))
        .map(|(i, j)| FieldPoint {
            i,
            j,
            ex: -(grid[(i, j + 1)] - grid[(i, j - 1)]) / (2.0 * SPACING),
            ey: -(grid[(i + 1, j)] - grid[(i - 1, j)]) / (2.0 * SPACING),
        })
        .collect()
}
