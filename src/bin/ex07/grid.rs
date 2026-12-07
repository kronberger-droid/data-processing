//! The potential on a rectangular grid, with the cells an electrode holds fixed.

#[cfg(test)]
mod tests;

/// Potential per cell, row major in one flat `Vec`. A cell written `*v` in
/// the input is fixed at `v`, the rest are free.
#[allow(dead_code)]
pub(crate) struct Grid {
    rows: usize,
    cols: usize,
    values: Vec<f64>,
    fixed: Vec<bool>,
}
