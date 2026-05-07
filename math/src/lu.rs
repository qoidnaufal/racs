use core::arch::aarch64::*;
use crate::matrix::Matrix;
use crate::vector::{VecF, VecU};

// =============================================================================
// LU decomposition
// =============================================================================

pub struct LUMatrix<const LEN: usize, const ROW: usize, const COL: usize = ROW> {
    /// a row major ROW x COL matrix stored in flat array of LEN (ROW * COL) elements
    pub matrix: Matrix<LEN, ROW, COL>,
    pub perm: VecU<ROW>,
}

impl<const LEN: usize, const ROW: usize, const COL: usize> core::ops::Index<usize>
for LUMatrix<LEN, ROW, COL> {
    type Output = f64;

    #[inline]
    fn index(&self, index: usize) -> &Self::Output {
        self.matrix.index(index)
    }
}

impl<const LEN: usize, const ROW: usize, const COL: usize> core::ops::IndexMut<usize>
for LUMatrix<LEN, ROW, COL> {
    #[inline]
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        self.matrix.index_mut(index)
    }
}

impl<const LEN: usize, const ROW: usize, const COL: usize> LUMatrix<LEN, ROW, COL> {
    pub const INIT: Self = Self {
        matrix: Matrix::ZERO,
        perm: VecU::SEQUENTIAL,
    };

    #[inline(always)]
    pub fn update_start(&mut self, other: &Self, end: usize) {
        let row_end = end * COL;
        unsafe {
            core::ptr::copy_nonoverlapping(
                other.matrix.data.get_unchecked(..row_end).as_ptr(),
                self.matrix.data.get_unchecked_mut(..row_end).as_mut_ptr(),
                row_end
            );
            core::ptr::copy_nonoverlapping(
                other.perm.data.get_unchecked(..end).as_ptr(),
                self.perm.data.get_unchecked_mut(..end).as_mut_ptr(),
                end
            );
        }
    }

    #[inline(always)]
    pub fn update_end(&mut self, other: &Self, start: usize) {
        let row_start = start * COL;
        unsafe {
            core::ptr::copy_nonoverlapping(
                other.matrix.data.get_unchecked(row_start..LEN).as_ptr(),
                self.matrix.data.get_unchecked_mut(row_start..LEN).as_mut_ptr(),
                LEN - row_start
            );
            core::ptr::copy_nonoverlapping(
                other.perm.data.get_unchecked(start..COL).as_ptr(),
                self.perm.data.get_unchecked_mut(start..COL).as_mut_ptr(),
                COL - start
            );
        }
    }

    #[inline(always)]
    pub fn reset(&mut self) {
        self.matrix = crate::mat!()
    }
}

// =============================================================================
// All shapes impl
// =============================================================================

