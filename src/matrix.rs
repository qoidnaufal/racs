use crate::vector::{VecF64, VecU};

/// A square matrix of logical size N×N,
///
/// Alignment is 32 bytes (4 × f64) for cache friendliness.
///
/// # Examples
/// 
/// ```ignore
/// const N: usize = 7;
/// type Mat7x7 = Matrix<N>;
///
/// let mut g = Mat7x7::ZERO;
/// let b = vecf64!();
/// let lu = g.lu_factor();
/// let x  = lu.solve(&b);
/// ```
#[repr(align(32))]
#[derive(Clone, Copy)]
pub struct Matrix<const N: usize, const LEN: usize> {
    /// Row-major storage.
    pub data: [f64; LEN],
}

impl<const N: usize, const LEN: usize> Matrix<N, LEN> {
    pub const ZERO: Self = Self { data: [0f64; LEN] };

    #[inline(always)]
    pub fn from_flat(src: &[f64]) -> Self {
        debug_assert_eq!(src.len(), LEN, "from_flat: expected N*N elements");
        let mut m = Self::ZERO;
        m.data.copy_from_slice(src);
        // for i in 0..N {
        //     let dst = &mut m[i];
        //     for j in 0..N {
        //         dst[j] = src[i * N + j]
        //     }
        // }
        m
    }

    #[inline(always)]
    pub fn chunks(&self) -> core::slice::ChunksExact<'_, f64> {
        self.data.chunks_exact(N)
    }

    #[inline(always)]
    pub fn chunks_mut(&mut self) -> core::slice::ChunksExactMut<'_, f64> {
        self.data.chunks_exact_mut(N)
    }

    #[inline(always)]
    pub fn iter(&self) -> core::slice::Iter<'_, f64> {
        self.data.iter()
    }
}

/// Result of factoring a `PaddedMatrix`. Stores the combined L\U form
/// (L strictly lower, U upper including diagonal) together with the
/// row permutation applied during partial pivoting.
///
/// Solving is done directly from the combined storage without extracting
/// separate L and U matrices, saving two full matrix copies per factor step.
pub struct LUMatrix<const N: usize, const LEN: usize> {
    /// Combined Doolittle storage: upper triangle (incl. diagonal) = U,
    /// strict lower triangle = L multipliers (L diagonal is implicitly 1).
    pub lu: Matrix<N, LEN>,
    /// perm[i] = original row index now at row i.
    pub perm: VecU<N>,
}

impl<const N: usize, const LEN: usize> LUMatrix<N, LEN> {
    pub const INIT: Self = Self {
        lu: Matrix::ZERO,
        perm: VecU::ZERO,
    };

