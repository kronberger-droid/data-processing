use super::*;

#[test]
fn reads_fixed_and_free_cells() {
    let grid: Grid = "*0 *10 *0\n*0 2.5 *0\n*0 *0 *0".parse().unwrap();
    assert_eq!((grid.rows(), grid.cols()), (3, 3));
    assert_eq!(grid[(0, 1)], 10.0);
    assert_eq!(grid[(1, 1)], 2.5);
    assert!(grid.is_fixed((0, 1)));
    assert!(!grid.is_fixed((1, 1)));
}

#[test]
fn rejects_a_ragged_row() {
    assert!("*0 *0 *0\n*0 0\n*0 *0 *0".parse::<Grid>().is_err());
}

#[test]
fn rejects_a_free_cell_on_any_edge() {
    assert!("*0 0 *0\n*0 0 *0\n*0 *0 *0".parse::<Grid>().is_err());
    assert!("*0 *0 *0\n0 0 *0\n*0 *0 *0".parse::<Grid>().is_err());
    assert!("*0 *0 *0\n*0 0 0\n*0 *0 *0".parse::<Grid>().is_err());
    assert!("*0 *0 *0\n*0 0 *0\n*0 0 *0".parse::<Grid>().is_err());
}

#[test]
fn every_layout_but_the_clipped_cylinder_loads() {
    for entry in fs::read_dir("data/laplace_daten").unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if !name.ends_with(".dat") || name.starts_with("pot_") {
            continue;
        }
        let loaded = Grid::from_file(&path);
        assert_eq!(loaded.is_ok(), name != "zyl-100x100-40-50-0.dat", "{name}");
    }
}
