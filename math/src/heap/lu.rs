#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;

#[cfg(target_feature = "neon")]
use crate::simd::NeonContainer;
use crate::vector::VecF;
use crate::utils::Container;
use crate::utils::Perm;
use super::matrix::HeapMatrix;

pub struct HeapLU<const ROW: usize, const COL: usize = ROW> {
    pub matrix: HeapMatrix<ROW, COL>,
    perm: Perm<ROW>,
}

impl<const ROW: usize, const COL: usize> HeapLU<ROW, COL> {
    pub fn new() -> Self {
        Self {
            matrix: HeapMatrix::zero(),
            perm: Perm::sequential(),
        }
    }

    pub fn reset(&mut self) {
        self.matrix.reset();
        self.perm.reset();
    }

    pub fn update(&mut self, src: &Self, start: usize, end: usize) {
        self.matrix.copy_rows(&src.matrix, start, end);
        self.perm.copy_data(&src.perm, start, end);
    }
}

// =============================================================================
// Factorize square
// =============================================================================

impl<const N: usize> HeapLU<N> {
    pub fn factorize(&mut self) -> bool {
        self.perm.reset();
        #[cfg(target_feature = "neon")]
        {
            self.factorize_full_neon()
        }
        #[cfg(not(target_feature = "neon"))]
        {
            self.factorize_full()
        }
    }

    #[inline(always)]
    pub fn factorize_partial_until(&mut self, stop: usize) -> bool {
        self.perm.reset();
        #[cfg(target_feature = "neon")]
        {
            self.factorize_partial_neon(0, stop)
        }
        #[cfg(not(target_feature = "neon"))]
        {
            self.factorize_partial(0, stop)
        }
    }

    #[inline(always)]
    pub fn factorize_partial_from(&mut self, start: usize) -> bool {
        #[cfg(target_feature = "neon")]
        {
            self.factorize_partial_neon(start, N)
        }
        #[cfg(not(target_feature = "neon"))]
        {
            self.factorize_partial(start, N)
        }
    }

    pub fn solve_vec(&self, b: &VecF<N>) -> VecF<N> {
        let mut x = VecF::ZERO;
        #[cfg(target_feature = "neon")]
        {
            self.solve_vec_into_neon(b, &mut x);
        }
        #[cfg(not(target_feature = "neon"))]
        {
            self.solve_vec_into(b, &mut x);
        }
        x
    }

    #[inline]
    pub fn solve_mat<const COL2: usize, B, C>(
        &self,
        b: &B,
        res: &mut C,
    )
    where
        B: Container<N, COL2>,
        C: Container<N, COL2>,
    {
        #[cfg(target_feature = "neon")]
        {
            self.solve_mat_into_neon::<COL2, _, _>(b, res);
        }
        #[cfg(not(target_feature = "neon"))]
        {
            self.solve_mat_into::<COL2, _, _>(b, res);
        }
    }
}

// =============================================================================
// Factorize square Neon
// =============================================================================

#[cfg(target_feature = "neon")]
impl<const N: usize> HeapLU<N> {
    #[inline(always)]
    pub fn factorize_partial_neon(&mut self, start: usize, stop: usize) -> bool {
        for i in start..stop {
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
                let row_i = self.matrix.ptr_mut(i_offset);
                let row_m = self.matrix.ptr_mut(row_max_start);
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            let pivot = self.matrix[i_offset + i].recip();
            let i1 = i + 1;
            let i1_offset = i_offset + i1;

            for j in i1..N {
                let (upper, lower) = self.matrix.split_at_mut(j * N);
                let factor = lower[i] * pivot;
                lower[i] = factor;
                let factor_v = unsafe { vdupq_n_f64(-factor) };
                let len = N - (i + 1);
                let mut k = 0;

                while k + 4 <= len {
                    unsafe {
                        let l_v = vld1q_f64_x2(lower.as_ptr().add(i1 + k));
                        let u_v = vld1q_f64_x2(upper.as_ptr().add(i1_offset + k));
                        vst1q_f64_x2(lower.as_mut_ptr().add(i1 + k), float64x2x2_t(
                            vfmaq_f64(l_v.0, factor_v, u_v.0),
                            vfmaq_f64(l_v.1, factor_v, u_v.1)
                        ));
                    }
                    k += 4;
                }

                if k + 2 <= len {
                    unsafe {
                        let l_v = vld1q_f64(lower.as_ptr().add(i1 + k));
                        let u_v = vld1q_f64(upper.as_ptr().add(i1_offset + k));
                        vst1q_f64(
                            lower.as_mut_ptr().add(i1 + k),
                            vfmaq_f64(l_v, factor_v, u_v)
                        );
                    }
                    k += 2;
                }

                if k < len {
                    unsafe {
                        *lower.get_unchecked_mut(i1 + k) -= factor * upper.get_unchecked(i1_offset + k);
                    }
                }
            }
        }

        true
    }

