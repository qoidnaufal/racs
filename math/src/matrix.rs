use core::arch::aarch64::*;
use crate::vector::VecF;

// =============================================================================
// Matrix
// =============================================================================

/// A row-major matrix with `ROW` rows and `COL` columns, stored in flat array.
/// `LEN` must equal `ROW * COL`. `COL` defaults to `ROW` for square matrices.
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
    pub data: [f64; LEN],
}

// =============================================================================
// General impl (any ROW x COL)
// =============================================================================

impl<const LEN: usize, const ROW: usize, const COL: usize> Matrix<LEN, ROW, COL> {
    pub const ZERO: Self = Self { data: [0.0; LEN] };

    #[inline(always)]
    pub fn from_flat(src: &[f64]) -> Self {
        debug_assert_eq!(src.len(), LEN, "from_flat: expected ROW*COL elements");
        let mut m = Self::ZERO;
        m.data.copy_from_slice(src);
        m
    }

    #[inline(always)]
    pub const fn get(&self, r: usize, c: usize) -> f64 {
        self.data[r * COL + c]
    }

    #[inline(always)]
    pub const fn get_mut(&mut self, r: usize, c: usize) -> &mut f64 {
        &mut self.data[r * COL + c]
    }

    #[inline(always)]
    pub fn add(&mut self, r: usize, c: usize, val: f64) {
        self.data[r * COL + c] += val;
    }

    #[inline(always)]
    pub fn sub(&mut self, r: usize, c: usize, val: f64) {
        self.data[r * COL + c] -= val;
    }

    #[inline(always)]
    pub fn row_slice(&self, r: usize) -> &[f64] {
        &self.data[r * COL..(r + 1) * COL]
    }

    #[inline(always)]
    pub fn row_slice_mut(&mut self, r: usize) -> &mut [f64] {
        &mut self.data[r * COL..(r + 1) * COL]
    }

    #[inline(always)]
    pub fn split_at_mut(&mut self, mid: usize) -> (&mut [f64], &mut [f64]) {
        unsafe { self.data.split_at_mut_unchecked(mid) }
    }

    #[inline(always)]
    pub fn rows(&self) -> core::slice::ChunksExact<'_, f64> {
        self.data.chunks_exact(COL)
    }

    #[inline(always)]
    pub fn rows_mut(&mut self) -> core::slice::ChunksExactMut<'_, f64> {
        self.data.chunks_exact_mut(COL)
    }

    #[inline(always)]
    pub fn transpose(&self) -> Matrix<LEN, COL, ROW> {
        let mut out = Matrix::<LEN, COL, ROW>::ZERO;

        for r_tile in (0..ROW).step_by(8) {
            for c_tile in (0..COL).step_by(8) {
                let r_end = (r_tile + 8).min(ROW);
                let c_end = (c_tile + 8).min(COL);

                for r in r_tile..r_end {
                    let r_offset = r * COL;
                    for c in c_tile..c_end {
                        out[c * ROW + r] = self[r_offset + c];
                    }
                }
            }
        }
        out
    }

    #[inline(always)]
    pub fn partition_from<
        const LEN2: usize,
        const ROW2: usize,
        const COL2: usize
    >(
        &mut self,
        src: &Matrix<LEN2, ROW2, COL2>,
        row_start: usize,
        column_start: usize,
    ) {
        for i in 0..ROW {
            let src_offset = (row_start + i) * COL2 + column_start;
            let src_row = &src[src_offset..src_offset + COL];

            let dst_offset = i * COL;
            let dst_row = &mut self[dst_offset..dst_offset + COL];

            unsafe {
                core::ptr::copy_nonoverlapping(src_row.as_ptr(), dst_row.as_mut_ptr(), COL);
            }
        }
    }

    #[inline(always)]
    pub fn matmul<
        const LEN3: usize,
        const LEN2: usize,
        const COL2: usize,
    >(&self, rhs: &Matrix<LEN2, COL, COL2>) -> Matrix<LEN3, ROW, COL2> {
        let mut result: Matrix<LEN3, ROW, COL2> = crate::mat!();
        for i in 0..ROW {
            for k in 0..COL {
                let a_val = self[i * COL + k];
                for j in 0..COL2 {
                    let b_val = rhs[k * COL2 + j];
                    result[i * COL2 + j] += a_val * b_val;
                }
            }
        }
        result
    }

    #[inline(always)]
    pub fn matmul_into<
        const LEN3: usize,
        const LEN2: usize,
        const COL2: usize,
    >(
        &self,
        rhs: &Matrix<LEN2, COL, COL2>,
        result: &mut Matrix<LEN3, ROW, COL2>,
    ) {
        *result = crate::mat!();
        for i in 0..ROW {
            for k in 0..COL {
                let a_val = self[i * COL + k];
                for j in 0..COL2 {
                    let b_val = rhs[k * COL2 + j];
                    result[i * COL2 + j] += a_val * b_val;
                }
            }
        }
    }

    // #[inline(always)]
    // #[cfg(target_feature = "neon")]
    // pub fn matmul<
    //     const LEN3: usize,
    //     const LEN2: usize,
    //     const COL2: usize,
    // >(&self, rhs: &Matrix<LEN2, COL, COL2>) -> Matrix<LEN3, ROW, COL2> {
    //     let mut result: Matrix<LEN3, ROW, COL2> = crate::mat!();
    //     for i in 0..ROW {
    //         let i_offset = i * COL2;
    //         let res_ptr = result[i_offset..i_offset + COL2].as_mut_ptr();
    //         for k in 0..COL {
    //             let a_val = self[i * COL + k];
    //             let a_v = unsafe { vdupq_n_f64(a_val) };

    //             let k_offset = k * COL2;
    //             let rhs_ptr = rhs[k_offset..k_offset + COL2].as_ptr();

    //             let mut j = 0;
    //             while j + 4 <= COL2 {
    //                 unsafe {
    //                     let b_v = vld1q_f64_x2(rhs_ptr.add(j));
    //                     let res_v = vld1q_f64_x2(res_ptr.add(j));
    //                     let mul = float64x2x2_t(
    //                         vfmaq_f64(res_v.0, b_v.0, a_v),
    //                         vfmaq_f64(res_v.1, b_v.1, a_v),
    //                     );
    //                     vst1q_f64_x2(res_ptr.add(j), mul);
    //                 }
    //                 j += 4
    //             }

    //             while j < COL2 {
    //                 unsafe {
    //                     *res_ptr.add(j) += a_val * *rhs_ptr.add(j)
    //                 }
    //                 j += 1;
    //             }
    //         }
    //     }
    //     result
    // }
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
    type Output = f64;
    #[inline(always)]
    fn index(&self, index: usize) -> &f64 {
        unsafe { self.data.get_unchecked(index) }
    }
}

