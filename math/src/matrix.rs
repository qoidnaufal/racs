use core::arch::aarch64::*;
use crate::vector::{VecF, VecU};

/// A square Matrix (NxN), stored in a flat array of LEN
/// where LEN = N*N
///
/// # Examples
/// 
/// ```ignore
/// const N: usize = 7;
/// const LEN: usize = N * N;
/// type Mat7x7 = Matrix<N, LEN>;
///
/// let mut g = Mat7x7::ZERO;
/// assert_eq!(g.data.len(), LEN);
/// g.rows().for_each(|row| assert_eq!(row.len(), N));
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
        m
    }

    #[inline(always)]
    pub fn get(&self, r: usize, c: usize) -> f64 {
        self.data[r * N + c]
    }

    #[inline(always)]
    pub fn get_mut(&mut self, r: usize, c: usize) -> &mut f64 {
        &mut self.data[r * N + c]
    }

    #[inline(always)]
    pub fn add(&mut self, r: usize, c: usize, val: f64) {
        self.data[r * N + c] += val
    }

    #[inline(always)]
    pub fn sub(&mut self, r: usize, c: usize, val: f64) {
        self.data[r * N + c] -= val
    }

    #[inline(always)]
    pub fn row_slice(&self, r: usize) -> &[f64] {
        &self.data[r * N..r * N + N]
    }

    #[inline(always)]
    pub fn row_slice_mut(&mut self, r: usize) -> &mut [f64] {
        &mut self.data[r * N..r * N + N]
    }

    #[inline(always)]
    pub fn split_at_mut(&mut self, mid: usize) -> (&mut [f64], &mut [f64]) {
        unsafe {
            self.data.split_at_mut_unchecked(mid)
        }
    }

    #[inline(always)]
    pub fn rows(&self) -> core::slice::ChunksExact<'_, f64> {
        self.data.chunks_exact(N)
    }

    #[inline(always)]
    pub fn rows_mut(&mut self) -> core::slice::ChunksExactMut<'_, f64> {
        self.data.chunks_exact_mut(N)
    }

    #[inline(always)]
    pub fn iter(&self) -> core::slice::Iter<'_, f64> {
        self.data.iter()
    }
}

