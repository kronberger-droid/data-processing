---
tags: [ex05, statistics]
sheet: "[[exercises/Angaben05.pdf]]"
due: 2026-11-30
code: src/bin/ex05/main.rs
run: nu scripts/tunnel.nu start <user>@<host>, then cargo run --release --bin ex05
---

# Ex05: Loaded dice

The `wuerfel_server` on the course server throws one of 20 dice on request, `throw <n> <id>`. `scripts/tunnel.nu` forwards it to `localhost:56701`. `ex05` takes $n = 10^5$ throws of each die and prints one row of three statistics: one for how much information a throw carries, one for which faces are favoured, and one for whether a throw remembers the one before.

## Entropy

With $p_f$ the share of face $f$,

$$ H = -sum_(f=1)^6 p_f log_2 p_f $$

A fair die gives the maximum, $log_2 6 approx 2.585$ bits. Any loading lowers it, down to $0$ for a die that always shows one face. A face that never came up contributes nothing, the limit of $p log p$ at $0$.

## Deviation per face

For a fair die the count $N_f$ of face $f$ in $n$ throws is binomial with $p = 1 slash 6$:

$$ mu = n / 6, quad sigma = sqrt(n dot 1/6 dot 5/6), quad z_f = (N_f - mu) / sigma $$

At $n = 10^5$, $sigma approx 118$. A fair die keeps every $|z_f|$ within about 3, so a face at $+10$ is clearly favoured, and the signs show which faces gain at whose expense.

## Memory between throws

Entropy and the face counts only see the frequencies. A die that never repeats the face just thrown has fair frequencies and still is not fair. The pair counts $O_(i j)$, how often $i$ was followed directly by $j$, catch that. Without memory a pair is as likely as its two faces:

$$ E_(i j) = (n - 1) p_i p_j, quad chi^2 = sum_(i, j) (O_(i j) - E_(i j))^2 / E_(i j) $$

The pairs overlap, so $n$ throws hold $n - 1$ of them. Cells that expect nothing, from a face that never came up, are left out of the sum. With the frequencies estimated from the same throws, $chi^2$ of an independent die has about $(6 - 1)^2 = 25$ degrees of freedom, so a mean of $25$ and a spread of about $sqrt(50) approx 7$. Values in the hundreds mean the next throw depends on the last.
