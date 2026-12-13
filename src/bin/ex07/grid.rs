//! The potential on a rectangular grid, with the cells an electrode holds fixed.

use std::{
    fs,
    ops::{Index, IndexMut},
    path::Path,
    str::FromStr,
};

use anyhow::{Context, Result, ensure};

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

impl Grid {
    fn from_file(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        fs::read_to_string(path)
            .with_context(|| format!("reading {}", path.display()))?
            .parse()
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

        for (i, line) in s.lines().enumerate() {
            for (j, entry) in line.split_whitespace().enumerate() {
                match entry.strip_prefix('*') {
                    Some(v) => {
                        let value = v
                            .parse::<f64>()
                            .with_context(|| format!("failed to parse at {i} {j}"))?;
                        values.push(value);
                        fixed.push(true);
                    }
                    None => {
                        let value = entry
                            .parse::<f64>()
                            .with_context(|| format!("failed to parse at {i} {j}"))?;
                        values.push(value);
                        fixed.push(false);
                    }
                }
            }
        }

        let rows = values.len() / cols;

        Ok(Self {
            rows,
            cols,
            values,
            fixed,
        })
    }
}