    #[inline(always)]
    pub fn decompose(&mut self, src: &Matrix<N, LEN>) -> bool {
        self.lu.data.copy_from_slice(&src.data);
        self.perm.data = core::array::from_fn(|i| i);

        for i in 0..N {
            // --- Find pivot ---
            let mut max_val = self.lu.data[i * N + i].abs();
            let mut max_row = i;

            for j in i + 1..N {
                let v = self.lu.data[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false; }

            // --- Swap Rows (Contiguous swap is very fast) ---
            if max_row != i {
                let (row_i_start, row_max_start) = (i * N, max_row * N);
                for k in 0..N {
                    self.lu.data.swap(row_i_start + k, row_max_start + k);
                }
                self.perm.data.swap(max_row, i);
            }

            // --- Compute multipliers and eliminate ---
            let pivot_idx = i * N + i;
            let pivot_recip = self.lu.data[pivot_idx].recip();
            let len = N - i - 1;

            for j in i + 1..N {
                let row_j_offset = j * N;
                let row_i_offset = i * N;
                let (upper, lower) = self.lu.data.split_at_mut(row_j_offset);
                let row_j = &mut lower[..N];
                let row_i = &upper[row_i_offset..row_i_offset + N];
            
                let factor = row_j[i] * pivot_recip;
                row_j[i] = factor;

                if factor == 0.0 { continue; }

                for k in 0..len {
                    row_j[k] -= factor * row_i[k]
                }
            }
        }
        true
    }

    #[inline(always)]
    pub fn solve(&self, residual: &VecF64<N>) -> VecF64<N> {
        let mut x = VecF64::ZERO;

        // --- Apply permutation ---
        for i in 0..N {
            x[i] = residual[self.perm[i]];
        }

        // --- Forward substitution: L ---
        for i in 0..N {
            let row_i = &self.lu[i];
            let mut acc = x[i];
            // Dot product of L's row and current x
            for j in 0..i {
                acc -= row_i[j] * x[j];
            }
            x[i] = acc;
        }

        // --- Back substitution: U ---
        for i in (0..N).rev() {
            let row_i = &self.lu[i];
            let mut acc = x[i];
            for j in i + 1..N {
                acc -= row_i[j] * x[j];
            }
            x[i] = acc * row_i[i].recip();
        }

        x
    }

    // #[inline(always)]
    // pub fn decompose(&mut self, src: &Matrix<N>) -> bool {
    //     self.lu = *src;
    //     self.perm.data = core::array::from_fn(|i| i);

    //     for i in 0..N {
    //         // ── find pivot in column k at or below diagonal ──
    //         // let mut max_val = unsafe { self.lu[i].get_unchecked(i).abs() };
    //         let mut max_val = self.lu[i][i].abs();
    //         let mut max_row = i;

    //         for j in i + 1..N {
    //             let v = self.lu[j][i].abs();
    //             if v > max_val {
    //                 max_val = v;
    //                 max_row = j;
    //             }
    //         }

    //         if max_val < 1e-12 { return false }
    //         if max_row != i {
    //             self.lu.data.swap(max_row, i);
    //             self.perm.swap(max_row, i);
    //         }

    //         // ── compute multipliers ──
    //         let pivot = self.lu[i][i].recip();
    //         let len = N - i - 1;

    //         for j in i + 1..N {
    //             let (upper, lower) = self.lu.data.split_at_mut(j);
    //             let row_j = unsafe { lower.get_unchecked_mut(0) };
    //             let row_i = unsafe { upper.get_unchecked(i) };

    //             let factor = row_j[i] * pivot;
    //             row_j[i] = factor;

    //             if factor == 0.0 { continue; }

    //             unsafe {
    //                 let a = row_j.data.as_mut_ptr().add(i + 1);
    //                 let b = row_i.data.as_ptr().add(i + 1);

    //                 for k in 0..len {
    //                     *a.add(k) -= factor * *b.add(k);
    //                 }
    //             }
    //         }
    //     }

    //     true
    // }

    // Solve A·x = b.
    //
    // Does NOT re-factor. Call `factor()` or `factor_in_place` once per matrix change, then
    // call `solve()` for each RHS (e.g. each audio sample if the matrix
    // is constant, or after each Newton step if it changes).
    // #[inline(always)]
    // pub fn solve(&self, residual: &VecF64<N>) -> VecF64<N> {
    //     // ── apply row permutation to x ──
    //     let mut x = unsafe {
    //         let mut data: [f64; N] = core::mem::zeroed();
    //         for i in 0..N {
    //             *data.get_unchecked_mut(i) = residual[*self.perm.data.get_unchecked(i)];
    //         }
    //         VecF64 { data }
    //     };

    //     // ── forward substitution: solve L·y = b ──
    //     for i in 0..N {
    //         let row_i = &self.lu[i];
    //         let mut acc = x[i];
    //         for j in 0..i {
    //             acc -= row_i[j] * x[j];
    //         }
    //         x[i] = acc;
    //     }

    //     // ── back substitution: solve U·x = y ──
    //     for i in (0..N).rev() {
    //         let row_i = &self.lu[i];
    //         let mut acc = x[i];
    //         for j in i + 1..N {
    //             acc -= row_i[j] * x[j];
    //         }
    //         x[i] = acc * row_i[i].recip();
    //     }

    //     x
    // }

    // /// Returns true if the factored U has a zero (or near-zero) diagonal,
    // /// indicating a singular or poorly conditioned matrix.
    // #[inline(always)]
    // pub fn is_singular(&self, tol: f64) -> bool {
    //     for i in 0..N {
    //         if self.lu[i][i].abs() <= tol {
    //             return true;
    //         }
    //     }
    //     false
    // }
}

impl<const N: usize, const LEN: usize> core::ops::Index<usize> for Matrix<N, LEN> {
    type Output = [f64];