// --- LU Matrix ---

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
    #[cfg(target_feature = "neon")]
    pub fn decompose(&mut self, src: &Matrix<N, LEN>) -> bool {
        self.lu.data.copy_from_slice(&src.data);
        self.perm.data = core::array::from_fn(|i| i);

        for i in 0..N {
            let i_offset = i * N;

            // --- Find pivot ---

            let mut max_val = self.lu[i_offset + i].abs();
            let mut max_row = i;

            for j in i + 1..N {
                let v = self.lu[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false; }

            // --- Swap Rows ---

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.lu[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.lu[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            // --- Compute multipliers and eliminate ---

            let pivot = self.lu[i_offset + i].recip();

            for j in i + 1..N {
                let (upper, lower) = self.lu.split_at_mut(j * N);
                let row_j = &mut lower[..N];
                let row_i = &upper[i_offset..i_offset + N];
            
                let factor = row_j[i] * pivot;
                row_j[i] = factor;

                let v_factor = unsafe { vdupq_n_f64(-factor) };
                let rj = &mut row_j[i + 1..N];
                let ri = &row_i[i + 1..N];
                let len = rj.len();
                let mut k = 0;

                while k + 4 <= len {
                    unsafe {
                        let rjp = rj.as_mut_ptr().add(k);
                        let rip = ri.as_ptr().add(k);
                        let rjv = vld1q_f64_x2(rjp);
                        let riv = vld1q_f64_x2(rip);
                        vst1q_f64_x2(rjp, float64x2x2_t(
                            vfmaq_f64(rjv.0, v_factor, riv.0),
                            vfmaq_f64(rjv.1, v_factor, riv.1)
                        ));
                    }

                    k += 4;
                }

                while k < len {
                    rj[k] -= factor * ri[k];
                    k += 1;
                }
            }
        }
        true
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    pub fn decompose(&mut self, src: &Matrix<N, LEN>) -> bool {
        self.lu.data.copy_from_slice(&src.data);
        self.perm.data = core::array::from_fn(|i| i);

        for i in 0..N {
            let i_offset = i * N;

            // --- Find pivot ---

            let mut max_val = self.lu[i_offset + i].abs();
            let mut max_row = i;

            for j in i + 1..N {
                let v = self.lu[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false; }

            // --- Swap Rows ---

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.lu[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.lu[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            // --- Compute multipliers and eliminate ---

            let pivot = self.lu[i_offset + i].recip();

            for j in i + 1..N {
                let (upper, lower) = self.lu.split_at_mut(j * N);
                let row_j = &mut lower[..N];
                let row_i = &upper[i_offset..i_offset + N];
            
                let factor = row_j[i] * pivot;
                row_j[i] = factor;

                for k in i + 1..N {
                    row_j[k] -= factor * row_i[k]
                }
            }
        }
        true
    }

    #[inline(always)]
    pub fn solve(&self, residual: &VecF<N>) -> VecF<N> {
        let mut x = VecF::ZERO;

        // --- Apply permutation ---
        // for i in 0..N {
        //     x[i] = residual[self.perm[i]];
        // }

        // --- Forward substitution: L ---
        for i in 0..N {
            let offset = i * N;
            let row = &self.lu[offset..i * N + N];
            let mut acc = residual[self.perm[i]];
            for j in 0..i {
                acc -= row[j] * x[j];
            }
            x[i] = acc;
        }

        // --- Back substitution: U ---
        for i in (0..N).rev() {
            let row_offset = i * N;
            let mut acc = x[i];
            for j in i + 1..N {
                acc -= self.lu[row_offset + j] * x[j];
            }
            x[i] = acc * self.lu[row_offset + i].recip();
        }

        x
    }
}

impl<const N: usize, const LEN: usize> core::ops::Index<usize> for Matrix<N, LEN> {
    type Output = f64;

    #[inline(always)]
    fn index(&self, index: usize) -> &Self::Output {
        unsafe {
            self.data.get_unchecked(index)
        }
    }
}

impl<const N: usize, const LEN: usize> core::ops::IndexMut<usize> for Matrix<N, LEN> {
    #[inline(always)]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        unsafe {
            self.data.get_unchecked_mut(index)
        }
    }
}

impl<const N: usize, const LEN: usize> core::ops::Index<core::ops::Range<usize>> for Matrix<N, LEN> {
    type Output = [f64];

    #[inline(always)]
    fn index(&self, index: core::ops::Range<usize>) -> &Self::Output {
        unsafe {
            self.data.get_unchecked(index)
        }
    }
}

impl<const N: usize, const LEN: usize> core::ops::IndexMut<core::ops::Range<usize>> for Matrix<N, LEN> {
    #[inline(always)]
    fn index_mut(&mut self, index: core::ops::Range<usize>) -> &mut Self::Output {
        unsafe {
            self.data.get_unchecked_mut(index)
        }
    }
}

impl<'a, const N: usize, const LEN: usize> IntoIterator for &'a Matrix<N, LEN> {
    type Item = &'a [f64];
    type IntoIter = core::slice::ChunksExact<'a, f64>;

    fn into_iter(self) -> Self::IntoIter {
        self.rows()
    }
}

impl<'a, const N: usize, const LEN: usize> IntoIterator for &'a mut Matrix<N, LEN> {
    type Item = &'a mut [f64];
    type IntoIter = core::slice::ChunksExactMut<'a, f64>;

    fn into_iter(self) -> Self::IntoIter {
        self.rows_mut()
    }
}

impl<const N: usize, const LEN: usize> core::ops::Mul<VecF<N>> for Matrix<N, LEN> {
    type Output = VecF<N>;

    #[inline(always)]
    fn mul(self, rhs: VecF<N>) -> Self::Output {
        let mut out = VecF::ZERO;
        if std::arch::is_aarch64_feature_detected!("neon") {
            self.rows().zip(&mut out)
                .for_each(|(row, dst)| unsafe {
                    let mut r_chunk = row.chunks_exact(4);
                    let mut v_chunk = rhs.chunks_exact(4);

                    let dot = r_chunk.by_ref().zip(v_chunk.by_ref()).map(|(r, v)| {
                        let r02 = vld1q_f64(r[0..2].as_ptr());
                        let r24 = vld1q_f64(r[2..4].as_ptr());

                        let v02 = vld1q_f64(v[0..2].as_ptr());
                        let v24 = vld1q_f64(v[2..4].as_ptr());

                        let mut dot = vmulq_f64(r02, v02);
                        dot = vfmaq_f64(dot, r24, v24);
                        vaddvq_f64(dot)
                    })
                    .sum::<f64>();

                    let rem = r_chunk.remainder().iter()
                        .zip(v_chunk.remainder())
                        .map(|(r, v)| r * v).sum::<f64>();

                    *dst = dot + rem;
                });
        } else {
            self.rows().zip(&mut out).for_each(|(row, dst)| {
                row.iter().zip(&rhs).for_each(|(a, b)| *dst += a * b);
            });
        }
        out
    }
}

impl<const N: usize, const LEN: usize> core::ops::Mul<&VecF<N>> for Matrix<N, LEN> {
    type Output = VecF<N>;

    #[inline(always)]
    fn mul(self, rhs: &VecF<N>) -> Self::Output {
        let mut out = VecF::ZERO;
        if std::arch::is_aarch64_feature_detected!("neon") {
            self.rows().zip(&mut out)
                .for_each(|(row, dst)| unsafe {
                    let mut r_chunk = row.chunks_exact(4);
                    let mut v_chunk = rhs.chunks_exact(4);

                    let dot = r_chunk.by_ref().zip(v_chunk.by_ref()).map(|(r, v)| {
                        let r02 = vld1q_f64(r[0..2].as_ptr());
                        let r24 = vld1q_f64(r[2..4].as_ptr());

                        let v02 = vld1q_f64(v[0..2].as_ptr());
                        let v24 = vld1q_f64(v[2..4].as_ptr());

                        let mut dot = vmulq_f64(r02, v02);
                        dot = vfmaq_f64(dot, r24, v24);
                        vaddvq_f64(dot)
                    })
                    .sum::<f64>();

                    let rem = r_chunk.remainder().iter()
                        .zip(v_chunk.remainder())
                        .map(|(r, v)| r * v).sum::<f64>();

                    *dst = dot + rem;
                });
        } else {
            self.rows().zip(&mut out).for_each(|(row, dst)| {
                row.iter().zip(rhs).for_each(|(a, b)| *dst += a * b);
            });
        }
        out
    }
}

impl<const N: usize, const LEN: usize> PartialEq for Matrix<N, LEN> {
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        self.rows().zip(other).all(|(a, b)| a == b)
    }
}

impl<const N: usize, const LEN: usize> std::fmt::Debug for Matrix<N, LEN> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut max_width = 1usize;
        for i in 0..N {
            for j in 0..N {
                let v = self[i * N + j];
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

        writeln!(f, "Matrix<{N}x{N}>")?;
        for i in 0..N {
            let mut row = String::with_capacity(2 + N * col_width + 4);
            row.push('│');
            for j in 0..N {
                let val = self[i * N + j];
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
    use crate::{mat, vecf};

    #[test]
    fn matmul() {
        let m = mat!(4 =>
            1, 1, 1, 1,
            2, 2, 2, 2,
            3, 3, 3, 3,
            4, 4, 4, 4,
        );
        let v = vecf!(4 => 2, 2, 2, 2);
        let mul = m * v;
        let exp = vecf!(4 => 8, 16, 24, 32);
        assert_eq!(mul, exp);
        println!("{m:?}");
    }
}
