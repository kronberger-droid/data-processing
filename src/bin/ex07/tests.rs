use std::fs;

use super::*;

/// The lecturer's solved potential: one `i j phi` per line, rows separated
/// by blank lines.
fn read_reference(path: &str) -> Vec<(usize, usize, f64)> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter_map(|line| {
            let mut cols = line.split_whitespace();
            let i: f64 = cols.next()?.parse().unwrap();
            let j: f64 = cols.next()?.parse().unwrap();
            let phi: f64 = cols.next()?.parse().unwrap();
            Some((i as usize, j as usize, phi))
        })
        .collect()
}

/// The relaxed 30×30 plates match `pot_pl_ko30x30.dat`. How tightly the
/// lecturer converged is unknown, so the bound is loose.
#[test]
fn plates_match_the_reference_potential() {
    let mut grid = Grid::from_file("data/laplace_daten/pl_ko30x30.dat").unwrap();
    solver::relax(&mut grid, 1.8, TOLERANCE, MAX_SWEEPS).unwrap();

    let reference = read_reference("data/laplace_daten/pot_pl_ko30x30.dat");
    assert_eq!(reference.len(), grid.rows() * grid.cols());

    let worst = reference
        .iter()
        .map(|&(i, j, phi)| (grid[(i, j)] - phi).abs())
        .fold(0., f64::max);
    assert!(worst < 1e-2, "largest deviation {worst} V");
}
