use core::arch::aarch64::*;
use crate::vector::{VecF, VecU};
use crate::Sample;

// =============================================================================
// Matrix
// =============================================================================

/// A matrix with ROW rows and COL columns, stored flat in row-major order.
/// LEN must equal ROW * COL. COL defaults to ROW for square matrices.
///
/// # Examples
///
/// ```ignore
/// // Square 7x7
/// const N: usize = 7;
/// const LEN: usize = N * N;
/// type Mat7 = Matrix2<LEN, N>;
/// let m = Mat7::IDENTITY;
///
/// // Rectangular 3x5
/// const ROW: usize = 3;
/// const COL: usize = 5;
/// const LEN: usize = ROW * COL;
/// type Mat3x5 = Matrix2<LEN, ROW, COL>;
/// let z = Mat3x5::ZERO;
/// ```
#[repr(align(32))]
#[derive(Clone, Copy)]
pub struct Matrix<const LEN: usize, const ROW: usize, const COL: usize = ROW> {
    /// Row-major storage.
    pub data: [Sample; LEN],
}

// =============================================================================
// General impl (any ROW x COL)
// =============================================================================

impl<const LEN: usize, const ROW: usize, const COL: usize> Matrix<LEN, ROW, COL> {
    pub const ZERO: Self = Self { data: [0.0; LEN] };

    #[inline(always)]
    pub fn from_flat(src: &[Sample]) -> Self {
        debug_assert_eq!(src.len(), LEN, "from_flat: expected ROW*COL elements");
        let mut m = Self::ZERO;
        m.data.copy_from_slice(src);
        m
    }

    #[inline(always)]
    pub const fn get(&self, r: usize, c: usize) -> Sample {
        self.data[r * COL + c]
    }

    #[inline(always)]
    pub const fn get_mut(&mut self, r: usize, c: usize) -> &mut Sample {
        &mut self.data[r * COL + c]
    }

    #[inline(always)]
    pub fn add(&mut self, r: usize, c: usize, val: Sample) {
        self.data[r * COL + c] += val;
    }

    #[inline(always)]
    pub fn sub(&mut self, r: usize, c: usize, val: Sample) {
        self.data[r * COL + c] -= val;
    }

    #[inline(always)]
    pub fn row_slice(&self, r: usize) -> &[Sample] {
        &self.data[r * COL..(r + 1) * COL]
    }

    #[inline(always)]
    pub fn row_slice_mut(&mut self, r: usize) -> &mut [Sample] {
        &mut self.data[r * COL..(r + 1) * COL]
    }

    #[inline(always)]
    pub fn split_at_mut(&mut self, mid: usize) -> (&mut [Sample], &mut [Sample]) {
        unsafe { self.data.split_at_mut_unchecked(mid) }
    }

    #[inline(always)]
    pub fn rows(&self) -> core::slice::ChunksExact<'_, Sample> {
        self.data.chunks_exact(COL)
    }

    #[inline(always)]
    pub fn rows_mut(&mut self) -> core::slice::ChunksExactMut<'_, Sample> {
        self.data.chunks_exact_mut(COL)
    }

    #[inline(always)]
    pub fn transpose<const T_LEN: usize>(&self) -> Matrix<T_LEN, COL, ROW> {
        debug_assert_eq!(T_LEN, COL * ROW);
        let mut out = Matrix::<T_LEN, COL, ROW>::ZERO;
        for r in 0..ROW {
            for c in 0..COL {
                out.data[c * ROW + r] = self.data[r * COL + c];
            }
        }
        out
    }
}

// =============================================================================
// Identity is only available on square matrix
// =============================================================================

impl<const LEN: usize, const N: usize> Matrix<LEN, N> {
    pub const IDENTITY: Self = {
        let mut this = Self::ZERO;
        let mut i = 0;
        while i < N {
            this.data[i * N + i] = 1.0;
            i += 1;
        }
        this
    };
}

// =============================================================================
// Index / IndexMut
// =============================================================================

impl<const LEN: usize, const ROW: usize, const COL: usize> core::ops::Index<usize>
    for Matrix<LEN, ROW, COL>
{
    type Output = Sample;
    #[inline(always)]
    fn index(&self, index: usize) -> &Sample {
        unsafe { self.data.get_unchecked(index) }
    }
}

