use super::*;

/// φ rising by 1 V per column is a uniform field of −1/h along x and none along y.
#[test]
fn linear_potential_gives_a_uniform_field() {
    let grid: Grid = "*0 *1 *2\n*0 1 *2\n*0 *1 *2".parse().unwrap();
    let field = e_field(&grid);

    assert_eq!(field.len(), 1, "only the one interior cell");
    let point = &field[0];
    assert_eq!((point.i, point.j), (1, 1));
    assert!((point.ex + 1.0 / SPACING).abs() < 1e-9, "ex = {}", point.ex);
    assert!(point.ey.abs() < 1e-9, "ey = {}", point.ey);
}