    pub fn factorize_full_neon(&mut self) -> bool {
        for i in 0..N {
            let i_offset = i * N;
            let i1 = i + 1;
            let mut max_val = self.matrix[i_offset + i].abs();
            let mut max_row = i;

            for j in i1..N {
                let v = self.matrix[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false; }

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.matrix.ptr_mut(i_offset);
                let row_m = self.matrix.ptr_mut(row_max_start);
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            let pivot = self.matrix[i_offset + i].recip();
            let i1_offset = i_offset + i1;

            for j in i1..N {
                let (upper, lower) = self.matrix.split_at_mut(j * N);
                let factor = lower[i] * pivot;
                lower[i] = factor;

                let factor_v = unsafe { vdupq_n_f64(-factor) };
                let len = N - i1;
                let mut k = 0;

                while k + 4 <= len {
                    unsafe {
                        let l_v = vld1q_f64_x2(lower.as_ptr().add(i1 + k));
                        let u_v = vld1q_f64_x2(upper.as_ptr().add(i1_offset + k));
                        let fma = crate::simd::fma64_4x4x2(l_v, u_v, factor_v);
                        vst1q_f64_x2(lower.as_mut_ptr().add(i1 + k), fma);
                    }
                    k += 4;
                }

                if k + 2 <= len {
                    unsafe {
                        let l_v = vld1q_f64(lower.as_ptr().add(i1 + k));
                        let u_v = vld1q_f64(upper.as_ptr().add(i1_offset + k));
                        let fma = vfmaq_f64(l_v, factor_v, u_v);
                        vst1q_f64(lower.as_mut_ptr().add(i1 + k), fma);
                    }
                    k += 2;
                }

                if k < len {
                    lower[i1 + k] -= factor * upper[i1_offset + k];
                }
            }
        }
        true
    }

    #[inline(always)]
    pub fn factorize_full_neon2(&mut self) -> bool {
        for i in 0..N {
            let i_offset = i * N;
            let i1 = i + 1;
            let mut max_val = self.matrix[i_offset + i].abs();
            let mut max_row = i;

            for j in i1..N {
                let v = self.matrix[j * N + i].abs();
                if v > max_val {
                    max_val = v;
                    max_row = j;
                }
            }

            if max_val < 1e-12 { return false }

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.matrix.ptr_mut(i_offset);
                let row_m = self.matrix.ptr_mut(row_max_start);
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            let pivot = self.matrix[i_offset + i].recip();
            let i1_offset = i_offset + i1;
            let len = N - i1;

            for j in i1..N { self[j * N + i] *= pivot }

            let mut k = 0;

            while k + 4 <= len {
                let u_v = unsafe { vld1q_f64_x2(self.matrix.ptr(i1_offset + k)) };
                for j in i1..N {
                    let j_offset = j * N;
                    unsafe {
                        let factor_v = vdupq_n_f64(*self.matrix.ptr(j_offset + i));
                        let l_v = vld1q_f64_x2(self.matrix.ptr(j_offset + i1 + k));
                        let fms = crate::simd::fms64_4x4x2(l_v, u_v, factor_v);
                        vst1q_f64_x2(self.matrix.ptr_mut(j_offset + i1 + k), fms);
                    }
                }
                k += 4;
            }

            if k + 2 <= len {
                let u_v = unsafe { vld1q_f64(self.matrix.ptr(i1_offset + k)) };
                for j in i1..N {
                    let j_offset = j * N;
                    unsafe {
                        let factor_v = vdupq_n_f64(*self.matrix.ptr(j_offset + i));
                        let l_v = vld1q_f64(self.matrix.ptr(j_offset + i1 + k));
                        let fms = vfmsq_f64(l_v, factor_v, u_v);
                        vst1q_f64(self.matrix.ptr_mut(j_offset + i1 + k), fms);
                    }
                }
                k += 2;
            }

            if k < len {
                let u = self.matrix[i1_offset + k];
                for j in i1..N {
                    let j_offset = j * N;
                    self[j_offset + i1 + k] -= self[j_offset + i] * u;
                }
            }
        }

        true
    }

    /// x = A⁻¹b
    #[inline(always)]
    pub fn solve_vec_into_neon(&self, b: &VecF<N>, x: &mut VecF<N>) {
        for i in 0..N {
            let offset = i * N;
            let mut acc_v = float64x2x2_t::dup_f64(0.0);

            let mut j = 0;
            while j + 4 <= i {
                unsafe {
                    let lu_v = vld1q_f64_x2(self.matrix.ptr(offset + j));
                    let x_v = vld1q_f64_x2(x.ptr(j));
                    acc_v = crate::simd::fms64_4x4x4(acc_v, lu_v, x_v);
                }
                j += 4;
            }

            let mut acc_v = unsafe { vaddq_f64(acc_v.0, acc_v.1) };

            if j + 2 <= i {
                let lu_v = unsafe { vld1q_f64(self.matrix.ptr(offset + j)) };
                let x_v = unsafe { vld1q_f64(x.ptr(j)) };
                unsafe { acc_v = vfmsq_f64(acc_v, lu_v, x_v) }
                j += 2;
            }

            let acc = unsafe { vaddvq_f64(acc_v) };
            let mut acc = b[self.perm[i]] + acc;
            if j < i { acc -= self.matrix[offset + j] * x[j] }
            x[i] = acc;
        }

        for i in (0..N).rev() {
            let offset = i * N;
            let mut acc_v = float64x2x2_t::dup_f64(0.0);

            let mut j = i + 1;
            while j + 4 <= N {
                unsafe {
                    let lu_v = vld1q_f64_x2(self.matrix.ptr(offset + j));
                    let x_v = vld1q_f64_x2(x.ptr(j));
                    acc_v = crate::simd::fms64_4x4x4(acc_v, lu_v, x_v);
                }
                j += 4;
            }

            let mut acc_v = unsafe { vaddq_f64(acc_v.0, acc_v.1) };

            if j + 2 <= N {
                unsafe {
                    let lu_v = vld1q_f64(self.matrix.ptr(offset + j));
                    let x_v = vld1q_f64(x.ptr(j));
                    acc_v = vfmsq_f64(acc_v, lu_v, x_v);
                }
                j += 2;
            }

            let acc = unsafe { vaddvq_f64(acc_v) };
            let mut acc = x[i] + acc;
            if j < N { acc -= self.matrix[offset + j] * x[j] }
            x[i] = acc / self.matrix[offset + i];
        }
    }

    #[inline(always)]
    pub fn solve_mat_into_neon<const COL2: usize, B, X>(
        &self,
        b: &B,
        x: &mut X,
    )
    where
        B: Container<N, COL2>,
        X: Container<N, COL2>,
    {
        for i in 0..N {
            let i_offset = i * N;
            let x_offset = i * COL2;
            let b_offset = self.perm[i] * COL2;

            for c in 0..COL2 {
                x[x_offset + c] = b[b_offset + c];
            }

            for j in 0..i {
                let l_ij = self.matrix[i_offset + j];
                let j_offset = j * COL2;
                let l_v = unsafe { vdupq_n_f64(-l_ij) };
                
                let mut c = 0;
                while c + 4 <= COL2 {
                    unsafe {
                        let xi_v = vld1q_f64_x2(x.ptr(x_offset + c));
                        let xj_v = vld1q_f64_x2(x.ptr(j_offset + c));
                        let fma = crate::simd::fma64_4x4x2(xi_v, xj_v, l_v);
                        vst1q_f64_x2(x.ptr_mut(x_offset + c), fma);
                    }
                    c += 4;
                }
                if c + 2 <= COL2 {
                    unsafe {
                        let xi_v = vld1q_f64(x.ptr(x_offset + c));
                        let xj_v = vld1q_f64(x.ptr(j_offset + c));
                        let fma = vfmaq_f64(xi_v, l_v, xj_v);
                        vst1q_f64(x.ptr_mut(x_offset + c), fma);
                    }
                    c += 2;
                }
                if c < COL2 {
                    x[x_offset + c] -= l_ij * x[j_offset + c];
                }
            }
        }

        for i in (0..N).rev() {
            let i_offset = i * N;
            let x_offset = i * COL2;

            for j in i + 1..N {
                let u_ij = self.matrix[i_offset + j];
                let j_offset = j * COL2;
                let u_v = unsafe { vdupq_n_f64(-u_ij) };

                let mut c = 0;
                while c + 4 <= COL2 {
                    unsafe {
                        let xi_v = vld1q_f64_x2(x.ptr(x_offset + c));
                        let xj_v = vld1q_f64_x2(x.ptr(j_offset + c));
                        let fma = crate::simd::fma64_4x4x2(xi_v, xj_v, u_v);
                        vst1q_f64_x2(x.ptr_mut(x_offset + c), fma);
                    }
                    c += 4;
                }
                if c + 2 <= COL2 {
                    unsafe {
                        let xi_v = vld1q_f64(x.ptr(x_offset + c));
                        let xj_v = vld1q_f64(x.ptr(j_offset + c));
                        let fma = vfmaq_f64(xi_v, u_v, xj_v);
                        vst1q_f64(x.ptr_mut(x_offset + c), fma);
                    }
                    c += 2;
                }
                if c < COL2 {
                    x[x_offset + c] -= u_ij * x[j_offset + c];
                }
            }

            let u_ii_inv = self.matrix[i_offset + i].recip();
            let inv_v = unsafe { vdupq_n_f64(u_ii_inv) };

            let mut c = 0;
            while c + 4 <= COL2 {
                unsafe {
                    let xi_v = vld1q_f64_x2(x.ptr(x_offset + c));
                    let mul = crate::simd::fmul64_4x2(xi_v, inv_v);
                    vst1q_f64_x2(x.ptr_mut(x_offset + c), mul);
                }
                c += 4;
            }
            if c + 2 <= COL2 {
                unsafe {
                    let xi_v = vld1q_f64(x.ptr(x_offset + c));
                    let mul = vmulq_f64(xi_v, inv_v);
                    vst1q_f64(x.ptr_mut(x_offset + c), mul);
                }
                c += 2;
            }
            if c < COL2 {
                x[x_offset + c] *= u_ii_inv;
            }
        }
    }
}

// =============================================================================
// Factorize square Non-Neon
// =============================================================================

impl<const N: usize> HeapLU<N> {
    #[inline]
    pub fn factorize_partial(&mut self, start: usize, stop: usize) -> bool {
        for i in start..stop {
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
                let row_i = self.matrix.ptr_mut(i_offset);
                let row_m = self.matrix.ptr_mut(row_max_start);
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
    pub fn factorize_full(&mut self) -> bool {
        for i in 0..N {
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

            if max_val < 1e-12 { return false }

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.matrix.ptr_mut(i_offset);
                let row_m = self.matrix.ptr_mut(row_max_start);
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

    /// x = A⁻¹b
    #[inline(always)]
    pub fn solve_vec_into(&self, b: &VecF<N>, x: &mut VecF<N>) {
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
    }

    #[inline(always)]
    pub fn solve_mat_into<const COL2: usize, B, X>(
        &self,
        b: &B,
        x: &mut X,
    )
    where
        B: Container<N, COL2>,
        X: Container<N, COL2>,
    {
        for i in 0..N {
            let i_offset = i * N;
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

        for i in (0..N).rev() {
            let i_offset = i * N;
            let x_i_off = i * COL2;

            for j in i + 1..N {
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
}

// =============================================================================
// Index & IndexMut
// =============================================================================

impl<const ROW: usize, const COL: usize> core::ops::Index<usize>
for HeapLU<ROW, COL> {
    type Output = f64;

    fn index(&self, index: usize) -> &Self::Output {
        unsafe { self.matrix.data.get_unchecked(index) }
    }
}

impl<const ROW: usize, const COL: usize> core::ops::IndexMut<usize>
for HeapLU<ROW, COL> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        unsafe { self.matrix.data.get_unchecked_mut(index) }
    }
}

// =============================================================================
// fmt
// =============================================================================

impl<const ROW: usize, const COL: usize> Default for HeapLU<ROW, COL> {
    fn default() -> Self {
        Self::new()
    }
}

// =============================================================================
// fmt
// =============================================================================

impl<const ROW: usize, const COL: usize> core::fmt::Debug
for HeapLU<ROW, COL> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.matrix.fmt(f)
    }
}
