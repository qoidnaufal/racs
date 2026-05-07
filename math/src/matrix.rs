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
        debug_assert_eq!(LEN, COL * ROW);
        let mut out = Matrix::<LEN, COL, ROW>::ZERO;
        for r in 0..ROW {
            for c in 0..COL {
                out[c * ROW + r] = self[r * COL + c];
            }
        }
        out
    }

    #[inline(always)]
    pub fn matmul<
        const LEN3: usize,
        const LEN2: usize,
        const COL2: usize,
    >(&self, rhs: &Matrix<LEN2, COL, COL2>) -> Matrix<LEN3, ROW, COL2> {
        let mut result: Matrix<LEN3, ROW, COL2> = crate::mat!();
        for i in 0..ROW {
            // let row = &self[i * COL..i * COL + COL];
            for j in 0..COL2 {
                let mut sum = 0.0;
                for k in 0..COL {
                    // let a_val = row[k];
                    let a_val = self[i * COL + k];
                    let b_val = rhs[k * COL2 + j];
                    sum += a_val * b_val;
                }
                result[i * COL2 + j] = sum;
            }
        }
        result
    }

    #[inline(always)]
    pub fn matmul_into<
        const LEN3: usize,
        const LEN2: usize,
        const COL2: usize,
    >(&self, rhs: &Matrix<LEN2, COL, COL2>, result: &mut Matrix<LEN3, ROW, COL2>) {
        for i in 0..ROW {
            for j in 0..COL2 {
                let mut sum = 0.0;
                for k in 0..COL {
                    let a_val = self[i * COL + k];
                    let b_val = rhs[k * COL2 + j];
                    sum += a_val * b_val;
                }
                result[i * COL2 + j] = sum;
            }
        }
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
}