impl<const LEN: usize, const ROW: usize, const COL: usize> core::ops::IndexMut<usize>
    for Matrix<LEN, ROW, COL>
{
    #[inline(always)]
    fn index_mut(&mut self, index: usize) -> &mut Sample {
        unsafe { self.data.get_unchecked_mut(index) }
    }
}

impl<const LEN: usize, const ROW: usize, const COL: usize>
    core::ops::Index<core::ops::Range<usize>> for Matrix<LEN, ROW, COL>
{
    type Output = [Sample];
    #[inline(always)]
    fn index(&self, index: core::ops::Range<usize>) -> &[Sample] {
        unsafe { self.data.get_unchecked(index) }
    }
}

impl<const LEN: usize, const ROW: usize, const COL: usize>
    core::ops::IndexMut<core::ops::Range<usize>> for Matrix<LEN, ROW, COL>
{
    #[inline(always)]
    fn index_mut(&mut self, index: core::ops::Range<usize>) -> &mut [Sample] {
        unsafe { self.data.get_unchecked_mut(index) }
    }
}

// =============================================================================
// IntoIterator
// =============================================================================

impl<'a, const LEN: usize, const ROW: usize, const COL: usize> IntoIterator
    for &'a Matrix<LEN, ROW, COL>
{
    type Item = &'a [Sample];
    type IntoIter = core::slice::ChunksExact<'a, Sample>;
    fn into_iter(self) -> Self::IntoIter {
        self.rows()
    }
}

impl<'a, const LEN: usize, const ROW: usize, const COL: usize> IntoIterator
    for &'a mut Matrix<LEN, ROW, COL>
{
    type Item = &'a mut [Sample];
    type IntoIter = core::slice::ChunksExactMut<'a, Sample>;
    fn into_iter(self) -> Self::IntoIter {
        self.rows_mut()
    }
}


// =============================================================================
// Matmul
// =============================================================================

impl<const LEN: usize, const ROW: usize, const COL: usize> core::ops::Mul<VecF<COL>>
    for Matrix<LEN, ROW, COL>
{
    type Output = VecF<ROW>;

    #[inline(always)]
    fn mul(self, rhs: VecF<COL>) -> VecF<ROW> {
        mat_vec_mul(&self, &rhs)
    }
}

impl<'a, const LEN: usize, const ROW: usize, const COL: usize> core::ops::Mul<VecF<COL>>
    for &'a Matrix<LEN, ROW, COL>
{
    type Output = VecF<ROW>;

    #[inline(always)]
    fn mul(self, rhs: VecF<COL>) -> VecF<ROW> {
        mat_vec_mul(self, &rhs)
    }
}

impl<'a, const LEN: usize, const ROW: usize, const COL: usize> core::ops::Mul<&'a VecF<COL>>
    for &'a Matrix<LEN, ROW, COL>
{
    type Output = VecF<ROW>;

    #[inline(always)]
    fn mul(self, rhs: &VecF<COL>) -> VecF<ROW> {
        mat_vec_mul(self, rhs)
    }
}

impl<const LEN: usize, const ROW: usize, const COL: usize> core::ops::Mul<&VecF<COL>>
    for Matrix<LEN, ROW, COL>
{
    type Output = VecF<ROW>;

    #[inline(always)]
    fn mul(self, rhs: &VecF<COL>) -> VecF<ROW> {
        mat_vec_mul(&self, rhs)
    }
}

#[inline(always)]
#[cfg(target_feature = "neon")]
#[cfg(not(feature = "f32"))]
fn mat_vec_mul<const LEN: usize, const ROW: usize, const COL: usize>(
    mat: &Matrix<LEN, ROW, COL>,
    rhs: &VecF<COL>,
) -> VecF<ROW> {
    let mut out = VecF::<ROW>::ZERO;

    mat.rows().zip(&mut out).for_each(|(row, dst)| unsafe {
        let mut r_chunk = row.chunks_exact(4);
        let mut v_chunk = rhs.chunks_exact(4);

        let mut acc0 = vdupq_n_f64(0.0);
        let mut acc1 = vdupq_n_f64(0.0);

        r_chunk.by_ref().zip(v_chunk.by_ref()).for_each(|(r, v)| {
            let rva = vld1q_f64(r.as_ptr());
            let rvb = vld1q_f64(r.as_ptr().add(2));
            let vva = vld1q_f64(v.as_ptr());
            let vvb = vld1q_f64(v.as_ptr().add(2));

            acc0 = vfmaq_f64(acc0, rva, vva);
            acc1 = vfmaq_f64(acc1, rvb, vvb);
        });

        let dot = vaddvq_f64(vaddq_f64(acc0, acc1));

        let rem = r_chunk
            .remainder()
            .iter()
            .zip(v_chunk.remainder())
            .map(|(r, v)| r * v)
            .sum::<Sample>();

        *dst = dot + rem;
    });

    out
}

