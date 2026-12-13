use super::*;

const TOLERANCE: f64 = 1e-9;

/// One free cell under a plate at 1 V and three at 0 V settles at the mean, 0.25.
#[test]
fn single_free_cell_settles_at_the_mean_of_its_neighbours() {
    let mut grid: Grid = "*0 *1 *0\n*0 0 *0\n*0 *0 *0".parse().unwrap();
    relax(&mut grid, 1.5, TOLERANCE, 1000).unwrap();
    assert!((grid[(1, 1)] - 0.25).abs() < 1e-6, "got {}", grid[(1, 1)]);
}

/// A cell above its target has to come down, not only up.
#[test]
fn free_cell_above_its_neighbours_comes_down() {
    let mut grid: Grid = "*0 *0 *0\n*0 5 *0\n*0 *0 *0".parse().unwrap();
    relax(&mut grid, 1.5, TOLERANCE, 1000).unwrap();
    assert!(grid[(1, 1)].abs() < 1e-6, "got {}", grid[(1, 1)]);
}

#[test]
fn fixed_cells_keep_their_value() {
    let mut grid: Grid = "*0 *1 *0\n*0 0 *0\n*0 *0 *0".parse().unwrap();
    relax(&mut grid, 1.5, TOLERANCE, 1000).unwrap();
    assert_eq!(grid[(0, 1)], 1.0);
}

#[test]
fn omega_of_two_or_more_does_not_converge() {
    let mut grid = Grid::from_file("data/laplace_daten/pl_ko30x30.dat").unwrap();
    assert!(relax(&mut grid, 2.05, TOLERANCE, 10_000).is_err());
}

#[test]
fn theory_puts_the_optimum_near_1_9_for_60_cells() {
    assert!((omega_theory(60) - 1.9005).abs() < 1e-3);
}
