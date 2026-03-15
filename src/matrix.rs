use crate::vector::{VecF64, VecU};

const ALIGN: usize = 4;
/// (element count + (align - 1)) & !(align - 1)
/// this one using align of 4
pub const fn padded_size(n: usize) -> usize {
    (n + (ALIGN - 1)) & !(ALIGN - 1)
}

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
#[repr(align(64))]
#[derive(Clone, Copy)]
pub struct Matrix<const N: usize> {
    /// Row-major storage. Rows and columns in [N..P] are always 0.0.
    pub data: [[f64; N]; N],
}

impl<const N: usize> Matrix<N> {
    pub const ZERO: Self = Self { data: [[0f64; N]; N] };

    pub const IDENTITY: Self = {
        let mut this = Self::ZERO;
        let mut i = 0;
        while i < N {
            this.data[i][i] = 1.0;
            i += 1;
        }
        this
    };

    #[inline(always)]
    pub fn identity() -> Self {
        let mut m = Self::ZERO;
        for i in 0..N {
            m.data[i][i] = 1.0;
        }
        m
    }

    #[inline(always)]
    pub fn from_flat(src: &[f64]) -> Self {
        debug_assert_eq!(src.len(), N * N, "from_flat: expected N*N elements");
        let mut m = Self::ZERO;
        for i in 0..N {
            let dst = &mut m[i];
            for j in 0..N {
                unsafe { *dst.get_unchecked_mut(j) = src[i * N + j] }
            }
        }
        m
    }

    #[inline(always)]
    pub fn iter(&self) -> core::slice::Iter<'_, [f64; N]> {
        self.data.iter()
    }

    #[inline(always)]
    pub fn iter_mut(&mut self) -> core::slice::IterMut<'_, [f64; N]> {
        self.data.iter_mut()
    }

    /// Factor in-place using Doolittle LU with partial pivoting.
    /// Returns a `PaddedLU` that holds the factored form and permutation.
    /// The original matrix is not modified.
    #[inline(always)]
    pub fn lu_factor(&self) -> LUMatrix<N> {
        LUMatrix::factor(self)
    }
}

/// Result of factoring a `PaddedMatrix`. Stores the combined L\U form
/// (L strictly lower, U upper including diagonal) together with the
/// row permutation applied during partial pivoting.
///
/// Solving is done directly from the combined storage without extracting
/// separate L and U matrices, saving two full matrix copies per factor step.
pub struct LUMatrix<const N: usize> {
    /// Combined Doolittle storage: upper triangle (incl. diagonal) = U,
    /// strict lower triangle = L multipliers (L diagonal is implicitly 1).
    pub lu: Matrix<N>,
    /// perm[i] = original row index now at row i.
    pub perm: VecU<N>,
}

impl<const N: usize> LUMatrix<N> {
    pub const INIT: Self = Self {
        lu: Matrix::ZERO,
        perm: VecU::ZERO,
    };

    #[inline(always)]
    pub fn factor_in_place(&mut self, src: &Matrix<N>) -> bool {
        self.lu = *src;
        self.perm.data = core::array::from_fn(|i| i);

        for i in 0..N {
            // ── find pivot in column k at or below diagonal ──
            // let mut max_val = unsafe { self.lu[i].get_unchecked(i).abs() };
            let mut max_val = 0.0;
            let mut max_row = i;

            for k in i..N {
                let v = unsafe { self.lu[k].get_unchecked(i).abs() };
                if v > max_val {
                    max_val = v;
                    max_row = k;
                }
            }

            if max_val < 1e-12 { return false }

            if max_row != i {
                self.lu.data.swap(max_row, i);
                self.perm.swap(max_row, i);
            }

            // ── compute multipliers ──
            let pivot = unsafe { *self.lu[i].get_unchecked(i) };
            let inv_pivot = pivot.recip();

            for j in i + 1..N {
                let row_j = &mut self.lu[j];
                let factor = unsafe { *row_j.get_unchecked(i) * inv_pivot };
                unsafe { *row_j.get_unchecked_mut(i) = factor };

                let (upper, lower) = self.lu.data.split_at_mut(j);
                let row_j = &mut lower[0];
                let row_i = &upper[i];

                row_j[i + 1..N].iter_mut().zip(row_i[i + 1..N].iter())
                    .for_each(|(a, b)| *a -= factor * *b);
            }

            // ── update of trailing submatrix ──
            // Split borrows so the borrow checker is happy.
            // let (upper, lower) = self.lu.data.split_at_mut(k + 1);
            // let pivot_row = &upper[k];

            // for row in lower[..N - k - 1].iter_mut() {
            //     let factor = row[k];

            //     row[k + 1..N].iter_mut()
            //         .zip(&pivot_row[k + 1..N])
            //         .for_each(|(dst, src)| *dst -= factor * *src);
            // }
        }

        true
    }

