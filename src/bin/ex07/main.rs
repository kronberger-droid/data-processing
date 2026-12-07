//! Aufgabe 7, `exercises/Angaben07.pdf`: potential and E-field of an electrode
//! layout from the Laplace equation, solved by successive over-relaxation.
//!
//! The layouts are in `data/laplace_daten/*.dat`.

use anyhow::Result;

mod grid;

#[cfg(test)]
mod tests;

#[allow(unused_imports)]
use grid::Grid;

fn main() -> Result<()> {
    Ok(())
}