impl<const LEN: usize, const ROW: usize, const COL: usize> core::ops::IndexMut<usize>
    for Matrix<LEN, ROW, COL>
{
    #[inline(always)]
    fn index_mut(&mut self, index: usize) -> &mut f64 {
        unsafe { self.data.get_unchecked_mut(index) }
    }
}

impl<const LEN: usize, const ROW: usize, const COL: usize>
    core::ops::Index<core::ops::Range<usize>> for Matrix<LEN, ROW, COL>
{
    type Output = [f64];
    #[inline(always)]
    fn index(&self, index: core::ops::Range<usize>) -> &[f64] {
        unsafe { self.data.get_unchecked(index) }
    }
}

impl<const LEN: usize, const ROW: usize, const COL: usize>
    core::ops::IndexMut<core::ops::Range<usize>> for Matrix<LEN, ROW, COL>
{
    #[inline(always)]
    fn index_mut(&mut self, index: core::ops::Range<usize>) -> &mut [f64] {
        unsafe { self.data.get_unchecked_mut(index) }
    }
}

// =============================================================================
// IntoIterator
// =============================================================================

impl<'a, const LEN: usize, const ROW: usize, const COL: usize> IntoIterator
    for &'a Matrix<LEN, ROW, COL>
{
    type Item = &'a [f64];
    type IntoIter = core::slice::ChunksExact<'a, f64>;
    fn into_iter(self) -> Self::IntoIter {
        self.rows()
    }
}

impl<'a, const LEN: usize, const ROW: usize, const COL: usize> IntoIterator
    for &'a mut Matrix<LEN, ROW, COL>
{
    type Item = &'a mut [f64];
    type IntoIter = core::slice::ChunksExactMut<'a, f64>;
    fn into_iter(self) -> Self::IntoIter {
        self.rows_mut()
    }
}

// =============================================================================
// Matmul: Matrix x Vec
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
            .sum::<f64>();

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
        let mul = &m * &v;
        let exp = vecf!(4 => 8, 16, 24, 32);
        assert_eq!(mul, exp);
        println!("{m:?}");
        println!("{mul:?}");
    }

    #[test]
    fn partition() {
        let src = mat!(4 =>
            1, 1, 1, 1,
            2, 2, 2, 2,
            3, 3, 3, 3,
            4, 4, 4, 4,
        );
        let mut dst: Matrix<9, 3> = mat!();
        dst.partition_from(&src, 1, 1);
        println!("{dst:?}");
    }
}