    #[inline(always)]
    fn index(&self, index: usize) -> &Self::Output {
        unsafe {
            let start = index * N;
            self.data.get_unchecked(start..start + N)
        }
    }
}

impl<const N: usize, const LEN: usize> core::ops::IndexMut<usize> for Matrix<N, LEN> {
    #[inline(always)]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        unsafe {
            let start = index * N;
            self.data.get_unchecked_mut(start..start + N)
        }
    }
}

impl<'a, const N: usize, const LEN: usize> IntoIterator for &'a Matrix<N, LEN> {
    type Item = &'a [f64];
    type IntoIter = core::slice::ChunksExact<'a, f64>;

    fn into_iter(self) -> Self::IntoIter {
        self.chunks()
    }
}

impl<'a, const N: usize, const LEN: usize> IntoIterator for &'a mut Matrix<N, LEN> {
    type Item = &'a mut [f64];
    type IntoIter = core::slice::ChunksExactMut<'a, f64>;

    fn into_iter(self) -> Self::IntoIter {
        self.chunks_mut()
    }
}

impl<const N: usize, const LEN: usize> core::ops::Mul<VecF64<N>> for Matrix<N, LEN> {
    type Output = VecF64<N>;

    #[inline(always)]
    fn mul(self, rhs: VecF64<N>) -> Self::Output {
        let mut out = VecF64::ZERO;
        self.chunks().zip(&mut out)
            .for_each(|(row, dst)| {
                *dst = row.iter().zip(&rhs)
                    .fold(0.0, |acc, (&a, &b)| f64::mul_add(a, b, acc));
            });
        out
    }
}

impl<const N: usize, const LEN: usize> core::ops::Mul<&VecF64<N>> for Matrix<N, LEN> {
    type Output = VecF64<N>;

    #[inline(always)]
    fn mul(self, rhs: &VecF64<N>) -> Self::Output {
        let mut out = VecF64::ZERO;
        self.chunks().zip(&mut out)
            .for_each(|(row, dst)| {
                *dst = row.iter().zip(rhs)
                    .fold(0.0, |acc, (&a, &b)| f64::mul_add(a, b, acc));
            });
        out
    }
}

impl<const N: usize, const LEN: usize> PartialEq for Matrix<N, LEN> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.chunks().zip(other).all(|(a, b)| a == b)
    }
}

impl<const N: usize, const LEN: usize> std::fmt::Debug for Matrix<N, LEN> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.chunks().try_for_each(|row| {
            f.debug_list().entries(row).finish()
        })?;
        Ok(())
        // let mut max_width = 1usize;
        // for i in 0..N {
        //     for j in 0..N {
        //         let v = self[i][j];
        //         let digits = if v == 0.0 {
        //             1
        //         } else {
        //             v.abs().log10().floor() as usize + 1
        //         };
        //         if digits > max_width {
        //             max_width = digits;
        //         }
        //     }
        // }

        // let col_width = max_width + 4; // '.' + 2 decimals + sign + 1 gap

        // writeln!(f, "Matrix<{N}x{N}>")?;
        // for i in 0..N {
        //     let mut row = String::with_capacity(2 + N * col_width + 4);
        //     row.push('│');
        //     for j in 0..N {
        //         let val = self[i][j];
        //         let sub = if val.is_sign_negative() { 1 } else { 0 };
        //         use std::fmt::Write;
        //         write!(row, " {:>width$.2}", val, width = col_width - sub).ok();
        //     }
        //     row.push_str("  │\n");
        //     f.write_str(&row)?;
        // }

        // Ok(())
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
