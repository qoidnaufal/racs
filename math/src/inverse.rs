use crate::lu::LUMatrix;
use crate::matrix::Matrix;
use crate::vector::VecF;

// =============================================================================
// Inverse
// 
// Woodbury:
//     (A + UCV)⁻¹        = A⁻¹ - A⁻¹U(C⁻¹ + VA⁻¹U)⁻¹VA⁻¹
//     (A + UC(V + ΔV))⁻¹ = A⁻¹ - A⁻¹U(C⁻¹ + (V + ΔV)A⁻¹U)⁻¹(V + ΔV)A⁻¹
// =============================================================================

impl<const LEN: usize, const N: usize> Matrix<LEN, N> {
    #[inline(always)]
    pub fn inverse(&self) -> Option<Self> {
        let mut lu = LUMatrix::INIT;
        if !lu.factorize_from(self) { return None }
        let inv = lu.solve_mat_generic(&Matrix::IDENTITY);
        Some(Self {
            data: inv.data
        })
    }

    #[inline(always)]
    pub fn invert_from(&mut self, src: &Matrix<LEN, N>) -> bool {
        let mut lu = LUMatrix::INIT;
        if !lu.factorize_from(src) { return false }
        let inv = lu.solve_mat_generic(&Matrix::IDENTITY);
        self.data = inv.data;
        true
    }

    #[inline(always)]
    pub fn solve(&self, p: &VecF<N>) -> VecF<N> {
        self * p
    }

    #[inline(always)]
    pub fn update_woodbury<
        const LEN2: usize, const ROW2: usize, const LEN3: usize
    >(
        &mut self,
        a0_inv: &Self,
        lu0: &LUMatrix<LEN, N>, 
        v: &Matrix<LEN2, ROW2, N>,
        c_inv: &Matrix<LEN3, ROW2>,
    ) {
        let u = v.transpose();
        
        let a_u = lu0.solve_mat_generic(&u);
        let a_v = lu0.solve_mat_by_column(&v);
        
        let inner = *c_inv + v.matmul(&a_u);
        let mut lu_inner = LUMatrix::INIT;
        if !lu_inner.factorize_from(&inner) { return }
        
        *self = a0_inv - lu_inner.solve_mat_by_column(&a_u).matmul(&a_v);
    }

    #[inline(always)]
    pub fn update_woodbury_v<
        const LEN2: usize, const ROW2: usize, const LEN3: usize
    >(
        &mut self,
        a0_inv: &Self,
        lu0: &LUMatrix<LEN, N>,
        v: &Matrix<LEN2, ROW2, N>,
        u: &Matrix<LEN2, N, ROW2>,
    ) {
        let a_u = lu0.solve_mat_generic(&u);
        let a_v = lu0.solve_mat_by_column(&v);

        let inner = Matrix::IDENTITY + v.matmul::<LEN3, _, _>(&a_u);
        let mut lu_inner = LUMatrix::INIT;
        if !lu_inner.factorize_from(&inner) { return }
        *self = a0_inv - lu_inner.solve_mat_by_column(&a_u).matmul(&a_v);
    }
}

