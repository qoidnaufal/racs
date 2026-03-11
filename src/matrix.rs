use crate::vector::VecF32;
use crate::vecf32;

#[derive(Clone, Copy)]
pub struct Matrix<const N: usize> {
    pub data: [[f32; N]; N]
}

impl<const N: usize> PartialEq for Matrix<N> {
    fn eq(&self, other: &Self) -> bool {
        self.data.as_flattened().iter()
            .zip(other.data.as_flattened())
            .all(|(a, b)| a == b)
    }
}

impl<const N: usize> std::ops::Index<usize> for Matrix<N> {
    type Output = [f32; N];

    fn index(&self, index: usize) -> &Self::Output {
        unsafe {
            self.data.get_unchecked(index)
        }
        // &self.data[index]
    }
}

impl<const N: usize> std::ops::IndexMut<usize> for Matrix<N> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        unsafe {
            self.data.get_unchecked_mut(index)
        }
        // &mut self.data[index]
    }
}

impl<const N: usize> std::ops::Mul<Self> for Matrix<N> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        let mut output = Self::ZERO;
        for i in 0..N {
            let dst = &mut output[i];
            let factor = &self[i];
            for j in 0..N {
                for k in 0..N {
                    dst[j] += factor[k] * rhs[k][j];
                }
            }
        }
        output
    }
}

impl<const N: usize> std::ops::Mul<VecF32<N>> for Matrix<N> {
    type Output = VecF32<N>;

    fn mul(self, rhs: VecF32<N>) -> Self::Output {
        let mut output = vecf32!();
        unsafe {
            for i in 0..N {
                *output.data.get_unchecked_mut(i) =
                    self.data.get_unchecked(i).iter()
                        .zip(&rhs.data)
                        .map(|(a, b)| a * b)
                        .sum()
            }
        }
        output
    }
}

impl<const N: usize> std::ops::Mul<[f32; N]> for Matrix<N> {
    type Output = [f32; N];

    fn mul(self, rhs: [f32; N]) -> Self::Output {
        let output = self * VecF32 { data: rhs };
        output.data
    }
}

impl<const N: usize> Matrix<N> {
    pub const ZERO: Self = Self { data: [[0f32; N]; N] };

    pub const IDENTITY: Self = {
        let mut data = [[0f32; N]; N];
        let mut i = 0;
        while i < N {
            data[i][i] = 1.0;
            i += 1;
        }
        Self { data }
    };

    pub fn map<R>(&self, f: impl FnMut([f32; N]) -> R) -> [R; N] {
        self.data.map(f)
    }

    pub fn scalar_mul(self, rhs: f32) -> Self {
        Self { data: self.data.map(|arr| arr.map(|val| val * rhs))
        }
    }

    pub fn scalar_add(self, rhs: f32) -> Self {
        Self {
            data: self.data.map(|arr| arr.map(|val| val + rhs))
        }
    }

    pub fn transpose(self) -> Self {
        let mut output = Self::ZERO;

        for i in 0..N {
            let dst = &mut output[i];
            for j in 0..N {
                dst[j] = self[j][i];
            }
        }

        output
    }

    // --- My original implementation ---
    // pub fn lu_decompose(&self) -> LUMatrix<N> {
    //     let mut u = *self;
    //     let mut l = Matrix::<N>::IDENTITY;

    //     for i in 0..N - 1 {
    //         let pivot = u[i][i];
    //         let row_i = u[i];

    //         for j in i + 1..N {
    //             let factor = u[j][i] / pivot;
    //             u[j][i] = factor;

    //             let row_j = &mut u[j];

    //             for k in i + 1..N {
    //                 row_j[k] -= factor * row_i[k];
    //             }
    //         }

    //         for k in 0..=i {
    //             let tmp = u[i + 1][k];
    //             u[i + 1][k] = l[i + 1][k];
    //             l[i + 1][k] = tmp;
    //         }
    //     }

    //     LUMatrix { l, u }
    // }

    const CHUNK: usize = 4;

