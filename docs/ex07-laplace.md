---
tags: [ex07, pde, relaxation]
sheet: "[[exercises/Angaben07.pdf]]"
due: 2026-12-14
code: src/bin/ex07/main.rs
run: cargo run --release --bin ex07 -- data
---

# Ex07: Laplace equation by over-relaxation

Potential and field of electrode layouts on a square grid. Each layout in `data/laplace_daten/` lists one value per cell, and `*v` marks a cell an electrode holds at $v$ volts. The outer ring is always an electrode at $0$.

## Discretisation

Between the electrodes there is no charge, so $nabla^2 phi = 0$. With central differences on a grid of spacing $h$,

$$ (phi_(i+1, j) + phi_(i-1, j) + phi_(i, j+1) + phi_(i, j-1) - 4 phi_(i j)) / h^2 = 0 $$

so every free cell equals the mean of its four neighbours, and $h$ drops out.

## Relaxation

One equation per free cell, but no matrix is built. A sweep visits the free cells row by row and moves each towards that mean:

$$ phi_(i j) <- phi_(i j) + omega (macron(phi)_(i j) - phi_(i j)) $$

The sweep writes in place, so later cells already see this sweep's updates (Gauss-Seidel). $omega = 1$ sets each cell to the mean, $1 < omega < 2$ overshoots on purpose, $omega >= 2$ diverges. The run stops once no cell moves by more than $10^(-6)$ V in a sweep.

## Optimal ω

For an empty $n times n$ square the slowest error mode spans the whole box, and theory gives

$$ omega_"opt" = 2 / (1 + sin(pi / n)) $$

Measured, the minimum of sweeps against $omega$ lies below it:

| layout | $n$ | best $omega$ | theory |
|---|---|---|---|
| `pl_ko30x30` | 30 | 1.63 | 1.81 |
| `pl_ko60x60` | 60 | 1.84 | 1.90 |
| `zyl-100x100-20-49-0` | 100 | 1.87 | 1.94 |

The electrodes split the box into smaller regions, and the slowest mode spans only those. Solving $1.63 = 2 slash (1 + sin(pi slash n))$ gives $n approx 14$ for the plates, about the size of the regions between them. The curve is also steeper above the optimum than below it, so an $omega$ chosen a little low costs less than one a little high.

## Field

$$ E_x = -(phi_(i, j+1) - phi_(i, j-1)) / (2 h), quad E_y = -(phi_(i+1, j) - phi_(i-1, j)) / (2 h) $$

at every free cell, with $h = 1 "mm"$ as in the lecturer's `gradient.tmp`. Near the ends of a plate $|bold(E)|$ diverges and the grid cannot resolve it, so the plot draws arrows of one length for the direction and shows $|bold(E)|$ on a log scale beside it.

## Checks

- The relaxed `pl_ko30x30` matches the lecturer's `pot_pl_ko30x30.dat` to within $10^(-2)$ V.
- `zyl-100x100-40-50-0` is rejected: its outer cylinder of radius 50 is clipped by the 100-cell grid, which leaves free cells on the border, where the stencil would read outside the grid.
