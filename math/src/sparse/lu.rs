use crate::utils::Perm;
use super::matrix::CSRMatrix;

pub struct SparseLU<const N: usize> {
    matrix: CSRMatrix<N>,
    perm: Perm<N>
}

impl<const N: usize> SparseLU<N> {
    #[inline(always)]
    pub fn factorize(&mut self) -> Result<(), Singular> {
        for i in 0..N {
            unsafe {
                let mut max_val = self.matrix.get_unchecked(i, i);
                let mut max_row = i;

                for j in i + 1..N {
                    let v = self.matrix.get_unchecked(j, i).abs();
                    if v > max_val {
                        max_val = v;
                        max_row = j;
                    }
                }

                if max_val < 1e-12 { return Err(Singular) }

                if max_row != i {
                }
            }
        }

        Ok(())
    }
}

// =============================================================================
// Errors
// =============================================================================

#[derive(Debug)]
pub struct Singular;

impl core::fmt::Display for Singular {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Matrix is Singular")
    }
}

impl core::error::Error for Singular {}