    // --- Block Wise method ---
    pub fn lu_decompose(&self) -> LUMatrix<N> {
        let mut a = *self;
        let mut l = Self::IDENTITY;
        let mut u = Self::ZERO;

        let mut k = 0;

        while k < N {
            let end = (k + Self::CHUNK).min(N);

            // --- panel factorization ---
            for i in k..end {
                let pivot = a[i][i];
                for j in i + 1..N {
                    a[j][i] /= pivot;
                    for t in i + 1..end {
                        a[j][t] -= a[j][i] * a[i][t];
                    }
                }
            }

            // --- update trailing matrix ---
            for i in end..N {
                for j in end..N {
                    let mut sum = 0.0;
                    let row_i = &a[i];
                    for t in k..end {
                        sum += row_i[t] * a[t][j];
                    }
                    a[i][j] -= sum;
                }
            }

            k += Self::CHUNK;
        }

        // --- extract L and U ---
        for i in 0..N {
            u[i][i..N].copy_from_slice(&a[i][i..N]);
            l[i][..i].copy_from_slice(&a[i][..i]);
        }

        LUMatrix { l, u }
    }

    fn print_fmt(
        &self,
        len: usize,
        i: usize,
        j: usize,
        fmt: &mut std::fmt::Formatter<'_>
    ) -> std::fmt::Result {
        let val = self[i][j];
        let mut len = len + 3 - val.abs().log10() as usize;
        if val.is_sign_negative() { len -= 1 }
        if j == 0 { len -= 1 }
        write!(fmt, "{:len$}{val:.2}", "")
    }
}

#[derive(Clone, Copy)]
pub struct LUMatrix<const N: usize> {
    l: Matrix<N>,
    u: Matrix<N>,
}

impl<const N: usize> LUMatrix<N> {
    pub fn new(src: &Matrix<N>) -> Self {
        src.lu_decompose()
    }

    // LUx = rhs
    // Ly = rhs  -> y
    // Ux = y    -> x
    pub fn solve(&self, rhs: VecF32<N>) -> VecF32<N> {
        let y = self.l * rhs;
        self.u * y
    }
}

impl<const N: usize> PartialEq for LUMatrix<N> {
    fn eq(&self, other: &Self) -> bool {
        self.l == other.l && self.u == other.u
    }
}

impl<const N: usize> std::fmt::Debug for Matrix<N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let len = unsafe {
            self.data.as_flattened()
                .iter()
                .map(|val| val.abs().log10() as usize)
                .max()
                .unwrap_unchecked()
        };

        for i in 0..N {
            write!(f, "│")?;
            for j in 0..N { self.print_fmt(len, i, j, f)? }
            writeln!(f, "  │")?;
        }

        Ok(())
    }
}

impl<const N: usize> std::fmt::Debug for LUMatrix<N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let len_l = unsafe {
            self.l.data.as_flattened()
                .iter()
                .map(|val| val.abs().log10() as usize)
                .max()
                .unwrap_unchecked()
        };
        let len_u = unsafe {
            self.u.data.as_flattened()
                .iter()
                .map(|val| val.abs().log10() as usize)
                .max()
                .unwrap_unchecked()
        };

        for i in 0..N {
            write!(f, "│")?;
            for j in 0..N { self.l.print_fmt(len_l, i, j, f)? }
            write!(f, "  │")?;
            for j in 0..N { self.u.print_fmt(len_u, i, j, f)? }
            writeln!(f, "  │")?;
        }

        Ok(())
    }
}

// pub mod padded {
//     /// A cache padded matrix for better cache-hit
//     #[repr(align(16))]
//     #[derive(Clone, Copy)]
//     pub struct PaddedMatrix<const N: usize, const P: usize> {
//         pub data: [[f32; P]; P],
//     }

//     impl<const N: usize, const P: usize> std::fmt::Debug for PaddedMatrix<N, P> {
//         fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//             let len = unsafe {
//                 self.data.as_flattened()
//                     .iter()
//                     .map(|val| val.abs().log10() as usize)
//                     .max()
//                     .unwrap_unchecked()
//             };

//             for i in 0..N {
//                 write!(f, "│")?;
//                 for j in 0..N {
//                     let val = self.data[i][j];
//                     let mut len = len + 3 - val.abs().log10() as usize;
//                     if val.is_sign_negative() { len -= 1 }
//                     if j == 0 { len -= 1 }
//                     write!(f, "{:len$}{val:.2}", "")?;
//                 }
//                 writeln!(f, "  │")?;
//             }

//             Ok(())
//         }
//     }

//     impl<const N: usize, const P: usize> PaddedMatrix<N, P> {
//         pub const ZERO: Self = Self { data: [[0f32; P]; P] };

//         #[inline(always)]
//         pub const fn new() -> Self {
//             Self::ZERO
//         }

//         #[inline(always)]
//         pub const fn identity() -> Self {
//             let mut m = Self::ZERO;
//             let mut i = 0;
//             while i < N {
//                 m.data[i][i] = 1.0;
//                 i += 1;
//             }
//             m
//         }

