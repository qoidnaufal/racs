use crate::lu::LUMatrix;
use crate::matrix::Matrix;
use crate::vector::VecF;

// =============================================================================
// Woodbury:
//     (A + UCV)⁻¹        = A⁻¹ - A⁻¹U(C⁻¹ + VA⁻¹U)⁻¹VA⁻¹
//     (A + UC(V + ΔV))⁻¹ = A⁻¹ - A⁻¹U(C⁻¹ + (V + ΔV)A⁻¹U)⁻¹(V + ΔV)A⁻¹
// =============================================================================

#[derive(Debug)]
pub struct WoodburyCache<
    const LEN_A: usize, const N: usize,
    const LEN_UV: usize, const K: usize,
    const LEN_C: usize,
> {
    pub a0: LUMatrix<LEN_A, N>,
    /// (C⁻¹ + VA⁻¹U)⁻¹
    pub m_lu: LUMatrix<LEN_C, K>,
    /// A⁻¹U
    pub a_u: Matrix<LEN_UV, N, K>,
    pub c_inv: Matrix<LEN_C, K>,
    pub v: Matrix<LEN_UV, K, N>,
    pub is_dirty: bool,
}

impl<
    const LEN_A: usize, const N: usize,
    const LEN_UV: usize, const K: usize,
    const LEN_C: usize,
> WoodburyCache<LEN_A, N, LEN_UV, K, LEN_C> {
    pub const INIT: Self = Self {
        a0: LUMatrix::INIT,
        m_lu: LUMatrix::INIT,
        a_u: Matrix::ZERO,
        c_inv: Matrix::ZERO,
        v: Matrix::ZERO,
        is_dirty: true,
    };

    #[inline(always)]
    /// In most cases, this will be called once at the initialization.
    /// Make sure a0 is already set, otherwise this won't work.
    /// # Usage
    /// Use this if you plan to update through c & v, otherwise use [`prepare_uv`](Self::prepare_uv)
    pub fn prepare_u(&mut self, u: &Matrix<LEN_UV, N, K>) {
        self.a0.factorize();
        self.a_u = self.a0.solve_mat_generic(u);
    }

    #[inline(always)]
    /// In most cases, this will be called once at the initialization.
    /// Make sure a0 is already set, otherwise this won't work.
    /// # Usage
    /// Use this if you plan to update only through c, otherwise use [`prepare_u`](Self::prepare_u)
    pub fn prepare_uv(&mut self, u: &Matrix<LEN_UV, N, K>, v: &Matrix<LEN_UV, K, N>) {
        self.a0.factorize();
        self.a_u = self.a0.solve_mat_generic(u);
        self.v = *v;
    }

    #[inline(always)]
    /// c_inv is diagonal matrix where `VAR <= K` and `offset + VAR <= K`
    pub fn update_c_inv<
        const LEN_VAR: usize,
        const VAR: usize
    >(
        &mut self,
        c_inv: &Matrix<LEN_VAR, VAR>,
        offset: usize
    ) {
        debug_assert!(offset + VAR <= K);
        for i in 0..VAR {
            let lhs_row = (i + offset) * K;
            let rhs_row = i * VAR;
            unsafe {
                core::ptr::copy_nonoverlapping(
                    c_inv.data.as_ptr().add(rhs_row),
                    self.c_inv.data.as_mut_ptr().add(lhs_row + offset),
                    VAR
                );
            }
        }
        self.is_dirty = true;
    }

    #[inline(always)]
    /// v is a rectangular matrix where `VAR <= K` and `offset + VAR <= K`
    pub fn update_v<
        const LEN_VAR: usize,
        const VAR: usize
    >(
        &mut self,
        v: &Matrix<LEN_VAR, VAR, N>,
        offset: usize
    ) {
        debug_assert!(offset + VAR <= K);
        for i in 0..VAR {
            let lhs_row = (i + offset) * N;
            let rhs_row = i * N;
            unsafe {
                core::ptr::copy_nonoverlapping(
                    v.data.as_ptr().add(rhs_row),
                    self.v.data.as_mut_ptr().add(lhs_row),
                    N
                );
            }
        }
        self.is_dirty = true;
    }

    #[inline(always)]
    pub fn solve_vec(&mut self, rhs: &VecF<N>) -> Option<VecF<N>> {
        if self.is_dirty {
            self.m_lu.matrix = self.c_inv + self.v.matmul(&self.a_u);
            if !self.m_lu.factorize() { return None }
            self.is_dirty = false;
        }

        let x0 = self.a0.solve(rhs);
        let va_rhs = self.v * x0;
        let x1 = self.a_u * self.m_lu.solve(&va_rhs);
        Some(x0 - x1)
    }

    #[inline(always)]
    /// to solve J*K⁻¹
    pub fn solve_mat_by_column<
        const LEN_K_ROW2: usize,
        const LEN_2: usize,
        const ROW_2: usize
    >(
        &mut self,
        rhs: &Matrix<LEN_2, ROW_2, N>
    ) -> Option<Matrix<LEN_2, ROW_2, N>> {
        if self.is_dirty {
            self.m_lu.matrix = self.c_inv + self.v.matmul(&self.a_u);
            if !self.m_lu.factorize() { return None }
            self.is_dirty = false;
        }
        let x0 = self.a0.solve_mat_by_column(rhs);
        let va_rhs = self.v.matmul::<LEN_K_ROW2, _, _>(&x0.transpose());
        let arg = self.m_lu.solve_mat_generic(&va_rhs);
        let x1 = self.a_u.matmul(&arg);
        Some(x0 - x1.transpose())
    }
}

