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
                // let row_j = &mut lower[..COL];
                // let row_i = &upper[i_offset..i_offset + COL];

                let factor = lower[i] * pivot;
                lower[i] = factor;

                let factor_v = unsafe { vdupq_n_f64(-factor) };
                let l_ptr = unsafe { lower.get_unchecked_mut(i + 1..COL).as_mut_ptr() };
                let u_ptr = unsafe { upper.get_unchecked(i_offset + i + 1..i_offset + COL).as_ptr() };
                // let rj = &mut row_j[i + 1..COL];
                // let ri = &row_i[i + 1..COL];
                let len = COL - (i + 1);
                let mut k = 0;

                while k + 4 <= len {
                    unsafe {
                        // let rjp = rj.as_mut_ptr().add(k);
                        // let rip = ri.as_ptr().add(k);
                        let l_v = vld1q_f64_x2(l_ptr.add(k));
                        let u_v = vld1q_f64_x2(u_ptr.add(k));
                        vst1q_f64_x2(l_ptr.add(k), float64x2x2_t(
                            vfmaq_f64(l_v.0, factor_v, u_v.0),
                            vfmaq_f64(l_v.1, factor_v, u_v.1),
                        ));
                    }
                    k += 4;
                }
                while k < len {
                    unsafe {
                        *l_ptr.add(k) -= factor * *u_ptr.add(k);
                    }
                    // rj[k] -= factor * ri[k];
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
    #[cfg(target_feature = "neon")]
    pub fn solve_generic(&self, b: &VecF<ROW>) -> VecF<COL> {
        let k = ROW.min(COL);

        let mut z: VecF<COL> = crate::vecf!();

        for i in 0..k {
            let i_offset = i * COL;
            let mut acc = b[self.perm[i]];

            let mut j = 0;
            let mut acc_v = unsafe { vdupq_n_f64(0.0) };

            while j + 2 <= i {
                unsafe {
                    let lu_v = vld1q_f64(self.matrix.data.as_ptr().add(i_offset + j));
                    let x_v = vld1q_f64(z.data.as_ptr().add(j));
                    acc_v = vfmsq_f64(acc_v, lu_v, x_v);
                }
                j += 2;
            }
            unsafe { acc += vaddvq_f64(acc_v) }
            if j < i {
                acc -= self.matrix[i_offset + j] * z[j];
            }
            z[i] = acc;
        }

        let mut x = VecF::ZERO;

        for i in (0..k).rev() {
            let i_offset = i * COL;
            let mut acc = z[i];

            let mut j = i + 1;
            let mut acc_v = unsafe { vdupq_n_f64(0.0) };

            while j + 2 <= COL {
                unsafe {
                    let lu_v = vld1q_f64(self.matrix.data.as_ptr().add(i_offset + j));
                    let x_v = vld1q_f64(x.data.as_ptr().add(j));
                    acc_v = vfmsq_f64(acc_v, lu_v, x_v);
                }
                j += 2;
            }
            unsafe { acc += vaddvq_f64(acc_v) }
            if j < COL {
                acc -= self.matrix[i_offset + j] * x[j]
            }
            x[i] = acc * self.matrix[i_offset + i].recip();
        }

        x
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn solve_generic_for(&self, b: &VecF<ROW>, x: &mut VecF<COL>) {
        let k = ROW.min(COL);

        let mut z: VecF<COL> = crate::vecf!();

        for i in 0..k {
            let i_offset = i * COL;
            let mut acc = b[self.perm[i]];

            let mut j = 0;
            let mut acc_v = unsafe { vdupq_n_f64(0.0) };

            while j + 2 <= i {
                unsafe {
                    let lu_v = vld1q_f64(self.matrix.data.as_ptr().add(i_offset + j));
                    let x_v = vld1q_f64(z.data.as_ptr().add(j));
                    acc_v = vfmsq_f64(acc_v, lu_v, x_v);
                }
                j += 2;
            }
            unsafe { acc += vaddvq_f64(acc_v) }
            if j < i {
                acc -= self.matrix[i_offset + j] * z[j];
            }
            z[i] = acc;
        }

        for i in (0..k).rev() {
            let i_offset = i * COL;
            let mut acc = z[i];

            let mut j = i + 1;
            let mut acc_v = unsafe { vdupq_n_f64(0.0) };

            while j + 2 <= COL {
                unsafe {
                    let lu_v = vld1q_f64(self.matrix.data.as_ptr().add(i_offset + j));
                    let x_v = vld1q_f64(x.data.as_ptr().add(j));
                    acc_v = vfmsq_f64(acc_v, lu_v, x_v);
                }
                j += 2;
            }
            unsafe { acc += vaddvq_f64(acc_v) }
            if j < COL {
                acc -= self.matrix[i_offset + j] * x[j]
            }
            x[i] = acc * self.matrix[i_offset + i].recip();
        }
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    pub fn solve_generic(&self, b: &VecF<ROW>) -> VecF<COL> {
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

        let mut x = VecF::ZERO;

        for i in (0..k).rev() {
            let i_offset = i * COL;
            let mut acc = z[i];
            for j in i + 1..COL {
                acc -= self.matrix[i_offset + j] * x[j];
            }
            x[i] = acc * self.matrix[i_offset + i].recip();
        }

        x
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    pub fn solve_generic_for(&self, b: &VecF<ROW>, x: &mut VecF<COL>) {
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

        for i in (0..k).rev() {
            let i_offset = i * COL;
            let mut acc = z[i];
            for j in i + 1..COL {
                acc -= self.matrix[i_offset + j] * x[j];
            }
            x[i] = acc * self.matrix[i_offset + i].recip();
        }
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn solve_mat_generic<const LEN2: usize, const COL2: usize>(
        &self, 
        b: &Matrix<LEN2, COL, COL2>, 
        x: &mut Matrix<LEN2, COL, COL2>
    ) {
        for i in 0..COL {
            let i_offset = i * COL;
            let x_i_off = i * COL2;
            let b_perm_off = self.perm[i] * COL2;

            for c in 0..COL2 {
                x[x_i_off + c] = b[b_perm_off + c];
            }

            for j in 0..i {
                let l_ij = self.matrix[i_offset + j];
                let x_j_off = j * COL2;
                
                let mut c = 0;
                let l_v = unsafe { vdupq_n_f64(-l_ij) };
                while c + 2 <= COL2 {
                    unsafe {
                        let xi_v = vld1q_f64(x.data.as_ptr().add(x_i_off + c));
                        let xj_v = vld1q_f64(x.data.as_ptr().add(x_j_off + c));
                        let res = vfmaq_f64(xi_v, l_v, xj_v);
                        vst1q_f64(x.data.as_mut_ptr().add(x_i_off + c), res);
                    }
                    c += 2;
                }
                if c < COL2 {
                    x[x_i_off + c] -= l_ij * x[x_j_off + c];
                }
            }
        }

        for i in (0..COL).rev() {
            let i_offset = i * COL;
            let x_i_off = i * COL2;

            for j in i + 1..COL {
                let u_ij = self.matrix[i_offset + j];
                let x_j_off = j * COL2;

                let mut c = 0;
                let u_v = unsafe { vdupq_n_f64(-u_ij) };
                while c + 2 <= COL2 {
                    unsafe {
                        let xi_v = vld1q_f64(x.data.as_ptr().add(x_i_off + c));
                        let xj_v = vld1q_f64(x.data.as_ptr().add(x_j_off + c));
                        let res = vfmaq_f64(xi_v, u_v, xj_v);
                        vst1q_f64(x.data.as_mut_ptr().add(x_i_off + c), res);
                    }
                    c += 2;
                }
                if c < COL2 {
                    x[x_i_off + c] -= u_ij * x[x_j_off + c];
                }
            }

            let u_ii_inv = self.matrix[i_offset + i].recip();
            let mut c = 0;
            let inv_v = unsafe { vdupq_n_f64(u_ii_inv) };
            while c + 2 <= COL2 {
                unsafe {
                    let xi_v = vld1q_f64(x.data.as_ptr().add(x_i_off + c));
                    vst1q_f64(x.data.as_mut_ptr().add(x_i_off + c), vmulq_f64(xi_v, inv_v));
                }
                c += 2;
            }
            if c < COL2 {
                x[x_i_off + c] *= u_ii_inv;
            }
        }
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    pub fn solve_mat_generic<const LEN2: usize, const COL2: usize>(
        &self, 
        b: &Matrix<LEN2, COL, COL2>, 
        x: &mut Matrix<LEN2, COL, COL2>
    ) {
        for i in 0..COL {
            let i_offset = i * COL;
            let x_i_off = i * COL2;
            let b_offset = self.perm[i] * COL2;

            for c in 0..COL2 {
                x[x_i_off + c] = b[b_offset + c];
            }

            for j in 0..i {
                let l_ij = self.matrix[i_offset + j];
                let x_j_off = j * COL2;
                
                for c in 0..COL2 {
                    x[x_i_off + c] -= l_ij * x[x_j_off + c];
                }
            }
        }

        for i in (0..COL).rev() {
            let i_offset = i * COL;
            let x_i_off = i * COL2;

            for j in i + 1..COL {
                let u_ij = self.matrix[i_offset + j];
                let x_j_off = j * COL2;

                for c in 0..COL2 {
                    x[x_i_off + c] -= u_ij * x[x_j_off + c];
                }
            }

            let u_ii_inv = self.matrix[i_offset + i].recip();
            for c in 0..COL2 {
                x[x_i_off + c] *= u_ii_inv;
            }
        }
    }

    #[inline(always)]
    pub fn solve_mat_generic_by_column<const LEN2: usize, const ROW2: usize>(
        &self, 
        b: &Matrix<LEN2, ROW2, COL>, 
        x: &mut Matrix<LEN2, ROW2, COL>
    ) {
        for row in 0..ROW2 {
            let row_offset = row * COL;

            for i in 0..COL {
                x[row_offset + i] = b[row_offset + self.perm[i]];
            }

            for j in 0..COL {
                let u_jj_inv = self.matrix[j * COL + j].recip();
                let x_j = x[row_offset + j] * u_jj_inv;
                x[row_offset + j] = x_j;

                let m_row_offset = j * COL;
                for i in (j + 1)..COL {
                    x[row_offset + i] -= self.matrix[m_row_offset + i] * x_j;
                }
            }

            for j in (1..COL).rev() {
                let x_j = x[row_offset + j];
                let m_row_offset = j * COL;
                for i in 0..j {
                    x[row_offset + i] -= self.matrix[m_row_offset + i] * x_j;
                }
            }
        }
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
    #[inline]
    pub fn new_square(src: &Matrix<LEN, N>) -> Option<Self> {
        let mut perm = VecU::SEQUENTIAL;
        let mut matrix = *src;

        for i in 0..N {
            let i_offset = i * N;

            // =================================================================
            // Find pivot
            // =================================================================

            let mut max_val = matrix[i_offset + i].abs();
            let mut max_row = i;

            for j in i + 1..N {
                let v = matrix[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return None }

            // =================================================================
            // Swap rows
            // =================================================================

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = matrix[i_offset..i_offset + N].as_mut_ptr();
                let row_m = matrix[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                perm.swap(max_row, i);
            }

            // =================================================================
            // get multipliers & eliminate
            // =================================================================

            let pivot = matrix[i_offset + i].recip();

            for j in i + 1..N {
                let (upper, lower) = matrix.split_at_mut(j * N);
        
                let factor = lower[i] * pivot;
                lower[i] = factor;

                let factor_v = unsafe { vdupq_n_f64(-factor) };

                let len = N - (i + 1);
                let mut k = 0;

                let l_ptr = unsafe { lower.get_unchecked_mut(i + 1..N).as_mut_ptr() };
                let u_ptr = unsafe { upper.get_unchecked(i_offset + i + 1..i_offset + N).as_ptr() };
                while k + 4 <= len {
                    unsafe {
                        let rlo_v = vld1q_f64_x2(l_ptr.add(k));
                        let rup_v = vld1q_f64_x2(u_ptr.add(k));
                        vst1q_f64_x2(l_ptr.add(k), float64x2x2_t(
                            vfmaq_f64(rlo_v.0, factor_v, rup_v.0),
                            vfmaq_f64(rlo_v.1, factor_v, rup_v.1)
                        ));
                    }

                    k += 4;
                }

                while k < len {
                    unsafe {
                        *l_ptr.add(k) -= factor * *u_ptr.add(k);
                    }
                    k += 1;
                }
            }
        }

        Some(Self { matrix, perm })
    }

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
                let (upper, lower) = self.matrix.split_at_mut(j * N);
        
                let factor = lower[i] * pivot;
                lower[i] = factor;

                let factor_v = unsafe { vdupq_n_f64(-factor) };

                let len = N - (i + 1);
                let mut k = 0;

                let l_ptr = unsafe { lower.get_unchecked_mut(i + 1..N).as_mut_ptr() };
                let u_ptr = unsafe { upper.get_unchecked(i_offset + i + 1..i_offset + N).as_ptr() };
                while k + 4 <= len {
                    unsafe {
                        let rlo_v = vld1q_f64_x2(l_ptr.add(k));
                        let rup_v = vld1q_f64_x2(u_ptr.add(k));
                        vst1q_f64_x2(l_ptr.add(k), float64x2x2_t(
                            vfmaq_f64(rlo_v.0, factor_v, rup_v.0),
                            vfmaq_f64(rlo_v.1, factor_v, rup_v.1)
                        ));
                    }

                    k += 4;
                }

                while k < len {
                    unsafe {
                        *l_ptr.add(k) -= factor * *u_ptr.add(k);
                    }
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

            if max_val < 1e-12 { return false }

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
                let (upper, lower) = self.matrix.split_at_mut(j * N);
        
                let factor = lower[i] * pivot;
                lower[i] = factor;

                let factor_v = unsafe { vdupq_n_f64(-factor) };

                let len = N - (i + 1);
                let mut k = 0;

                let l_ptr = unsafe { lower.get_unchecked_mut(i + 1..N).as_mut_ptr() };
                let u_ptr = unsafe { upper.get_unchecked(i_offset + i + 1..i_offset + N).as_ptr() };
                while k + 4 <= len {
                    unsafe {
                        let l_v = vld1q_f64_x2(l_ptr.add(k));
                        let u_v = vld1q_f64_x2(u_ptr.add(k));
                        vst1q_f64_x2(l_ptr.add(k), float64x2x2_t(
                            vfmaq_f64(l_v.0, factor_v, u_v.0),
                            vfmaq_f64(l_v.1, factor_v, u_v.1)
                        ));
                    }

                    k += 4;
                }

                while k < len {
                    unsafe {
                        *l_ptr.add(k) -= factor * *u_ptr.add(k);
                    }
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
                let (upper, lower) = self.matrix.split_at_mut(j * N);
        
                let factor = lower[i] * pivot;
                lower[i] = factor;

                let factor_v = unsafe { vdupq_n_f64(-factor) };

                let len = N - (i + 1);
                let mut k = 0;

                let l_ptr = unsafe { lower.get_unchecked_mut(i + 1..N).as_mut_ptr() };
                let u_ptr = unsafe { upper.get_unchecked(i_offset + i + 1..i_offset + N).as_ptr() };
                while k + 4 <= len {
                    unsafe {
                        let l_v = vld1q_f64_x2(l_ptr.add(k));
                        let u_v = vld1q_f64_x2(u_ptr.add(k));
                        vst1q_f64_x2(l_ptr.add(k), float64x2x2_t(
                            vfmaq_f64(l_v.0, factor_v, u_v.0),
                            vfmaq_f64(l_v.1, factor_v, u_v.1)
                        ));
                    }

                    k += 4;
                }

                while k < len {
                    unsafe {
                        *l_ptr.add(k) -= factor * *u_ptr.add(k);
                    }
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
                let (upper, lower) = self.matrix.split_at_mut(j * N);
        
                let factor = lower[i] * pivot;
                lower[i] = factor;

                let factor_v = unsafe { vdupq_n_f64(-factor) };

                let len = N - (i + 1);
                let mut k = 0;

                let l_ptr = unsafe { lower.get_unchecked_mut(i + 1..N).as_mut_ptr() };
                let u_ptr = unsafe { upper.get_unchecked(i_offset + i + 1..i_offset + N).as_ptr() };
                while k + 4 <= len {
                    unsafe {
                        let l_v = vld1q_f64_x2(l_ptr.add(k));
                        let u_v = vld1q_f64_x2(u_ptr.add(k));
                        vst1q_f64_x2(l_ptr.add(k), float64x2x2_t(
                            vfmaq_f64(l_v.0, factor_v, u_v.0),
                            vfmaq_f64(l_v.1, factor_v, u_v.1)
                        ));
                    }

                    k += 4;
                }

                while k < len {
                    unsafe {
                        *l_ptr.add(k) -= factor * *u_ptr.add(k);
                    }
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
                let (upper, lower) = self.matrix.split_at_mut(j * N);
        
                let factor = lower[i] * pivot;
                lower[i] = factor;

                let factor_v = unsafe { vdupq_n_f64(-factor) };

                let len = N - (i + 1);
                let mut k = 0;

                let l_ptr = unsafe { lower.get_unchecked_mut(i + 1..N).as_mut_ptr() };
                let u_ptr = unsafe { upper.get_unchecked(i_offset + i + 1..i_offset + N).as_ptr() };
                while k + 4 <= len {
                    unsafe {
                        let l_v = vld1q_f64_x2(l_ptr.add(k));
                        let u_v = vld1q_f64_x2(u_ptr.add(k));
                        vst1q_f64_x2(l_ptr.add(k), float64x2x2_t(
                            vfmaq_f64(l_v.0, factor_v, u_v.0),
                            vfmaq_f64(l_v.1, factor_v, u_v.1)
                        ));
                    }

                    k += 4;
                }

                while k < len {
                    unsafe {
                        *l_ptr.add(k) -= factor * *u_ptr.add(k);
                    }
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
    #[inline]
    pub fn new(src: &Matrix<LEN, N>) -> Option<Self> {
        let mut matrix = *src;
        let mut perm = VecU::SEQUENTIAL;

        for i in 0..N {
            let i_offset = i * N;

            // =================================================================
            // Find pivot
            // =================================================================

            let mut max_val = matrix[i_offset + i].abs();
            let mut max_row = i;

            for j in i + 1..N {
                let v = matrix[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return None }

            // =================================================================
            // Swap rows
            // =================================================================

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = matrix[i_offset..i_offset + N].as_mut_ptr();
                let row_m = matrix[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                perm.swap(max_row, i);
            }

            // =================================================================
            // get multipliers & eliminate
            // =================================================================

            let pivot = matrix[i_offset + i].recip();

            for j in i + 1..N {
                let (left, right) = matrix.split_at_mut(j * N);
                let lower = &mut right[..N];
                let upper = &left[i_offset..i_offset + N];
            
                let factor = lower[i] * pivot;
                lower[i] = factor;

                for k in i + 1..N {
                    lower[k] -= factor * upper[k]
                }
            }
        }

        Some(Self { matrix, perm })
    }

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
        self.perm.data = VecU::SEQUENTIAL;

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
    pub fn solve(&self, b: &VecF<N>) -> VecF<N> {
        let mut x = VecF::ZERO;

        for i in 0..N {
            let offset = i * N;
            let mut acc = b[self.perm[i]];
            for j in 0..i {
                acc -= self.matrix[offset + j] * x[j];
            }
            x[i] = acc;
        }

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
            let mut acc = b[self.perm[i]];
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
}

impl<const LEN: usize, const N: usize> LUMatrix<LEN, N> {
    #[inline(always)]
    pub fn solve_mat_square(&self, b: &Matrix<LEN, N>) -> Matrix<LEN, N> {
        let mut x = Matrix::ZERO;

        for i in 0..N {
            let i_offset  = i * N;
            let perm_i = self.perm[i] * N;
            for c in 0..N {
                x[i_offset + c] = b[perm_i + c];
            }
            for j in 0..i {
                let l_ij  = self.matrix[i_offset + j];
                let row_j = j * N;
                for c in 0..N {
                    x[i_offset + c] -= l_ij * x[row_j + c];
                }
            }
        }

        for i in (0..N).rev() {
            let i_offset = i * N;
            for j in i + 1..N {
                let u_ij  = self.matrix[i_offset + j];
                let row_j = j * N;
                for c in 0..N {
                    x[i_offset + c] -= u_ij * x[row_j + c];
                }
            }
            let u_ii_inv = self.matrix[i_offset + i].recip();
            for c in 0..N {
                x[i_offset + c] *= u_ii_inv;
            }
        }

        x
    }

    #[inline(always)]
    pub fn solve_mat_square_for(&self, b: &Matrix<LEN, N>, x: &mut Matrix<LEN, N>) {
        for i in 0..N {
            let i_offset  = i * N;
            let perm_i = self.perm[i] * N;
            for c in 0..N {
                x[i_offset + c] = b[perm_i + c];
            }
            for j in 0..i {
                let l_ij  = self.matrix[i_offset + j];
                let row_j = j * N;
                for c in 0..N {
                    x[i_offset + c] -= l_ij * x[row_j + c];
                }
            }
        }

        for i in (0..N).rev() {
            let i_offset = i * N;
            for j in i + 1..N {
                let u_ij  = self.matrix[i_offset + j];
                let row_j = j * N;
                for c in 0..N {
                    x[i_offset + c] -= u_ij * x[row_j + c];
                }
            }
            let u_ii_inv = self.matrix[i_offset + i].recip();
            for c in 0..N {
                x[i_offset + c] *= u_ii_inv;
            }
        }
    }

    #[inline(always)]
    pub fn get_inverse(&self) -> Matrix<LEN, N> {
        let mut x: Matrix<LEN, N> = Matrix::ZERO;

        for i in 0..N {
            let i_offset  = i * N;
            x[i_offset + self.perm[i]] = 1.0;
            for j in 0..i {
                let l_ij  = self.matrix[i_offset + j];
                let row_j = j * N;
                for c in 0..N {
                    x[i_offset + c] -= l_ij * x[row_j + c];
                }
            }
        }

        for i in (0..N).rev() {
            let i_offset = i * N;
            for j in i + 1..N {
                let u_ij  = self.matrix[i_offset + j];
                let row_j = j * N;
                for c in 0..N {
                    x[i_offset + c] -= u_ij * x[row_j + c];
                }
            }
            let u_ii_inv = self.matrix[i_offset + i].recip();
            for c in 0..N {
                x[i_offset + c] *= u_ii_inv;
            }
        }

        x
    }
}

impl<const LEN: usize, const ROW: usize, const COL: usize>
    core::fmt::Debug for LUMatrix<LEN, ROW, COL> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.matrix.fmt(f)
    }
}

#[cfg(test)]
mod lu_test {
    use super::*;

    #[test]
    fn inverse() {
        let mat = crate::mat!(4 => 
            5, 3, 0, 6,
            9, 6, 5, 2,
            7, 2, 6, 5,
            9, 3, 7, 7,
        );
        let lu = LUMatrix::new_square(&mat);
        assert!(lu.is_some());
        if let Some(lu) = lu.as_ref() {
            let inverse = lu.get_inverse();
            println!("---- Matrix ----");
            println!("{mat:?}");
            println!("---- LU ----");
            println!("{:?}", lu.matrix);
            println!("---- Inverse ----");
            println!("{inverse:?}");
            let mul: Matrix<16, 4> = inverse.matmul(&mat);
            println!("---- Mul ----");
            println!("{mul:?}"); // should be close enough to identity matrix
        }
    }
}