//         /// In-place LU with partial pivoting, LAPACK-style combined storage.
//         /// Returns (LU, pivot indices).
//         pub fn lu_decompose(&self) -> PaddedLUMatrix<N, P> {
//             let mut a = *self;

//             // Compute one reciprocal per pivot column, multiply instead of divide
//             for k in 0..N {
//                 // --- pivot: find max in column k below diagonal ---
//                 let mut max_val = a.data[k][k].abs();
//                 let mut max_row = k;
//                 for i in k + 1..N {
//                     let v = a.data[i][k].abs();
//                     if v > max_val {
//                         max_val = v;
//                         max_row = i;
//                     }
//                 }

//                 if max_row != k {
//                     a.data.swap(max_row, k);
//                 }

//                 // --- compute multipliers using reciprocal ---
//                 let inv_pivot = a.data[k][k].recip();
//                 for i in k + 1..N {
//                     a.data[i][k] *= inv_pivot; // store multiplier in-place (L part)
//                 }

//                 // --- rank-1 update of trailing submatrix ---
//                 // Split borrows to avoid aliasing issues
//                 let (upper, lower) = a.data.split_at_mut(k + 1);
//                 let pivot_row = &upper[k];

//                 for row in lower[..N - k - 1].iter_mut() {
//                     let mult = row[k]; // already stored above
//                     // Update 4 elements at a time — compiler can auto-vectorize cleanly
//                     // because pivot_row and row are known non-aliasing slices
//                     let mut j = k + 1;
//                     while j + 4 <= P {
//                         row[j]     -= mult * pivot_row[j];
//                         row[j + 1] -= mult * pivot_row[j + 1];
//                         row[j + 2] -= mult * pivot_row[j + 2];
//                         row[j + 3] -= mult * pivot_row[j + 3];
//                         j += 4;
//                     }
//                     // handle remainder (j = 12 here, so this is a no-op with PADDED=12)
//                     while j < N {
//                         row[j] -= mult * pivot_row[j];
//                         j += 1;
//                     }
//                 }
//             }

//             // --- extract L and U from combined storage ---
//             let mut l = Self::identity();
//             let mut u = Self::ZERO;

//             for i in 0..N {
//                 // U: diagonal and above
//                 u.data[i][i..N].copy_from_slice(&a.data[i][i..N]);
//                 // L: strictly below diagonal (diagonal is 1s from identity)
//                 l.data[i][..i].copy_from_slice(&a.data[i][..i]);
//             }

//             PaddedLUMatrix { l, u }
//         }

//         pub fn lu_decompose2(&self) -> PaddedLUDecomp<N, P> {
//             let mut a = *self;
//             let mut perm: [usize; N] = core::array::from_fn(|i| i);

//             for k in 0..N {
//                 // Pivot: find max in column k at or below diagonal
//                 let mut max_val = a.data[k][k].abs();
//                 let mut max_row = k;
//                 for i in k + 1..N {
//                     let v = a.data[i][k].abs();
//                     if v > max_val {
//                         max_val = v;
//                         max_row = i;
//                     }
//                 }

//                 if max_row != k {
//                     a.data.swap(max_row, k);
//                     perm.swap(max_row, k);
//                 }

//                 // Compute multipliers
//                 let inv_pivot = a.data[k][k].recip();
//                 for i in k + 1..N {
//                     a.data[i][k] *= inv_pivot;
//                 }

//                 // Rank-1 update of trailing submatrix
//                 let (upper, lower) = a.data.split_at_mut(k + 1);
//                 let pivot_row = &upper[k];

//                 for row in lower[..N - k - 1].iter_mut() {
//                     let mult = row[k];
//                     let mut j = k + 1;
//                     while j + 4 <= P {
//                         row[j]     -= mult * pivot_row[j];
//                         row[j + 1] -= mult * pivot_row[j + 1];
//                         row[j + 2] -= mult * pivot_row[j + 2];
//                         row[j + 3] -= mult * pivot_row[j + 3];
//                         j += 4;
//                     }
//                     while j < N {
//                         row[j] -= mult * pivot_row[j];
//                         j += 1;
//                     }
//                 }
//             }

//             // Extract L and U from combined storage
//             let mut l = Self::identity();
//             let mut u = Self::ZERO;

//             for i in 0..N {
//                 u.data[i][i..N].copy_from_slice(&a.data[i][i..N]);
//                 l.data[i][..i].copy_from_slice(&a.data[i][..i]);
//             }

//             PaddedLUDecomp { l, u, perm }
//         }
//     }