#[inline(always)]
#[cfg(target_feature = "neon")]
#[cfg(feature = "f32")]
fn mat_vec_mul<const LEN: usize, const ROW: usize, const COL: usize>(
    mat: &Matrix<LEN, ROW, COL>,
    rhs: &VecF<COL>,
) -> VecF<ROW> {
    let mut out = VecF::<ROW>::ZERO;

    mat.rows().zip(&mut out).for_each(|(row, dst)| unsafe {
        let mut r_chunk = row.chunks_exact(4);
        let mut v_chunk = rhs.chunks_exact(4);
        let mut acc = vdupq_n_f32(0.0);

        r_chunk.by_ref().zip(v_chunk.by_ref()).for_each(|(r, v)| {
            let rv = vld1q_f32(r.as_ptr());
            let vv = vld1q_f32(v.as_ptr());

            acc = vfmaq_f32(acc, rv, vv);
        });

        let dot = vaddvq_f32(acc);

        let rem = r_chunk
            .remainder()
            .iter()
            .zip(v_chunk.remainder())
            .map(|(r, v)| r * v)
            .sum::<Sample>();

        *dst = dot + rem;
    });

    out
}

#[inline(always)]
#[cfg(not(target_feature = "neon"))]
fn mat_vec_mul<const LEN: usize, const ROW: usize, const COL: usize>(
    mat: &Matrix<LEN, ROW, COL>,
    rhs: &VecF<COL>,
) -> VecF<ROW> {
    let mut out = VecF::<ROW>::ZERO;

    mat.rows().zip(&mut out).for_each(|(row, dst)| {
        row.iter().zip(rhs).for_each(|(a, b)| *dst += a * b);
    });

    out
}

// =============================================================================
// PartialEq
// =============================================================================

impl<const LEN: usize, const ROW: usize, const COL: usize> PartialEq
    for Matrix<LEN, ROW, COL>
{
    #[inline(always)]
    fn eq(&self, other: &Self) -> bool {
        &self.data == &other.data
    }
}

// =============================================================================
// Debug: this is highly inefficient but whatever
// =============================================================================

impl<const LEN: usize, const ROW: usize, const COL: usize> std::fmt::Debug
    for Matrix<LEN, ROW, COL>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Matrix<{ROW}×{COL}>")?;
        let mut max_len = 0;
        let s = self.rows().map(|row| {
            row.iter().map(|val| {
                let space = if val.is_sign_negative() { 0 } else { 1 };
                let st = format!(" {:space$}{val:.2e} ", "");
                let len = st.len();
                if len > max_len { max_len = len }
                st
            })
            .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
        s.iter().try_for_each(|row| {
            write!(f, " │")?;
            row.iter().try_for_each(|val| {
                let len = max_len - val.len();
                write!(f, "{val}{:len$}", "")
            })?;
            writeln!(f, " │")
        })?;
        Ok(())
    }
}

// =============================================================================
// LU decomposition
// =============================================================================

pub struct LUMatrix<const LEN: usize, const ROW: usize, const COL: usize = ROW> {
    pub lu: Matrix<LEN, ROW, COL>,
    pub perm: VecU<ROW>,
    pub rank: usize,
}

impl<const LEN: usize, const ROW: usize, const COL: usize> LUMatrix<LEN, ROW, COL> {
    pub const INIT: Self = Self {
        lu: Matrix::ZERO,
        perm: VecU::ZERO,
        rank: 0,
    };

    #[inline(always)]
    pub fn factorize(src: &Matrix<LEN, ROW, COL>) -> Self {
        let mut this = Self::INIT;
        this.decompose_generic(src);
        this
    }

    #[inline(always)]
    pub fn is_full_rank(&self) -> bool {
        self.rank == ROW.min(COL)
    }
}

// =============================================================================
// All shapes impl
// =============================================================================

