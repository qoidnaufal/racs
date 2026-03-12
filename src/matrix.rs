/// A square matrix of logical size N×N,
/// stored in a P×P array where P = padded_size(N).
/// Padding rows/columns are always zero and never
/// touched by any operation, so they don't affect correctness.
///
/// Alignment is 32 bytes (4 × f64) for cache friendliness.
///
/// # Examples
/// 
/// ```ignore
/// const N: usize = 7;
/// const P: usize = padded_size(N); // 8
/// type Mat7x7 = PaddedMatrix<N, P>;
///
/// let mut g = Mat7x7::ZERO;
/// let lu = g.lu_factor();
/// let x  = lu.solve(&b);
/// ```
#[repr(align(32))]
#[derive(Clone, Copy)]
pub struct PaddedMatrix<const N: usize, const P: usize> {
    /// Row-major storage. Rows and columns in [N..P] are always 0.0.
    pub data: [[f64; P]; P],
}

pub const fn padded_size(n: usize) -> usize {
    (n + 3) & !3
}

impl<const N: usize, const P: usize> PaddedMatrix<N, P> {
    pub const ZERO: Self = Self { data: [[0f64; P]; P] };

    pub fn identity() -> Self {
        let mut m = Self::ZERO;
        for i in 0..N {
            m.data[i][i] = 1.0;
        }
        m
    }

    pub fn from_flat(src: &[f64]) -> Self {
        debug_assert_eq!(src.len(), N * N, "from_flat: expected N*N elements");
        let mut m = Self::ZERO;
        for i in 0..N {
            for j in 0..N {
                m.data[i][j] = src[i * N + j];
            }
        }
        m
    }

    #[inline(always)]
    pub fn get(&self, i: usize, j: usize) -> f64 {
        self.data[i][j]
    }

    #[inline(always)]
    pub fn set(&mut self, i: usize, j: usize, val: f64) {
        self.data[i][j] = val;
    }

    /// Add `val` to element (i, j) — the common MNA stamping operation.
    #[inline(always)]
    pub fn stamp(&mut self, i: usize, j: usize, val: f64) {
        self.data[i][j] += val;
    }

    /// Stamp a 2-terminal element (e.g. a conductance G between nodes p and q).
    /// Adds the standard ±G / ±G pattern into the conductance matrix.
    /// Pass node index N (or a sentinel) to mean "ground" — those stamps are skipped.
    #[inline(always)]
    pub fn stamp_2_nodes(&mut self, p: usize, q: usize, val: f64) {
        if p < N { self.data[p][p] += val; }
        if q < N { self.data[q][q] += val; }
        if p < N && q < N {
            self.data[p][q] -= val;
            self.data[q][p] -= val;
        }
    }

    /// Factor in-place using Doolittle LU with partial pivoting.
    /// Returns a `PaddedLU` that holds the factored form and permutation.
    /// The original matrix is not modified.
    pub fn lu_factor(&self) -> PaddedLU<N, P> {
        PaddedLU::factor(self)
    }
}

/// Result of factoring a `PaddedMatrix`. Stores the combined L\U form
/// (L strictly lower, U upper including diagonal) together with the
/// row permutation applied during partial pivoting.
///
/// Solving is done directly from the combined storage without extracting
/// separate L and U matrices, saving two full matrix copies per factor step.
pub struct PaddedLU<const N: usize, const P: usize> {
    /// Combined Doolittle storage: upper triangle (incl. diagonal) = U,
    /// strict lower triangle = L multipliers (L diagonal is implicitly 1).
    lu: PaddedMatrix<N, P>,
    /// perm[i] = original row index now at row i.
    pub perm: [usize; N],
}

impl<const N: usize, const P: usize> PaddedLU<N, P> {
    /// Compute the LU factorisation of `src` with partial pivoting.
    pub fn factor(src: &PaddedMatrix<N, P>) -> Self {
        let mut lu = *src;
        let mut perm: [usize; N] = core::array::from_fn(|i| i);

        for k in 0..N {
            // ── find pivot in column k at or below diagonal ──
            let mut max_val = lu.data[k][k].abs();
            let mut max_row = k;
            for i in k + 1..N {
                let v = lu.data[i][k].abs();
                if v > max_val {
                    max_val = v;
                    max_row = i;
                }
            }

            if max_row != k {
                lu.data.swap(max_row, k);
                perm.swap(max_row, k);
            }

            // ── compute multipliers ──
            let pivot = lu.data[k][k];
            if pivot == 0.0 {
                // Singular or numerically zero — leave column as-is.
                // Callers should check for zero diagonal in U if needed.
                continue;
            }
            let inv_pivot = 1.0 / pivot;
            for i in k + 1..N {
                lu.data[i][k] *= inv_pivot;
            }

            // ── rank-1 update of trailing submatrix ──
            // Split borrows so the borrow checker is happy.
            let (upper, lower) = lu.data.split_at_mut(k + 1);
            let pivot_row = &upper[k];

            for row in lower[..N - k - 1].iter_mut() {
                let mult = row[k];

                // Vectorisation-friendly: inner loop over P (a compile-time
                // constant aligned to 4), so LLVM can emit 4-wide f64 SIMD.
                let mut j = k + 1;
                while j + 4 <= P {
                    row[j]     -= mult * pivot_row[j];
                    row[j + 1] -= mult * pivot_row[j + 1];
                    row[j + 2] -= mult * pivot_row[j + 2];
                    row[j + 3] -= mult * pivot_row[j + 3];
                    j += 4;
                }
                // Scalar tail for any remainder (only needed if N is not a
                // multiple of 4, but P already pads so the while above
                // covers all of [k+1..P]; this loop covers [P..N] which is
                // always empty by construction — kept for safety).
                while j < N {
                    row[j] -= mult * pivot_row[j];
                    j += 1;
                }
            }
        }

        PaddedLU { lu, perm }
    }

