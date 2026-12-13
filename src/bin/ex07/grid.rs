//! The potential on a rectangular grid, with the cells an electrode holds fixed.

use std::{
    collections::binary_heap::Iter,
    fs,
    ops::{Index, IndexMut},
    path::Path,
    str::FromStr,
};

use anyhow::{Context, Result, bail, ensure};

#[cfg(test)]
mod tests;

/// Potential per cell, row major in one flat `Vec`. A cell written `*v` in
/// the input is fixed at `v`, the rest are free.
///
/// `Clone` so the ω scan can relax a fresh copy of the same layout per run.
#[derive(Clone)]
pub(crate) struct Grid {
    rows: usize,
    cols: usize,
    values: Vec<f64>,
    fixed: Vec<bool>,
}

impl Grid {
    pub(crate) fn from_file(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        fs::read_to_string(path)
            .with_context(|| format!("reading {}", path.display()))?
            .parse()
    }

    pub(crate) fn rows(&self) -> usize {
        self.rows
    }

    pub(crate) fn cols(&self) -> usize {
        self.cols
    }

    /// Whether an electrode holds the cell at `(i, j)`, so relaxation leaves it alone.
    pub(crate) fn is_fixed(&self, (i, j): (usize, usize)) -> bool {
        self.fixed[i * self.cols + j]
    }

    /// Every `(i, j)`, row by row.
    pub(crate) fn cells(&self) -> impl Iterator<Item = (usize, usize)> + use<> {
        let (rows, cols) = (self.rows, self.cols);
        (0..rows).flat_map(move |i| (0..cols).map(move |j| (i, j)))
    }

    /// The cells off the border, the only ones that can be free
    pub(crate) fn interior(&self) -> impl Iterator<Item = (usize, usize)> + use<> {
        let (rows, cols) = (self.rows, self.cols);
        (1..rows - 1).flat_map(move |i| (1..cols - 1).map(move |j| (i, j)))
    }

    /// Mean of the four neighbours of an interior cell, the value ∇²φ = 0 asks for.
    pub(crate) fn neighbour_mean(&self, (i, j): (usize, usize)) -> f64 {
        0.25 * (self[(i - 1, j)] + self[(i + 1, j)] + self[(i, j - 1)] + self[(i, j + 1)])
    }

    /// Fails unless every cell of the outer ring is fixed.
    ///
    /// The solver relies on this: a free cell then always has four
    /// neighbours in bounds, so the stencil needs no edge cases. Every
    /// layout in `data/laplace_daten/` satisfies it.
    fn ensure_border_fixed(&self) -> Result<()> {
        let on_border = |i, j| i == 0 || i == self.rows - 1 || j == 0 || j == self.cols - 1;
        let bad = (0..self.rows)
            .flat_map(|i| (0..self.cols).map(move |j| (i, j)))
            .find(|&(i, j)| on_border(i, j) && !self.is_fixed((i, j)));
        match bad {
            Some((i, j)) => bail!("free cell on the border at {i} {j}"),
            None => Ok(()),
        }
    }
}

impl Index<(usize, usize)> for Grid {
    type Output = f64;
    fn index(&self, (i, j): (usize, usize)) -> &Self::Output {
        &self.values[i * self.cols + j]
    }
}

impl IndexMut<(usize, usize)> for Grid {
    fn index_mut(&mut self, (i, j): (usize, usize)) -> &mut Self::Output {
        &mut self.values[i * self.cols + j]
    }
}

impl FromStr for Grid {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        let mut values = Vec::new();
        let mut fixed = Vec::new();

        let cols = s
            .lines()
            .next()
            .context("layout is empty")?
            .split_whitespace()
            .count();
        ensure!(cols > 0, "the first row has no cells");

        // TODO: reject a row whose cell count differs from `cols`; as is, a
        // ragged file loads and every later row comes out shifted.
        for (i, line) in s.lines().enumerate() {
            let start = values.len();
            for (j, entry) in line.split_whitespace().enumerate() {
                let (is_fixed, number) = match entry.strip_prefix('*') {
                    Some(v) => (true, v),
                    None => (false, entry),
                };
                values.push(
                    number
                        .parse::<f64>()
                        .with_context(|| format!("failed to parse at {i} {j}"))?,
                );
                fixed.push(is_fixed);
            }
            let n_cells = values.len() - start;
            ensure!(
                n_cells == cols,
                "row {i} has {n_cells} cells but needs {cols}"
            );
        }

        let rows = values.len() / cols;

        let grid = Self {
            rows,
            cols,
            values,
            fixed,
        };
        grid.ensure_border_fixed()?;
        Ok(grid)
    }
}