impl<const LEN: usize, const ROW: usize, const COL: usize> LUMatrix<LEN, ROW, COL> {
    #[inline(always)]
    #[cfg(target_feature = "neon")]
    #[cfg(not(feature = "f32"))]
    pub fn decompose_generic(&mut self, src: &Matrix<LEN, ROW, COL>) -> bool {
        self.lu = *src;
        self.perm.data = core::array::from_fn(|i| i);
        self.rank = 0;

        let k = ROW.min(COL);

        for i in 0..k {
            let i_offset = i * COL;

            // --- Find pivot in column i, rows i..ROW ---
            let mut max_val = self.lu[i_offset + i].abs();
            let mut max_row = i;
            for j in i + 1..ROW {
                let v = self.lu[j * COL + i].abs();
                if v > max_val { max_val = v; max_row = j; }
            }

            if max_val < 1e-12 { continue }
            self.rank += 1;

            // --- Swap rows ---
            if max_row != i {
                let row_i_start = i_offset;
                let row_m_start = max_row * COL;
                let ptr_i = self.lu[row_i_start..row_i_start + COL].as_mut_ptr();
                let ptr_m = self.lu[row_m_start..row_m_start + COL].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(ptr_i, ptr_m, COL) }
                self.perm.swap(max_row, i);
            }

            // --- Compute multipliers and eliminate ---
            let pivot = self.lu[i_offset + i].recip();

            for j in i + 1..ROW {
                let (upper, lower) = self.lu.split_at_mut(j * COL);
                let row_j = &mut lower[..COL];
                let row_i = &upper[i_offset..i_offset + COL];

                let factor = row_j[i] * pivot;
                row_j[i] = factor;

                let v_factor = unsafe { vdupq_n_f64(-factor) };
                let rj = &mut row_j[i + 1..COL];
                let ri = &row_i[i + 1..COL];
                let len = rj.len();
                let mut kk = 0;

                while kk + 4 <= len {
                    unsafe {
                        let rjp = rj.as_mut_ptr().add(kk);
                        let rip = ri.as_ptr().add(kk);
                        let rjv = vld1q_f64_x2(rjp);
                        let riv = vld1q_f64_x2(rip);
                        vst1q_f64_x2(rjp, float64x2x2_t(
                            vfmaq_f64(rjv.0, v_factor, riv.0),
                            vfmaq_f64(rjv.1, v_factor, riv.1),
                        ));
                    }
                    kk += 4;
                }
                while kk < len {
                    rj[kk] -= factor * ri[kk];
                    kk += 1;
                }
            }
        }