    /// Solve A·x = b, where A was the matrix passed to `factor()`.
    ///
    /// Does NOT re-factor. Call `factor()` once per matrix change, then
    /// call `solve()` for each RHS (e.g. each audio sample if the matrix
    /// is constant, or after each Newton step if it changes).
    pub fn solve(&self, b: &[f64; N]) -> [f64; N] {
        let mut x = [0.0f64; N];

        // ── apply row permutation to RHS ──
        for i in 0..N {
            x[i] = b[self.perm[i]];
        }

        // ── forward substitution: solve L·y = Pb ──
        // L is unit lower triangular; diagonal is implicitly 1, no division.
        for i in 0..N {
            for j in 0..i {
                x[i] -= self.lu.data[i][j] * x[j];
            }
        }

        // ── back substitution: solve U·x = y ──
        for i in (0..N).rev() {
            for j in i + 1..N {
                x[i] -= self.lu.data[i][j] * x[j];
            }
            x[i] /= self.lu.data[i][i];
        }

        x
    }

    /// Solve in-place: overwrites `b` with the solution.
    /// Avoids one copy vs `solve()` — useful in tight audio loops.
    pub fn solve_in_place(&self, b: &mut [f64; N]) {
        // permute
        let mut tmp = [0.0f64; N];
        for i in 0..N {
            tmp[i] = b[self.perm[i]];
        }

        // forward
        for i in 0..N {
            for j in 0..i {
                tmp[i] -= self.lu.data[i][j] * tmp[j];
            }
        }

        // back
        for i in (0..N).rev() {
            for j in i + 1..N {
                tmp[i] -= self.lu.data[i][j] * tmp[j];
            }
            tmp[i] /= self.lu.data[i][i];
        }

        *b = tmp;
    }

    /// Returns true if the factored U has a zero (or near-zero) diagonal,
    /// indicating a singular or poorly conditioned matrix.
    pub fn is_singular(&self, tol: f64) -> bool {
        for i in 0..N {
            if self.lu.data[i][i].abs() <= tol {
                return true;
            }
        }
        false
    }
}

impl<const N: usize, const P: usize> std::ops::Index<usize> for PaddedMatrix<N, P> {
    type Output = [f64];

    fn index(&self, index: usize) -> &Self::Output {
        unsafe {
            &self.data.get_unchecked(index)[..N]
        }
    }
}

impl<const N: usize, const P: usize> std::ops::IndexMut<usize> for PaddedMatrix<N, P> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        unsafe {
            &mut self.data.get_unchecked_mut(index)[..N]
        }
    }
}

impl<const N: usize, const P: usize> core::ops::Mul for PaddedMatrix<N, P> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        let mut c = Self::ZERO;
        for i in 0..N {
            for k in 0..N {
                let aik = self.data[i][k];
                if aik == 0.0 { continue; }
                for j in 0..N {
                    c.data[i][j] += aik * rhs.data[k][j];
                }
            }
        }
        c
    }
}

impl<const N: usize, const P: usize> PartialEq for PaddedMatrix<N, P> {
    fn eq(&self, other: &Self) -> bool {
        for i in 0..N {
            for j in 0..N {
                if self.data[i][j] != other.data[i][j] { return false; }
            }
        }
        true
    }
}