//     pub struct PaddedLUMatrix<const N: usize, const P: usize> {
//         pub l: PaddedMatrix<N, P>,
//         pub u: PaddedMatrix<N, P>,
//     }

//     pub struct PaddedLUDecomp<const N: usize, const P: usize> {
//         pub l: PaddedMatrix<N, P>,
//         pub u: PaddedMatrix<N, P>,
//         /// perm[i] = original row index that ended up at row i after pivoting.
//         pub perm: [usize; N],
//     }

//     impl<const N: usize, const P: usize> PaddedLUDecomp<N, P> {
//         pub fn solve(&self, b: &[f32; N]) -> [f32; N] {
//             // Apply row permutation
//             let mut x = [0.0f32; N];
//             for i in 0..N {
//                 x[i] = b[self.perm[i]];
//             }

//             // Forward substitution: solve L*y = Pb (L is unit lower triangular)
//             for i in 0..N {
//                 for j in 0..i {
//                     x[i] -= self.l.data[i][j] * x[j];
//                 }
//             }

//             // Back substitution: solve U*x = y
//             for i in (0..N).rev() {
//                 for j in i + 1..N {
//                     x[i] -= self.u.data[i][j] * x[j];
//                 }
//                 x[i] /= self.u.data[i][i];
//             }

//             x
//         }
//     }
// }

#[cfg(test)]
mod matrix_test {
    use super::*;
    use crate::{mat, vecf32, grid};
    use crate::grid_matrix::*;
    // use padded::PaddedMatrix;

    #[test]
    fn mat_mul() {
        let m2a = mat!([1,2], [3,4]);
        let m2b = mat!([5,6], [7,8]);
        let mul = m2a * m2b;
        assert_eq!(mul, mat!([1*5 + 2*7, 1*6 + 2*8], [3*5 + 4*7, 3*6 + 4*8]));

        let mat = mat!([1,2,3], [1,2,3], [1,2,3]);
        let vec = vecf32!(1,2,3);
        let mul = mat * vec;
        assert_eq!(mul, vecf32!(14, 14, 14));
    }

    #[test]
    fn grid_mat_mul() {
        let m2a = grid!((2) => 1, 2, 3, 4);
        let m2b = grid!((2) => 5, 6, 7, 8);
        let mul = m2a * m2b;
        assert_eq!(mul, grid!((2) => 1*5 + 2*7, 1*6 + 2*8, 3*5 + 4*7, 3*6 + 4*8));

        let mat = grid!((3) => 1, 2, 3, 1, 2, 3, 1, 2, 3);
        let vec = vecf32!(1, 2, 3);
        let mul = mat * vec;
        assert_eq!(mul, vecf32!(14, 14, 14));
    }

    #[test]
    fn decompose() {
        let mx = mat!([2,-1,-2], [-4,6,3], [-4,-2,8]);
        let l = mat!([1,0,0], [-2,1,0], [-2,-1,1]);
        let u = mat!([2,-1,-2], [0,4,-1], [0,0,3]);
        let lu = mx.lu_decompose();
        println!("{lu:?}");
        assert_eq!(lu.l, l);
        assert_eq!(lu.u, u);

        let og = l * u;
        assert_eq!(og, mx);
        println!("{:?}", l * u);
    }

    #[test]
    fn grid_decompose() {
        let mx = grid!((3) =>
             2.0, -1.0, -2.0,
            -4.0,  6.0,  3.0,
            -4.0, -2.0,  8.0,
        );
        // println!("{mat3:?}");
        let lu = mx.lu_decompose();
        let res = lu.solve(&vecf32!(8,-27,4));
        let expected = vecf32!(6,-2,3);
        assert_eq!(res, expected)
    }

    #[test]
    fn mat_rotate() {
        let mat = mat!([0.0, 1.0, 2.0], [3.0, 4.0, 5.0], [6.0, 7.0, 8.0]);
        let rot = mat!([0.0, 3.0, 6.0], [1.0, 4.0, 7.0], [2.0, 5.0, 8.0]);
        assert_eq!(mat.transpose(), rot);
    }
}

#[cfg(test)]
mod stress {
    use super::*;
    use crate::{mat, grid, pad};
    use crate::grid_matrix::*;
    use crate::padded_matrix::*;

    const M: usize = 11;
    const ITER: usize = 1000;

