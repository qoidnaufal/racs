use crate::utils::Perm;
use super::csr::CSRMatrix;

#[allow(unused)]
pub struct SparseLU<const N: usize> {
    matrix: CSRMatrix<N>,
    perm: Perm<N>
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