    /// Compute the LU factorisation of `src` with partial pivoting.
    #[inline(always)]
    pub fn factor(src: &Matrix<N>) -> Self {
        let mut lu = *src;
        let mut perm = VecU::sequential();

        for k in 0..N {
            // ── find pivot in column k at or below diagonal ──
            let mut max_val = unsafe { lu[k].get_unchecked(k).abs() };
            let mut max_row = k;
            for i in k + 1..N {
                let v = unsafe { lu[i].get_unchecked(k).abs() };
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
            let pivot = lu[k][k];
            if pivot == 0.0 {
                // Singular or numerically zero — leave column as-is.
                // Callers should check for zero diagonal in U if needed.
                continue;
            }
            let inv_pivot = 1.0 / pivot;
            for i in k + 1..N {
                lu[i][k] *= inv_pivot;
            }

            // ── rank-1 update of trailing submatrix ──
            // Split borrows so the borrow checker is happy.
            let (upper, lower) = lu.data.split_at_mut(k + 1);
            let pivot_row = unsafe { upper.get_unchecked(k) };

            for row in lower[..N - k - 1].iter_mut() {
                let factor = unsafe { *row.get_unchecked(k) };

                row[k + 1..N].iter_mut()
                    .zip(&pivot_row[k + 1..N])
                    .for_each(|(dst, src)| *dst -= factor * *src);
            }
        }

        LUMatrix { lu, perm }
    }

    /// Solve A·x = b.
    ///
    /// Does NOT re-factor. Call `factor()` or `factor_in_place` once per matrix change, then
    /// call `solve()` for each RHS (e.g. each audio sample if the matrix
    /// is constant, or after each Newton step if it changes).
    #[inline(always)]
    pub fn solve(&self, residual: &VecF64<N>) -> VecF64<N> {
        let mut x = VecF64::ZERO;

        // ── apply row permutation to RHS ──
        x.iter_mut().zip(self.perm.iter()).for_each(|(dst, i)| *dst = residual[*i]);

        // ── forward substitution: solve L·y = b ──
        // L is unit lower triangular; diagonal is implicitly 1, no division.
        for i in 0..N {
            let row_i = &self.lu[i];
            for j in 0..i {
                x[i] -= row_i[j] * x[j];
            }
        }

        // ── back substitution: solve U·x = y ──
        for i in (0..N).rev() {
            let row_i = &self.lu[i];
            for j in i + 1..N {
                x[i] -= row_i[j] * x[j];
            }
            unsafe { x[i] /= row_i.get_unchecked(i) }
        }

        x
    }

    /// Solve in-place: overwrites `b` with the solution.
    /// Avoids one copy vs `solve()` — useful in tight audio loops.
    #[inline(always)]
    pub fn solve_in_place(&self, residual: &VecF64<N>, b: &mut VecF64<N>) {
        // permute
        let mut tmp = VecF64::<N>::ZERO;
        tmp.iter_mut().zip(self.perm.iter()).for_each(|(dst, i)| *dst = residual[*i]);
        // for i in 0..N { tmp[i] = residual[self.perm[i]] }

        // forward
        for i in 0..N {
            let mut sum = tmp[i];
            // let row_i = &self.lu[i];
            sum -= self.lu[i].iter().zip(b.iter()).map(|(luval, bval)| luval * bval).sum::<f64>();
            // for j in 0..i {
            //     unsafe { sum -= row_i.get_unchecked(j) * b[j] }
            //     // unsafe { tmp[i] -= row_i.get_unchecked(j) * tmp[j] }
            // }
            b[i] = sum
        }

        // back
        for i in (0..N).rev() {
            let mut sum = b[i];
            let row_i = &self.lu[i];
            sum -= row_i.iter().zip(b.iter()).map(|(luval, bval)| luval * bval).sum::<f64>();
            // for j in i + 1..N {
            //     unsafe { sum -= row_i.get_unchecked(j) * b[j] }
            //     // unsafe { tmp[i] -= row_i.get_unchecked(j) * tmp[j] }
            // }
            unsafe { b[i] = sum / *row_i.get_unchecked(i) }
        }

        // *b = tmp;
    }

    /// Returns true if the factored U has a zero (or near-zero) diagonal,
    /// indicating a singular or poorly conditioned matrix.
    #[inline(always)]
    pub fn is_singular(&self, tol: f64) -> bool {
        for i in 0..N {
            unsafe {
                if self.lu[i].get_unchecked(i).abs() <= tol {
                    return true;
                }
            }
        }
        false
    }
}

impl<const N: usize> std::ops::Index<usize> for Matrix<N> {
    type Output = [f64];