impl<const N: usize, const P: usize> std::fmt::Debug for PaddedMatrix<N, P> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut max_width = 1usize;
        for i in 0..N {
            for j in 0..N {
                let v = self.data[i][j];
                let digits = if v == 0.0 {
                    1
                } else {
                    v.abs().log10().floor() as usize + 1
                };
                if digits > max_width {
                    max_width = digits;
                }
            }
        }

        let col_width = max_width + 4; // '.' + 2 decimals + sign + 1 gap

        writeln!(f, "Matrix<{N}x{N}> => padding: {P}")?;
        for i in 0..N {
            let mut row = String::with_capacity(2 + N * col_width + 4);
            row.push('│');
            for j in 0..N {
                let val = self.data[i][j];
                let sub = if val.is_sign_negative() { 1 } else { 0 };
                use std::fmt::Write;
                write!(row, "  {:>width$.2}", val, width = col_width - sub).ok();
            }
            row.push_str("  │\n");
            f.write_str(&row)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod padded_tests {
    use super::*;
    use crate::mat;

    fn reconstruct_and_check<const N: usize, const P: usize>(
        original: &PaddedMatrix<N, P>,
        lu: &PaddedLU<N, P>,
        tol: f64,
    ) {
        let mut l = PaddedMatrix::<N, P>::identity();
        let mut u = PaddedMatrix::<N, P>::ZERO;
        for i in 0..N {
            for j in 0..N {
                if i > j      { l.data[i][j] = lu.lu.data[i][j]; }
                else          { u.data[i][j] = lu.lu.data[i][j]; }
            }
        }
        let lu_prod = l * u;

        let mut inv_perm = [0usize; N];
        for i in 0..N { inv_perm[lu.perm[i]] = i; }

        for i in 0..N {
            for j in 0..N {
                let a_ij   = original.data[i][j];
                let lu_ij  = lu_prod.data[inv_perm[i]][j];
                assert!(
                    (a_ij - lu_ij).abs() < tol,
                    "reconstruct mismatch at ({i},{j}): original={a_ij}, L·U={lu_ij}"
                );
            }
        }
    }

    #[test]
    fn test_padded_size() {
        assert_eq!(padded_size(4),  4);
        assert_eq!(padded_size(5),  8);
        assert_eq!(padded_size(7),  8);
        assert_eq!(padded_size(8),  8);
        assert_eq!(padded_size(9),  12);
        assert_eq!(padded_size(12), 12);
        assert_eq!(padded_size(13), 16);
    }

    #[test]
    fn test_3x3_solve() {
        // Simple 3×3 known system: [[2,1,0],[1,3,1],[0,1,2]] · x = [1,2,3]
        // Solution: x = [-1/4, 3/2, 3/4]  (approx)
        const N: usize = 3;
        const P: usize = padded_size(N); // 4

        let mut m = PaddedMatrix::<N, P>::ZERO;
        m.data[0] = [2.0, 1.0, 0.0, 0.0];
        m.data[1] = [1.0, 3.0, 1.0, 0.0];
        m.data[2] = [0.0, 1.0, 2.0, 0.0];

        let b = [1.0f64, 2.0, 3.0];
        let lu = m.lu_factor();
        let x  = lu.solve(&b);

        // Verify A·x ≈ b
        for i in 0..N {
            let mut ax = 0.0f64;
            for j in 0..N { ax += m.data[i][j] * x[j]; }
            assert!((ax - b[i]).abs() < 1e-12, "row {i}: A·x={ax}, b={}", b[i]);
        }
    }

    #[test]
    fn test_7x7_mna_like() {
        // Synthetic 7-node system representative of a small MNA stamp
        const N: usize = 7;

        // Diagonally dominant random-ish matrix so it's well conditioned
        let flat: [f64; 49] = [
             10.0, -1.0,  2.0,  0.0,  0.0, -1.0,  0.0,
             -1.0,  11.0, -1.0,  3.0,  0.0,  0.0,  1.0,
              2.0, -1.0,  10.0, -1.0,  0.0,  0.0, -2.0,
              0.0,  3.0, -1.0,  8.0, -2.0,  0.0,  0.0,
              0.0,  0.0,  0.0, -2.0,  9.0, -1.0,  1.0,
             -1.0,  0.0,  0.0,  0.0, -1.0,  7.0, -2.0,
              0.0,  1.0, -2.0,  0.0,  1.0, -2.0,  6.0,
        ];
        let m = mat!(7 => flat);
        let b = [1.0f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];

        let lu = m.lu_factor();
        assert!(!lu.is_singular(1e-10));

        let x = lu.solve(&b);

        // Verify A·x ≈ b
        for i in 0..N {
            let mut ax = 0.0f64;
            for j in 0..N { ax += flat[i * N + j] * x[j]; }
            assert!((ax - b[i]).abs() < 1e-10, "row {i}: A·x={ax:.6}, b={:.6}", b[i]);
        }

        reconstruct_and_check(&m, &lu, 1e-10);
    }

    #[test]
    fn test_stamp() {
        const N: usize = 4;
        const P: usize = padded_size(N);
        let mut m = PaddedMatrix::<N, P>::ZERO;
        m.stamp_2_nodes(0, 1, 1.0);
        assert_eq!(m.data[0][0],  1.0);
        assert_eq!(m.data[1][1],  1.0);
        assert_eq!(m.data[0][1], -1.0);
        assert_eq!(m.data[1][0], -1.0);
    }

    #[test]
    fn test_solve_in_place_matches_solve() {
        const N: usize = 5;
        let m = mat![5 =>
            4.0, 3.0, 0.0, 0.0, 1.0,
            3.0, 4.0,-1.0, 0.0, 0.0,
            0.0,-1.0, 4.0, 3.0, 0.0,
            0.0, 0.0, 3.0, 4.0,-1.0,
            1.0, 0.0, 0.0,-1.0, 4.0,
        ];
        let b  = [1.0f64, 2.0, 3.0, 4.0, 5.0];
        let lu = m.lu_factor();

        let x1 = lu.solve(&b);
        let mut b2 = b;
        lu.solve_in_place(&mut b2);

        for i in 0..N {
            assert!((x1[i] - b2[i]).abs() < 1e-14, "mismatch at {i}");
        }
    }
}