    fn chunk(name: &str, print: bool, f: impl Fn(&Matrix<M>) -> LUMatrix<M>) {
        let mat = mat!(
            [8, 9, 2, 6, 9, 3, 6, 5, 2, 1, 2],
            [5, 8, 0, 4, 1, 4, 6, 8, 7, 2, 5],
            [7, 5, 7, 7, 7, 1, 6, 9, 9, 4, 9],
            [0, 0, 1, 9, 1, 6, 4, 3, 4, 2, 8],
            [8, 0, 6, 8, 3, 9, 2, 3, 8, 6, 5],
            [6, 2, 5, 2, 3, 0, 2, 4, 2, 5, 1],
            [7, 1, 0, 3, 3, 1, 5, 2, 9, 9, 7],
            [8, 2, 4, 8, 8, 8, 6, 3, 0, 4, 5],
            [2, 2, 0, 0, 0, 7, 9, 3, 3, 5, 4],
            [8, 8, 0, 1, 4, 9, 7, 1, 1, 2, 6],
            [5, 9, 8, 1, 0, 4, 1, 0, 5, 5, 2]
        );

        if print { println!("\ndecomposing {M}x{M} Matrix with {ITER} iterations:\n\n{mat:?}") }

        let total_time = (0..ITER).map(|_| {
            let start = std::time::Instant::now();
            let _lu = f(&mat);
            start.elapsed()
        }).sum::<std::time::Duration>();
        let avg = total_time / ITER as u32;
        println!("{name} => total time: {total_time:?} => avg: {avg:?}");
    }

    fn padded(name: &str, f: impl Fn(&PaddedMatrix<M, 12>) -> PaddedLU<M, 12>) {
        let mat = pad!(11 =>
            8, 9, 2, 6, 9, 3, 6, 5, 2, 1, 2,
            5, 8, 0, 4, 1, 4, 6, 8, 7, 2, 5,
            7, 5, 7, 7, 7, 1, 6, 9, 9, 4, 9,
            0, 0, 1, 9, 1, 6, 4, 3, 4, 2, 8,
            8, 0, 6, 8, 3, 9, 2, 3, 8, 6, 5,
            6, 2, 5, 2, 3, 0, 2, 4, 2, 5, 1,
            7, 1, 0, 3, 3, 1, 5, 2, 9, 9, 7,
            8, 2, 4, 8, 8, 8, 6, 3, 0, 4, 5,
            2, 2, 0, 0, 0, 7, 9, 3, 3, 5, 4,
            8, 8, 0, 1, 4, 9, 7, 1, 1, 2, 6,
            5, 9, 8, 1, 0, 4, 1, 0, 5, 5, 2,
        );
        let total_time = (0..M).map(|_| {
            let start = std::time::Instant::now();
            let _lu = f(&mat);
            start.elapsed()
        }).sum::<std::time::Duration>();
        let avg = total_time / 1000;
        println!("{name} => total time: {total_time:?} => avg: {avg:?}");
    }

    fn grid_mat(name: &str, print: bool, f: impl Fn(&GridMatrix<M, 9>) -> LUDecomp<M, 9>) {
        let mat = grid!((11) =>
            8, 9, 2, 6, 9, 3, 6, 5, 2, 1, 2,
            5, 8, 0, 4, 1, 4, 6, 8, 7, 2, 5,
            7, 5, 7, 7, 7, 1, 6, 9, 9, 4, 9,
            0, 0, 1, 9, 1, 6, 4, 3, 4, 2, 8,
            8, 0, 6, 8, 3, 9, 2, 3, 8, 6, 5,
            6, 2, 5, 2, 3, 0, 2, 4, 2, 5, 1,
            7, 1, 0, 3, 3, 1, 5, 2, 9, 9, 7,
            8, 2, 4, 8, 8, 8, 6, 3, 0, 4, 5,
            2, 2, 0, 0, 0, 7, 9, 3, 3, 5, 4,
            8, 8, 0, 1, 4, 9, 7, 1, 1, 2, 6,
            5, 9, 8, 1, 0, 4, 1, 0, 5, 5, 2,
        );
        if print { println!("\ndecomposing {M}x{M} Matrix with {ITER} iterations:\n\n{mat:?}") }
        let total_time = (0..M).map(|_| {
            let start = std::time::Instant::now();
            let _lu = f(&mat);
            start.elapsed()
        }).sum::<std::time::Duration>();
        let avg = total_time / 1000;
        println!("{name} => total time: {total_time:?} => avg: {avg:?}");
    }

    #[test]
    fn stress() {
        grid_mat("grid", true, |m| m.lu_decompose());
        padded("padded_1", |m| m.lu_factor());
        // chunk("chunk", false, |m| m.lu_decompose());
    }
}