impl<
    const LEN_A: usize, const N: usize,
    const LEN_UV: usize, const K: usize,
    const LEN_C: usize,
> core::ops::Index<usize> for WoodburyCache<LEN_A, N, LEN_UV, K, LEN_C> {
    type Output = f64;
    fn index(&self, index: usize) -> &Self::Output {
        unsafe {
            self.a0.matrix.data.get_unchecked(index)
        }
    }
}

impl<
    const LEN_A: usize, const N: usize,
    const LEN_UV: usize, const K: usize,
    const LEN_C: usize,
> core::ops::IndexMut<usize> for WoodburyCache<LEN_A, N, LEN_UV, K, LEN_C> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        unsafe {
            self.a0.matrix.data.get_unchecked_mut(index)
        }
    }
}

// =============================================================================
// LU Woodbury
// =============================================================================

impl<const LEN: usize, const N: usize> LUMatrix<LEN, N> {
    #[inline(always)]
    /// # Woodbury Identity
    /// (A + UCV)⁻¹p = (A⁻¹)p - (A⁻¹U(C⁻¹ + VA⁻¹U)⁻¹VA⁻¹)p
    /// 
    /// # Breakdown
    /// x0   = `A_lu * p`
    /// Au   = `A_lu * U`
    /// M_lu = (C⁻¹ + VA⁻¹U)⁻¹      = `(C⁻¹ + VAu)⁻¹`
    /// w    = VA⁻¹p = V * A_lu * p = `Vx0`
    /// x1   = Au * M_lu * VA⁻¹p    = Au * M_lu * Vx0 = `Au * M_lu * w`
    /// res  = `x0 - x1`
    /// 
    pub fn solve_vec_with_woodbury<
        const LEN_U: usize,
        const K: usize,
        const LEN_C: usize
    >(
        &self,
        rhs: &VecF<N>,
        u: &Matrix<LEN_U, N, K>,
        v: &Matrix<LEN_U, K, N>,
        c_inv: &Matrix<LEN_C, K>,
    ) -> VecF<N> {
        let x0 = self.solve(rhs);

        let a_u = self.solve_mat_generic(u); 
        let m = c_inv + v.matmul(&a_u);
        let mut m_lu = LUMatrix::INIT;
        if !m_lu.factorize_from(&m) { return x0 }

        let w = v * x0;
        let x1 = a_u * m_lu.solve(&w);

        x0 - x1
    }
}

// =============================================================================
// Matrix Inverse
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
        const LEN3: usize,
        const LEN2: usize,
        const ROW2: usize,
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
        const LEN3: usize,
        const LEN2: usize,
        const ROW2: usize,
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