        self.rank == k
    }
    #[inline(always)]
    #[cfg(target_feature = "neon")]
    #[cfg(feature = "f32")]
    pub fn decompose_generic(&mut self, src: &Matrix<LEN, ROW, COL>) -> bool {
        self.lu = *src;
        self.perm.data = core::array::from_fn(|i| i);
        self.rank = 0;

        let k = ROW.min(COL);

        for i in 0..k {
            let i_offset = i * COL;

            // --- Find pivot in column i, rows i..ROW ---
            let mut max_val = self.lu[i_offset + i].abs();
            let mut max_row = i;
            for j in i + 1..ROW {
                let v = self.lu[j * COL + i].abs();
                if v > max_val { max_val = v; max_row = j; }
            }

            if max_val < 1e-12 { continue }
            self.rank += 1;

            // --- Swap rows ---
            if max_row != i {
                let row_i_start = i_offset;
                let row_m_start = max_row * COL;
                let ptr_i = self.lu[row_i_start..row_i_start + COL].as_mut_ptr();
                let ptr_m = self.lu[row_m_start..row_m_start + COL].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(ptr_i, ptr_m, COL) }
                self.perm.swap(max_row, i);
            }

            // --- Compute multipliers and eliminate ---
            let pivot = self.lu[i_offset + i].recip();

            for j in i + 1..ROW {
                let (upper, lower) = self.lu.split_at_mut(j * COL);
                let row_j = &mut lower[..COL];
                let row_i = &upper[i_offset..i_offset + COL];

                let factor = row_j[i] * pivot;
                row_j[i] = factor;

                let v_factor = unsafe { vdupq_n_f32(-factor) };
                let rj = &mut row_j[i + 1..COL];
                let ri = &row_i[i + 1..COL];
                let len = rj.len();
                let mut kk = 0;

                while kk + 4 <= len {
                    unsafe {
                        let rjp = rj.as_mut_ptr().add(kk);
                        let rip = ri.as_ptr().add(kk);
                        let rjv = vld1q_f32(rjp);
                        let riv = vld1q_f32(rip);
                        vst1q_f32(rjp, vfmaq_f32(rjv, v_factor, riv));
                    }
                    kk += 4;
                }
                while kk < len {
                    rj[kk] -= factor * ri[kk];
                    kk += 1;
                }
            }
        }

        self.rank == k
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    pub fn decompose_generic(&mut self, src: &Matrix<LEN, ROW, COL>) -> bool {
        self.lu.data.copy_from_slice(&src.data);
        self.perm.data = core::array::from_fn(|i| i);
        self.rank = 0;

        let k = ROW.min(COL);

        for i in 0..k {
            let i_offset = i * COL;

            // --- Find pivot ---
            let mut max_val = self.lu[i_offset + i].abs();
            let mut max_row = i;
            for j in i + 1..ROW {
                let v = self.lu[j * COL + i].abs();
                if v > max_val { max_val = v; max_row = j; }
            }

            if max_val < 1e-12 { continue; }
            self.rank += 1;

            // --- Swap rows ---
            if max_row != i {
                let row_i_start = i_offset;
                let row_m_start = max_row * COL;
                let ptr_i = self.lu[row_i_start..row_i_start + COL].as_mut_ptr();
                let ptr_m = self.lu[row_m_start..row_m_start + COL].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(ptr_i, ptr_m, COL) }
                self.perm.swap(max_row, i);
            }

            // --- Eliminate ---
            let pivot = self.lu[i_offset + i].recip();

            for j in i + 1..ROW {
                let (upper, lower) = self.lu.split_at_mut(j * COL);
                let row_j = &mut lower[..COL];
                let row_i = &upper[i_offset..i_offset + COL];

                let factor = row_j[i] * pivot;
                row_j[i] = factor;

                for kk in i + 1..COL {
                    row_j[kk] -= factor * row_i[kk];
                }
            }
        }

        self.rank == k
    }

    /// Solve A·x = b.
    #[inline(always)]
    pub fn solve_generic(&self, b: &VecF<ROW>) -> (VecF<COL>, Sample) {
        let k = ROW.min(COL);

        let mut z: VecF<COL> = crate::vecf!();

        for i in 0..k {
            let i_offset = i * COL;
            let mut acc = b[self.perm[i]];
            for j in 0..i {
                acc -= self.lu[i_offset + j] * z[j];
            }
            z[i] = acc;
        }

        let mut residual_sq: Sample = 0.0;
        for i in k..ROW {
            let i_offset = i * COL;
            let mut acc = b[self.perm[i]];
            for j in 0..k {
                acc -= self.lu[i_offset + j] * z[j];
            }
            residual_sq += acc * acc;
        }

        let mut x = VecF::<COL>::ZERO;

        for i in (0..k).rev() {
            let i_offset = i * COL;
            let mut acc = z[i];
            for j in i + 1..k {
                acc -= self.lu[i_offset + j] * x[j];
            }
            x[i] = acc * self.lu[i_offset + i].recip();
        }

        (x, residual_sq.sqrt())
    }
}

// =============================================================================
// Square only: Neon
// =============================================================================