    #[inline(always)]
    fn index(&self, index: usize) -> &Self::Output {
        unsafe {
            self.data.get_unchecked(index)
        }
    }
}

impl<const N: usize> std::ops::IndexMut<usize> for Matrix<N> {
    #[inline(always)]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        unsafe {
            self.data.get_unchecked_mut(index)
        }
    }
}

impl<const N: usize> core::ops::Mul for Matrix<N> {
    type Output = Self;

    #[inline(always)]
    fn mul(self, rhs: Self) -> Self {
        let mut output = Self::ZERO;
        for i in 0..N {
            let dst_i = &mut output[i];
            let row_i = &self[i];
            for k in 0..N {
                let aik = unsafe { *row_i.get_unchecked(k) };
                dst_i.iter_mut().zip(&rhs[k])
                    .for_each(|(dst, rk_e)| *dst += aik * *rk_e);
            }
        }
        output
    }
}

impl<const N: usize> core::ops::Mul<VecF64<N>> for Matrix<N> {
    type Output = VecF64<N>;

    #[inline(always)]
    fn mul(self, rhs: VecF64<N>) -> Self::Output {
        let mut out = crate::vecf64!();
        out.iter_mut().zip(self.iter()).for_each(|(dst, a)| {
            *dst = a.iter().zip(rhs.iter())
                .map(|(e_a, e_rhs)| *e_a * *e_rhs)
                .sum();
        });
        out
    }
}

impl<const N: usize> core::ops::Mul<&VecF64<N>> for Matrix<N> {
    type Output = VecF64<N>;

    #[inline(always)]
    fn mul(self, rhs: &VecF64<N>) -> Self::Output {
        let mut out = crate::vecf64!();
        out.iter_mut().zip(self.iter()).for_each(|(dst, a)| {
            *dst = a.iter().zip(rhs.iter())
                .map(|(aa, b)| *aa * *b)
                .sum();
        });
        out
    }
}

impl<const N: usize> PartialEq for Matrix<N> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.iter().zip(other.iter()).all(|(arr_i, arr_j)| {
            arr_i == arr_j
        })
    }
}

impl<const N: usize> std::fmt::Debug for Matrix<N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut max_width = 1usize;
        for i in 0..N {
            for j in 0..N {
                let v = unsafe { self.data.get_unchecked(i).get_unchecked(j) };
                let digits = if *v == 0.0 {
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

        writeln!(f, "Matrix<{N}x{N}>")?;
        for i in 0..N {
            let mut row = String::with_capacity(2 + N * col_width + 4);
            row.push('│');
            for j in 0..N {
                let val = unsafe { self.data.get_unchecked(i).get_unchecked(j) };
                let sub = if val.is_sign_negative() { 1 } else { 0 };
                use std::fmt::Write;
                write!(row, " {:>width$.2}", val, width = col_width - sub).ok();
            }
            row.push_str("  │\n");
            f.write_str(&row)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod matrix_test {
    use super::*;
    use crate::{mat, vecf64};

    #[test]
    fn matmul() {
        let m = mat!(3 =>
            1, 1, 1,
            2, 2, 2,
            3, 3, 3,
        );
        let v = vecf64!(3 => 2, 2, 2);
        let mul = m * v;
        let exp = vecf64!(3 => 6, 12, 18);
        assert_eq!(mul, exp);
        println!("{m:?}");
    }
}