impl<const LEN: usize, const ROW: usize, const COL: usize> LUMatrix<LEN, ROW, COL> {
    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn factorize_generic_from(&mut self, src: &Matrix<LEN, ROW, COL>) -> bool {
        self.matrix = *src;
        self.perm = VecU::SEQUENTIAL;

        let n = ROW.min(COL);

        for i in 0..n {
            let i_offset = i * COL;

            // --- Find pivot in column i, rows i..ROW ---
            let mut max_val = self.matrix[i_offset + i].abs();
            let mut max_row = i;
            for j in i + 1..ROW {
                let v = self.matrix[j * COL + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false }

            // --- Swap rows ---
            if max_row != i {
                let row_i_start = i_offset;
                let row_m_start = max_row * COL;
                let ptr_i = self.matrix[row_i_start..row_i_start + COL].as_mut_ptr();
                let ptr_m = self.matrix[row_m_start..row_m_start + COL].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(ptr_i, ptr_m, COL) }
                self.perm.swap(max_row, i);
            }

            // --- Compute multipliers and eliminate ---
            let pivot = self.matrix[i_offset + i].recip();

            for j in i + 1..ROW {
                let (upper, lower) = self.matrix.split_at_mut(j * COL);
                let row_j = &mut lower[..COL];
                let row_i = &upper[i_offset..i_offset + COL];

                let factor = row_j[i] * pivot;
                row_j[i] = factor;

                let v_factor = unsafe { vdupq_n_f64(-factor) };
                let rj = &mut row_j[i + 1..COL];
                let ri = &row_i[i + 1..COL];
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
                            vfmaq_f64(rjv.1, v_factor, riv.1),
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
    pub fn factorize_generic_from(&mut self, src: &Matrix<LEN, ROW, COL>) -> bool {
        self.matrix = *src;
        self.perm = VecU::SEQUENTIAL;

        let k = ROW.min(COL);

        for i in 0..k {
            let i_offset = i * COL;

            // --- Find pivot ---
            let mut max_val = self.matrix[i_offset + i].abs();
            let mut max_row = i;
            for j in i + 1..ROW {
                let v = self.matrix[j * COL + i].abs();
                if v > max_val { max_val = v; max_row = j; }
            }

            if max_val < 1e-12 { return false }

            // --- Swap rows ---
            if max_row != i {
                let row_i_start = i_offset;
                let row_m_start = max_row * COL;
                let ptr_i = self.matrix[row_i_start..row_i_start + COL].as_mut_ptr();
                let ptr_m = self.matrix[row_m_start..row_m_start + COL].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(ptr_i, ptr_m, COL) }
                self.perm.swap(max_row, i);
            }

            // --- Eliminate ---
            let pivot = self.matrix[i_offset + i].recip();

            for j in i + 1..ROW {
                let (upper, lower) = self.matrix.split_at_mut(j * COL);
                let row_j = &mut lower[..COL];
                let row_i = &upper[i_offset..i_offset + COL];

                let factor = row_j[i] * pivot;
                row_j[i] = factor;

                for kk in i + 1..COL {
                    row_j[kk] -= factor * row_i[kk];
                }
            }
        }

        true
    }

    #[inline(always)]
    pub fn solve_generic(&self, b: &VecF<ROW>) -> (VecF<COL>, f64) {
        let k = ROW.min(COL);

        let mut z: VecF<COL> = crate::vecf!();

        for i in 0..k {
            let i_offset = i * COL;
            let mut acc = b[self.perm[i]];
            for j in 0..i {
                acc -= self.matrix[i_offset + j] * z[j];
            }
            z[i] = acc;
        }

        let mut residual_sq: f64 = 0.0;
        for i in k..ROW {
            let i_offset = i * COL;
            let mut acc = b[self.perm[i]];
            for j in 0..k {
                acc -= self.matrix[i_offset + j] * z[j];
            }
            residual_sq += acc * acc;
        }

        let mut x = VecF::<COL>::ZERO;

        for i in (0..k).rev() {
            let i_offset = i * COL;
            let mut acc = z[i];
            for j in i + 1..k {
                acc -= self.matrix[i_offset + j] * x[j];
            }
            x[i] = acc * self.matrix[i_offset + i].recip();
        }

        (x, residual_sq.sqrt())
    }
}

impl<const LEN: usize, const N: usize> LUMatrix<LEN, N> {
    #[inline(always)]
    pub fn initialize(&mut self, src: &Matrix<LEN, N>) {
        self.matrix = *src;
        self.perm = VecU::SEQUENTIAL;
    }
}

// =============================================================================
// Square only: Neon
// =============================================================================

#[cfg(target_feature = "neon")]
impl<const LEN: usize, const N: usize> LUMatrix<LEN, N> {
    #[inline(always)]
    pub fn factorize(&mut self) -> bool {
        self.perm = VecU::SEQUENTIAL;

        for i in 0..N {
            let i_offset = i * N;

            // =================================================================
            // Find pivot
            // =================================================================

            let mut max_val = self.matrix[i_offset + i].abs();
            let mut max_row = i;

            for j in i + 1..N {
                let v = self.matrix[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false; }

            // =================================================================
            // Swap rows
            // =================================================================

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.matrix[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.matrix[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            // =================================================================
            // get multipliers & eliminate
            // =================================================================

            let pivot = self.matrix[i_offset + i].recip();

            for j in i + 1..N {
                let (left, right) = self.matrix.split_at_mut(j * N);
                let lower = &mut right[..N];
                let upper = &left[i_offset..i_offset + N];
        
                let factor = lower[i] * pivot;
                lower[i] = factor;

                let factor_v = unsafe { vdupq_n_f64(-factor) };
                let rlo = &mut lower[i + 1..N];
                let rup = &upper[i + 1..N];

                let len = rlo.len();
                let mut k = 0;

                while k + 4 <= len {
                    unsafe {
                        let rlo_p = rlo.as_mut_ptr().add(k);
                        let rup_p = rup.as_ptr().add(k);
                        let rlo_v = vld1q_f64_x2(rlo_p);
                        let rup_v = vld1q_f64_x2(rup_p);
                        vst1q_f64_x2(rlo_p, float64x2x2_t(
                            vfmaq_f64(rlo_v.0, factor_v, rup_v.0),
                            vfmaq_f64(rlo_v.1, factor_v, rup_v.1)
                        ));
                    }

                    k += 4;
                }

                while k < len {
                    rlo[k] -= factor * rup[k];
                    k += 1;
                }
            }
        }
        true
    }

    #[inline(always)]
    pub fn factorize_from(&mut self, src: &Matrix<LEN, N>) -> bool {
        self.perm = VecU::SEQUENTIAL;
        self.matrix = *src;

        for i in 0..N {
            let i_offset = i * N;

            // =================================================================
            // Find pivot
            // =================================================================

            let mut max_val = self.matrix[i_offset + i].abs();
            let mut max_row = i;

            for j in i + 1..N {
                let v = self.matrix[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false; }

            // =================================================================
            // Swap rows
            // =================================================================

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.matrix[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.matrix[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            // =================================================================
            // get multipliers & eliminate
            // =================================================================

            let pivot = self.matrix[i_offset + i].recip();

            for j in i + 1..N {
                let (left, right) = self.matrix.split_at_mut(j * N);
                let lower = &mut right[..N];
                let upper = &left[i_offset..i_offset + N];
        
                let factor = lower[i] * pivot;
                lower[i] = factor;

                let factor_v = unsafe { vdupq_n_f64(-factor) };
                let rlo = &mut lower[i + 1..N];
                let rup = &upper[i + 1..N];

                let len = rlo.len();
                let mut k = 0;

                while k + 4 <= len {
                    unsafe {
                        let rlo_p = rlo.as_mut_ptr().add(k);
                        let rup_p = rup.as_ptr().add(k);
                        let rlo_v = vld1q_f64_x2(rlo_p);
                        let rup_v = vld1q_f64_x2(rup_p);
                        vst1q_f64_x2(rlo_p, float64x2x2_t(
                            vfmaq_f64(rlo_v.0, factor_v, rup_v.0),
                            vfmaq_f64(rlo_v.1, factor_v, rup_v.1)
                        ));
                    }

                    k += 4;
                }

                while k < len {
                    rlo[k] -= factor * rup[k];
                    k += 1;
                }
            }
        }
        true
    }

    #[inline(always)]
    pub fn factorize_partial(&mut self, stop: usize) -> bool {
        self.perm = VecU::SEQUENTIAL;

        for i in 0..stop {
            let i_offset = i * N;

            let mut max_val = self.matrix[i_offset + i].abs();
            let mut max_row = i;

            for j in i + 1..stop {
                let v = self.matrix[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false }

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.matrix[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.matrix[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            let pivot = self.matrix[i_offset + i].recip();

            for j in i + 1..N {
                let (left, right) = self.matrix.split_at_mut(j * N);
                let lower = &mut right[..N];
                let upper = &left[i_offset..i_offset + N];
        
                let factor = lower[i] * pivot;
                lower[i] = factor;

                let factor_v = unsafe { vdupq_n_f64(-factor) };
                let rlo = &mut lower[i + 1..N];
                let rup = &upper[i + 1..N];

                let len = rlo.len();
                let mut k = 0;

                while k + 4 <= len {
                    unsafe {
                        let rlo_p = rlo.as_mut_ptr().add(k);
                        let rup_p = rup.as_ptr().add(k);
                        let rlo_v = vld1q_f64_x2(rlo_p);
                        let rup_v = vld1q_f64_x2(rup_p);
                        vst1q_f64_x2(rlo_p, float64x2x2_t(
                            vfmaq_f64(rlo_v.0, factor_v, rup_v.0),
                            vfmaq_f64(rlo_v.1, factor_v, rup_v.1)
                        ));
                    }

                    k += 4;
                }

                while k < len {
                    rlo[k] -= factor * rup[k];
                    k += 1;
                }
            }
        }

        true
    }

    #[inline(always)]
    pub fn factorize_partial_from(&mut self, src: &Matrix<LEN, N>, stop: usize) -> bool {
        self.matrix = *src;
        self.perm = VecU::SEQUENTIAL;

        for i in 0..stop {
            let i_offset = i * N;

            let mut max_val = self.matrix[i_offset + i].abs();
            let mut max_row = i;

            for j in i + 1..stop {
                let v = self.matrix[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false }

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.matrix[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.matrix[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            let pivot = self.matrix[i_offset + i].recip();

            for j in i + 1..N {
                let (left, right) = self.matrix.split_at_mut(j * N);
                let lower = &mut right[..N];
                let upper = &left[i_offset..i_offset + N];
        
                let factor = lower[i] * pivot;
                lower[i] = factor;

                let factor_v = unsafe { vdupq_n_f64(-factor) };
                let rlo = &mut lower[i + 1..N];
                let rup = &upper[i + 1..N];

                let len = rlo.len();
                let mut k = 0;

                while k + 4 <= len {
                    unsafe {
                        let rlo_p = rlo.as_mut_ptr().add(k);
                        let rup_p = rup.as_ptr().add(k);
                        let rlo_v = vld1q_f64_x2(rlo_p);
                        let rup_v = vld1q_f64_x2(rup_p);
                        vst1q_f64_x2(rlo_p, float64x2x2_t(
                            vfmaq_f64(rlo_v.0, factor_v, rup_v.0),
                            vfmaq_f64(rlo_v.1, factor_v, rup_v.1)
                        ));
                    }

                    k += 4;
                }

                while k < len {
                    rlo[k] -= factor * rup[k];
                    k += 1;
                }
            }
        }

        true
    }

    #[inline(always)]
    pub fn factorize_remaining(&mut self, start: usize) -> bool {
        for i in start..N {
            let i_offset = i * N;

            let mut max_val = self.matrix[i_offset + i].abs();
            let mut max_row = i;

            for j in i + 1..N {
                let v = self.matrix[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false; }

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.matrix[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.matrix[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            let pivot = self.matrix[i_offset + i].recip();

            for j in i + 1..N {
                let (left, right) = self.matrix.split_at_mut(j * N);
                let lower = &mut right[..N];
                let upper = &left[i_offset..i_offset + N];
        
                let factor = lower[i] * pivot;
                lower[i] = factor;

                let factor_v = unsafe { vdupq_n_f64(-factor) };
                let rlo = &mut lower[i + 1..N];
                let rup = &upper[i + 1..N];

                let len = rlo.len();
                let mut k = 0;

                while k + 4 <= len {
                    unsafe {
                        let rlo_p = rlo.as_mut_ptr().add(k);
                        let rup_p = rup.as_ptr().add(k);
                        let rlo_v = vld1q_f64_x2(rlo_p);
                        let rup_v = vld1q_f64_x2(rup_p);
                        vst1q_f64_x2(rlo_p, float64x2x2_t(
                            vfmaq_f64(rlo_v.0, factor_v, rup_v.0),
                            vfmaq_f64(rlo_v.1, factor_v, rup_v.1)
                        ));
                    }

                    k += 4;
                }

                while k < len {
                    rlo[k] -= factor * rup[k];
                    k += 1;
                }
            }
        }

        true
    }

    #[inline(always)]
    pub fn solve(&self, residual: &VecF<N>) -> VecF<N> {
        let mut x = VecF::ZERO;

        for i in 0..N {
            let offset = i * N;
            let mut acc = residual[self.perm[i]];

            let mut j = 0;
            let mut acc_v = unsafe { vdupq_n_f64(0.0) };

            while j + 2 <= i {
                let lu_v = unsafe { vld1q_f64(self.matrix.data.as_ptr().add(offset + j)) };
                let x_v = unsafe { vld1q_f64(x.data.as_ptr().add(j)) };
                unsafe { acc_v = vfmsq_f64(acc_v, lu_v, x_v) }
                j += 2;
            }

            unsafe { acc += vaddvq_f64(acc_v) }

            if j < i {
                acc -= self.matrix[offset + j] * x[j];
            }

            x[i] = acc;
        }

        for i in (0..N).rev() {
            let offset = i * N;
            let mut acc = x[i];

            let mut j = i + 1;
            let mut acc_v = unsafe { vdupq_n_f64(0.0) };

            while j + 2 <= N {
                let lu_v = unsafe { vld1q_f64(self.matrix.data.as_ptr().add(offset + j)) };
                let x_v = unsafe { vld1q_f64(x.data.as_ptr().add(j)) };
                unsafe { acc_v = vfmsq_f64(acc_v, lu_v, x_v) }
                j += 2;
            }

            unsafe { acc += vaddvq_f64(acc_v) }

            if j < N {
                acc -= self.matrix[offset + j] * x[j];
            }

            x[i] = acc * self.matrix[offset + i].recip();
        }

        x
    }

    #[inline(always)]
    pub fn solve_for(&self, b: &VecF<N>, x: &mut VecF<N>) {
        for i in 0..N {
            let offset = i * N;
            let mut acc = b[self.perm[i]];

            let mut j = 0;
            let mut acc_v = unsafe { vdupq_n_f64(0.0) };

            while j + 2 <= i {
                let lu_v = unsafe { vld1q_f64(self.matrix.data.as_ptr().add(offset + j)) };
                let x_v = unsafe { vld1q_f64(x.data.as_ptr().add(j)) };
                unsafe { acc_v = vfmsq_f64(acc_v, lu_v, x_v) }
                j += 2;
            }

            unsafe { acc += vaddvq_f64(acc_v) }

            if j < i {
                acc -= self.matrix[offset + j] * x[j];
            }

            x[i] = acc;
        }

        for i in (0..N).rev() {
            let offset = i * N;
            let mut acc = x[i];

            let mut j = i + 1;
            let mut acc_v = unsafe { vdupq_n_f64(0.0) };

            while j + 2 <= N {
                let lu_v = unsafe { vld1q_f64(self.matrix.data.as_ptr().add(offset + j)) };
                let x_v = unsafe { vld1q_f64(x.data.as_ptr().add(j)) };
                unsafe { acc_v = vfmsq_f64(acc_v, lu_v, x_v) }
                j += 2;
            }

            unsafe { acc += vaddvq_f64(acc_v) }

            if j < N {
                acc -= self.matrix[offset + j] * x[j];
            }

            x[i] = acc * self.matrix[offset + i].recip();
        }
    }

    #[inline(always)]
    pub fn solve_in_place(&self, x: &mut VecF<N>) {
        let b = *x;

        for i in 0..N {
            let offset = i * N;
            let mut acc = b[self.perm[i]];

            let mut j = 0;
            let mut acc_v = unsafe { vdupq_n_f64(0.0) };

            while j + 2 <= i {
                let lu_v = unsafe { vld1q_f64(self.matrix.data.as_ptr().add(offset + j)) };
                let x_v = unsafe { vld1q_f64(x.data.as_ptr().add(j)) };
                unsafe { acc_v = vfmsq_f64(acc_v, lu_v, x_v) }
                j += 2;
            }

            unsafe { acc += vaddvq_f64(acc_v) }

            if j < i {
                acc -= self.matrix[offset + j] * x[j]
            }

            x[i] = acc;
        }

        for i in (0..N).rev() {
            let offset = i * N;
            let mut acc = x[i];

            let mut j = i + 1;
            let mut acc_v = unsafe { vdupq_n_f64(0.0) };

            while j + 2 <= N {
                let lu_v = unsafe { vld1q_f64(self.matrix.data.as_ptr().add(offset + j)) };
                let x_v = unsafe { vld1q_f64(x.data.as_ptr().add(j)) };
                unsafe { acc_v = vfmsq_f64(acc_v, lu_v, x_v) }
                j += 2;
            }

            unsafe { acc += vaddvq_f64(acc_v) }

            if j < N {
                acc -= self.matrix[offset + j] * x[j];
            }

            x[i] = acc * self.matrix[offset + i].recip();
        }
    }
}

// =============================================================================
// Square only: Non-Neon
// =============================================================================

#[cfg(not(target_feature = "neon"))]
impl<const LEN: usize, const N: usize> LUMatrix<LEN, N> {
    #[inline(always)]
    pub fn factorize(&mut self) -> bool {
        self.perm = VecU::SEQUENTIAL;

        for i in 0..N {
            let i_offset = i * N;

            // =================================================================
            // Find pivot
            // =================================================================

            let mut max_val = self.matrix[i_offset + i].abs();
            let mut max_row = i;

            for j in i + 1..N {
                let v = self.matrix[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false; }

            // =================================================================
            // Swap rows
            // =================================================================

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.matrix[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.matrix[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            // =================================================================
            // get multipliers & eliminate
            // =================================================================

            let pivot = self.matrix[i_offset + i].recip();

            for j in i + 1..N {
                let (left, right) = self.matrix.split_at_mut(j * N);
                let lower = &mut right[..N];
                let upper = &left[i_offset..i_offset + N];
            
                let factor = lower[i] * pivot;
                lower[i] = factor;

                for k in i + 1..N {
                    lower[k] -= factor * upper[k]
                }
            }
        }
        true
    }

    #[inline(always)]
    pub fn factorize_from(&mut self, src: &Matrix<LEN, N>) -> bool {
        self.matrix = *src;
        self.perm.data = core::array::from_fn(|i| i);

        for i in 0..N {
            let i_offset = i * N;

            // =================================================================
            // Find pivot
            // =================================================================

            let mut max_val = self.matrix[i_offset + i].abs();
            let mut max_row = i;

            for j in i + 1..N {
                let v = self.matrix[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false; }

            // =================================================================
            // Swap rows
            // =================================================================

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.matrix[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.matrix[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            // =================================================================
            // get multipliers & eliminate
            // =================================================================

            let pivot = self.matrix[i_offset + i].recip();

            for j in i + 1..N {
                let (left, right) = self.matrix.split_at_mut(j * N);
                let lower = &mut right[..N];
                let upper = &left[i_offset..i_offset + N];
            
                let factor = lower[i] * pivot;
                lower[i] = factor;

                for k in i + 1..N {
                    lower[k] -= factor * upper[k]
                }
            }
        }
        true
    }

    #[inline(always)]
    pub fn factorize_partial_from(&mut self, src: &Matrix<LEN, N>, stop: usize) -> bool {
        self.matrix = *src;
        self.perm = VecU::SEQUENTIAL;

        for i in 0..stop {
            let i_offset = i * N;

            let mut max_val = self.matrix[i_offset + i].abs();
            let mut max_row = i;

            for j in i + 1..stop {
                let v = self.matrix[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false }

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.matrix[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.matrix[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            let pivot = self.matrix[i_offset + i].recip();
            for j in i + 1..N {
                let factor = self.matrix[j * N + i] * pivot;
                self.matrix[j * N + i] = factor;
                for k in i + 1..N {
                    self.matrix[j * N + k] -= factor * self.matrix[i * N + k];
                }
            }
        }

        true
    }

    #[inline(always)]
    pub fn factorize_partial(&mut self, stop: usize) -> bool {
        self.perm = VecU::SEQUENTIAL;

        for i in 0..stop {
            let i_offset = i * N;

            let mut max_val = self.matrix[i_offset + i].abs();
            let mut max_row = i;

            for j in i + 1..stop {
                let v = self.matrix[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false }

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.matrix[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.matrix[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            let pivot = self.matrix[i_offset + i].recip();
            for j in i + 1..N {
                let factor = self.matrix[j * N + i] * pivot;
                self.matrix[j * N + i] = factor;
                for k in i + 1..N {
                    self.matrix[j * N + k] -= factor * self.matrix[i * N + k];
                }
            }
        }

        true
    }

    #[inline(always)]
    pub fn factorize_remaining(&mut self, start: usize) -> bool {
        for i in start..N {
            let i_offset = i * N;

            let mut max_val = self.matrix[i_offset + i].abs();
            let mut max_row = i;

            for j in i + 1..N {
                let v = self.matrix[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false; }

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.matrix[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.matrix[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            let pivot = self.matrix[i_offset + i].recip();
            for j in i + 1..N {
                let factor = self.matrix[j * N + i] * pivot;
                self.matrix[j * N + i] = factor;
                for k in i + 1..N {
                    self.matrix[j * N + k] -= factor * self.matrix[i * N + k];
                }
            }
        }

        true
    }

    #[inline(always)]
    pub fn solve(&self, residual: &VecF<N>) -> VecF<N> {
        let mut x = VecF::ZERO;

        // --- Forward substitution: L ---
        for i in 0..N {
            let offset = i * N;
            let mut acc = residual[self.perm[i]];
            for j in 0..i {
                acc -= self.matrix[offset + j] * x[j];
            }
            x[i] = acc;
        }

        // --- Back substitution: U ---
        for i in (0..N).rev() {
            let offset = i * N;
            let mut acc = x[i];
            for j in i + 1..N {
                acc -= self.matrix[offset + j] * x[j];
            }
            x[i] = acc * self.matrix[offset + i].recip();
        }

        x
    }

    #[inline(always)]
    pub fn solve_for(&self, b: &VecF<N>, x: &mut VecF<N>) {
        // --- Forward substitution: L ---
        for i in 0..N {
            let offset = i * N;
            let mut acc = residual[self.perm[i]];
            for j in 0..i {
                acc -= self.matrix[offset + j] * x[j];
            }
            x[i] = acc;
        }

        // --- Back substitution: U ---
        for i in (0..N).rev() {
            let offset = i * N;
            let mut acc = x[i];
            for j in i + 1..N {
                acc -= self.matrix[offset + j] * x[j];
            }
            x[i] = acc * self.matrix[offset + i].recip();
        }
    }

    #[inline(always)]
    pub fn solve_in_place(&self, x: &mut VecF<N>) {
        let b = *x;

        // Forward: L · y = P · b
        for i in 0..N {
            let offset = i * N;
            let mut acc = b[self.perm[i]];
            for j in 0..i {
                acc -= self.matrix[offset + j] * x[j];
            }
            x[i] = acc;
        }

        // Back: U · x = y
        for i in (0..N).rev() {
            let offset = i * N;
            let mut acc = x[i];
            for j in i + 1..N {
                acc -= self.matrix[offset + j] * x[j];
            }
            x[i] = acc * self.matrix[offset + i].recip();
        }
    }

    #[inline(always)]
    pub fn solve_mat(&self, b: &Matrix<LEN, N>) -> Matrix<LEN, N> {
        let mut x = Matrix::ZERO;

        for i in 0..N {
            let row_i  = i * N;
            let perm_i = self.perm[i] * N;
            for c in 0..N {
                x[row_i + c] = b[perm_i + c];
            }
            for j in 0..i {
                let l_ij  = self.matrix[row_i + j];
                let row_j = j * N;
                for c in 0..N {
                    x[row_i + c] -= l_ij * x[row_j + c];
                }
            }
        }

        for i in (0..N).rev() {
            let row_i = i * N;
            for j in i + 1..N {
                let u_ij  = self.matrix[row_i + j];
                let row_j = j * N;
                for c in 0..N {
                    x[row_i + c] -= u_ij * x[row_j + c];
                }
            }
            let u_ii_inv = self.matrix[row_i + i].recip();
            for c in 0..N {
                x[row_i + c] *= u_ii_inv;
            }
        }

        x
    }

    #[inline(always)]
    pub fn solve_mat_for(&self, b: &Matrix<LEN, N>, x: &mut Matrix<LEN, N>) -> Matrix<LEN, N> {
        for i in 0..N {
            let row_i  = i * N;
            let perm_i = self.perm[i] * N;
            for c in 0..N {
                x[row_i + c] = b[perm_i + c];
            }
            for j in 0..i {
                let l_ij  = self.matrix[row_i + j];
                let row_j = j * N;
                for c in 0..N {
                    x[row_i + c] -= l_ij * x[row_j + c];
                }
            }
        }

        for i in (0..N).rev() {
            let row_i = i * N;
            for j in i + 1..N {
                let u_ij  = self.matrix[row_i + j];
                let row_j = j * N;
                for c in 0..N {
                    x[row_i + c] -= u_ij * x[row_j + c];
                }
            }
            let u_ii_inv = self.matrix[row_i + i].recip();
            for c in 0..N {
                x[row_i + c] *= u_ii_inv;
            }
        }
    }
}