impl<const LEN: usize, const N: usize> LUMatrix<LEN, N> {
    #[inline(always)]
    #[cfg(target_feature = "neon")]
    #[cfg(not(feature = "f32"))]
    pub fn decompose_square(&mut self, src: &Matrix<LEN, N>) -> bool {
        self.perm.data = core::array::from_fn(|i| i);
        self.lu = *src;

        for i in 0..N {
            let i_offset = i * N;

            // =================================================================
            // Find pivot
            // =================================================================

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

            // =================================================================
            // Swap rows
            // =================================================================

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.lu[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.lu[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            // =================================================================
            // get multipliers & eliminate
            // =================================================================

            let pivot = self.lu[i_offset + i].recip();

            for j in i + 1..N {
                let (left, right) = self.lu.split_at_mut(j * N);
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
    #[cfg(target_feature = "neon")]
    #[cfg(feature = "f32")]
    pub fn decompose_square(&mut self, src: &Matrix<LEN, N>) -> bool {
        self.perm.data = core::array::from_fn(|i| i);
        self.lu = *src;

        for i in 0..N {
            let i_offset = i * N;

            // =================================================================
            // Find pivot
            // =================================================================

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

            // =================================================================
            // Swap rows
            // =================================================================

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.lu[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.lu[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            // =================================================================
            // get multipliers & eliminate
            // =================================================================

            let pivot = self.lu[i_offset + i].recip();

            for j in i + 1..N {
                let (left, right) = self.lu.split_at_mut(j * N);
                let lower = &mut right[..N];
                let upper = &left[i_offset..i_offset + N];
        
                let factor = lower[i] * pivot;
                lower[i] = factor;

                let factor_v = unsafe { vdupq_n_f32(-factor) };
                let rlo = &mut lower[i + 1..N];
                let rup = &upper[i + 1..N];

                let len = rlo.len();
                let mut k = 0;

                while k + 4 <= len {
                    unsafe {
                        let rlo_p = rlo.as_mut_ptr().add(k);
                        let rup_p = rup.as_ptr().add(k);
                        let rlo_v = vld1q_f32(rlo_p);
                        let rup_v = vld1q_f32(rup_p);
                        vst1q_f32(rlo_p, vfmaq_f32(rlo_v, factor_v, rup_v));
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
    #[cfg(target_feature = "neon")]
    #[cfg(not(feature = "f32"))]
    pub fn solve(&self, residual: &VecF<N>) -> VecF<N> {
        let mut x = VecF::ZERO;

        for i in 0..N {
            let offset = i * N;
            let mut acc = residual[self.perm[i]];

            let mut j = 0;
            let mut acc_v = unsafe { vdupq_n_f64(0.0) };

            while j + 2 <= i {
                let lu_v = unsafe { vld1q_f64(self.lu.data.as_ptr().add(offset + j)) };
                let x_v = unsafe { vld1q_f64(x.data.as_ptr().add(j)) };
                unsafe { acc_v = vfmsq_f64(acc_v, lu_v, x_v) }
                j += 2;
            }

            unsafe { acc += vaddvq_f64(acc_v) }

            if j < i {
                acc -= self.lu[offset + j] * x[j];
            }

            x[i] = acc;
        }

        for i in (0..N).rev() {
            let offset = i * N;
            let mut acc = x[i];

            let mut j = i + 1;
            let mut acc_v = unsafe { vdupq_n_f64(0.0) };

            while j + 2 <= N {
                let lu_v = unsafe { vld1q_f64(self.lu.data.as_ptr().add(offset + j)) };
                let x_v = unsafe { vld1q_f64(x.data.as_ptr().add(j)) };
                unsafe { acc_v = vfmsq_f64(acc_v, lu_v, x_v) }
                j += 2;
            }

            unsafe { acc += vaddvq_f64(acc_v) }

            if j < N {
                acc -= self.lu[offset + j] * x[j];
            }

            x[i] = acc * self.lu[offset + i].recip();
        }

        x
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    #[cfg(feature = "f32")]
    pub fn solve(&self, residual: &VecF<N>) -> VecF<N> {
        let mut x = VecF::ZERO;

        let mut diag_recip: VecF<N> = crate::vecf!();
        for i in 0..N {
            let v = self.lu[i * N + i];
            diag_recip[i] = v.recip();
            // unsafe {
            //     let est = vrecpes_f32(v);
            //     diag_recip[i] = vrecpss_f32(v, est) * est;
            // }
        }

        for i in 0..N {
            let offset = i * N;
            let mut acc = residual[self.perm[i]];

            let mut j = 0;
            let mut acc_v = unsafe { vdupq_n_f32(0.0) };

            while j + 4 <= i {
                let lu_v = unsafe { vld1q_f32(self.lu.data.as_ptr().add(offset + j)) };
                let x_v = unsafe { vld1q_f32(x.data.as_ptr().add(j)) };
                unsafe { acc_v = vfmsq_f32(acc_v, lu_v, x_v) }
                j += 4;
            }

            unsafe { acc += vaddvq_f32(acc_v) }

            while j < i {
                acc -= self.lu[offset + j] * x[j];
                j += 1;
            }

            x[i] = acc;
        }

        for i in (0..N).rev() {
            let offset = i * N;
            let mut acc = x[i];

            let mut j = i + 1;
            // while j % 4 != 0 && j < N {
            //     acc -= self.lu[offset + j] * x[j];
            //     j += 1;
            // }

            let mut acc_v = unsafe { vdupq_n_f32(0.0) };

            while j + 4 <= N {
                let lu_v = unsafe { vld1q_f32(self.lu.data.as_ptr().add(offset + j)) };
                let x_v = unsafe { vld1q_f32(x.data.as_ptr().add(j)) };
                unsafe { acc_v = vfmsq_f32(acc_v, lu_v, x_v) }
                j += 4;
            }

            unsafe { acc += vaddvq_f32(acc_v) }

            while j < N {
                acc -= self.lu[offset + j] * x[j];
                j += 1
            }

            x[i] = acc * diag_recip[i];
        }

        x
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    #[cfg(not(feature = "f32"))]
    pub fn solve_in_place(&self, x: &mut VecF<N>) {
        let b = *x;

        for i in 0..N {
            let offset = i * N;
            let mut acc = b[self.perm[i]];

            let mut j = 0;
            let mut acc_v = unsafe { vdupq_n_f64(0.0) };

            while j + 2 <= i {
                let lu_v = unsafe { vld1q_f64(self.lu.data.as_ptr().add(offset + j)) };
                let x_v = unsafe { vld1q_f64(x.data.as_ptr().add(j)) };
                unsafe { acc_v = vfmsq_f64(acc_v, lu_v, x_v) }
                j += 2;
            }

            unsafe { acc += vaddvq_f64(acc_v) }

            if j < i {
                acc -= self.lu[offset + j] * x[j]
            }

            x[i] = acc;
        }

        for i in (0..N).rev() {
            let offset = i * N;
            let mut acc = x[i];

            let mut j = i + 1;
            let mut acc_v = unsafe { vdupq_n_f64(0.0) };

            while j + 2 <= N {
                let lu_v = unsafe { vld1q_f64(self.lu.data.as_ptr().add(offset + j)) };
                let x_v = unsafe { vld1q_f64(x.data.as_ptr().add(j)) };
                unsafe { acc_v = vfmsq_f64(acc_v, lu_v, x_v) }
                j += 2;
            }

            unsafe { acc += vaddvq_f64(acc_v) }

            if j < N {
                acc -= self.lu[offset + j] * x[j];
            }

            x[i] = acc * self.lu[offset + i].recip();
        }
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    #[cfg(feature = "f32")]
    pub fn solve_in_place(&self, x: &mut VecF<N>) {
        let b = *x;

        let mut diag_recip: VecF<N> = crate::vecf!();
        for i in 0..N {
            let v = self.lu[i * N + i].recip();
            diag_recip[i] = v;
            // unsafe {
            //     let est = vrecpes_f32(v);
            //     diag_recip[i] = vrecpss_f32(v, est) * est;
            // }
        }

        for i in 0..N {
            let offset = i * N;
            let mut acc = b[self.perm[i]];

            let mut j = 0;
            let mut acc_v = unsafe { vdupq_n_f32(0.0) };

            while j + 4 <= i {
                let lu_v = unsafe { vld1q_f32(self.lu.data.as_ptr().add(offset + j)) };
                let x_v = unsafe { vld1q_f32(x.data.as_ptr().add(j)) };
                unsafe { acc_v = vfmsq_f32(acc_v, lu_v, x_v) }
                j += 4;
            }

            unsafe { acc += vaddvq_f32(acc_v) }

            while j < i {
                acc -= self.lu[offset + j] * x[j];
                j += 1;
            }

            x[i] = acc;
        }

        for i in (0..N).rev() {
            let offset = i * N;
            let mut acc = x[i];

            let mut j = i + 1;
            // while j % 4 != 0 && j < N {
            //     acc -= self.lu[offset + j] * x[j];
            //     j += 1;
            // }
            let mut acc_v = unsafe { vdupq_n_f32(0.0) };

            while j + 4 <= N {
                let lu_v = unsafe { vld1q_f32(self.lu.data.as_ptr().add(offset + j)) };
                let x_v = unsafe { vld1q_f32(x.data.as_ptr().add(j)) };
                unsafe { acc_v = vfmsq_f32(acc_v, lu_v, x_v) }
                j += 4;
            }

            unsafe { acc += vaddvq_f32(acc_v) }

            while j < N {
                acc -= self.lu[offset + j] * x[j];
                j += 1;
            }

            x[i] = acc * diag_recip[i];
        }
    }
}

// =============================================================================
// Square only: Non-Neon
// =============================================================================

impl<const LEN: usize, const N: usize> LUMatrix<LEN, N> {
    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    pub fn decompose_square(&mut self, src: &Matrix<LEN, N>) -> bool {
        self.lu.data.copy_from_slice(&src.data);
        self.perm.data = core::array::from_fn(|i| i);

        for i in 0..N {
            let i_offset = i * N;

            // =================================================================
            // Find pivot
            // =================================================================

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

            // =================================================================
            // Swap rows
            // =================================================================

            if max_row != i {
                let row_max_start = max_row * N;
                let row_i = self.lu[i_offset..i_offset + N].as_mut_ptr();
                let row_m = self.lu[row_max_start..row_max_start + N].as_mut_ptr();
                unsafe { core::ptr::swap_nonoverlapping(row_i, row_m, N) }
                self.perm.swap(max_row, i);
            }

            // =================================================================
            // get multipliers & eliminate
            // =================================================================

            let pivot = self.lu[i_offset + i].recip();

            for j in i + 1..N {
                let (left, right) = self.lu.split_at_mut(j * N);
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
    #[cfg(not(target_feature = "neon"))]
    pub fn solve(&self, residual: &VecF<N>) -> VecF<N> {
        let mut x = VecF::ZERO;

        // --- Forward substitution: L ---
        for i in 0..N {
            let offset = i * N;
            let mut acc = residual[self.perm[i]];
            for j in 0..i {
                acc -= self.lu[offset + j] * x[j];
            }
            x[i] = acc;
        }

        // --- Back substitution: U ---
        for i in (0..N).rev() {
            let offset = i * N;
            let mut acc = x[i];
            for j in i + 1..N {
                acc -= self.lu[offset + j] * x[j];
            }
            x[i] = acc * self.lu[offset + i].recip();
        }

        x
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    pub fn solve_in_place(&self, x: &mut VecF<N>) {
        let b = *x;

        // Forward: L · y = P · b
        for i in 0..N {
            let offset = i * N;
            let mut acc = b[self.perm[i]];
            for j in 0..i {
                acc -= self.lu[offset + j] * x[j];
            }
            x[i] = acc;
        }

        // Back: U · x = y
        for i in (0..N).rev() {
            let offset = i * N;
            let mut acc = x[i];
            for j in i + 1..N {
                acc -= self.lu[offset + j] * x[j];
            }
            x[i] = acc * self.lu[offset + i].recip();
        }
    }

    /// Solve A·X = B for a matrix right-hand side B (N×N).
    #[inline(always)]
    pub fn solve_mat(&self, b: &Matrix<LEN, N>) -> Matrix<LEN, N> {
        let mut x = Matrix::ZERO;

        // Forward: L · Y = P · B
        for i in 0..N {
            let row_i  = i * N;
            let perm_i = self.perm[i] * N;
            for c in 0..N {
                x[row_i + c] = b[perm_i + c];
            }
            for j in 0..i {
                let l_ij  = self.lu[row_i + j];
                let row_j = j * N;
                for c in 0..N {
                    x[row_i + c] -= l_ij * x[row_j + c];
                }
            }
        }

        // Back: U · X = Y
        for i in (0..N).rev() {
            let row_i = i * N;
            for j in i + 1..N {
                let u_ij  = self.lu[row_i + j];
                let row_j = j * N;
                for c in 0..N {
                    x[row_i + c] -= u_ij * x[row_j + c];
                }
            }
            let u_ii_inv = self.lu[row_i + i].recip();
            for c in 0..N {
                x[row_i + c] *= u_ii_inv;
            }
        }

        x
    }
}

#[cfg(test)]
mod matrix_test {
    use super::*;
    use crate::{mat, vecf};
    use crate::Sample;

    #[test]
    fn matmul() {
        let m = mat!(4 =>
            1, 1, 1, 1,
            2, 2, 2, 2,
            3, 3, 3, 3,
            4, 4, 4, 4,
        );
        let v = vecf!(4 => 2, 2, 2, 2);
        let mul = &m * &v;
        let exp = vecf!(4 => 8, 16, 24, 32);
        assert_eq!(mul, exp);
        println!("{m:?}");
        println!("{mul:?}");
    }
}
