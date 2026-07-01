use crate::matrix::Matrix;
use crate::vector::VecF;
use crate::traits::Container;
use super::heap_matrix::HeapMatrix;
use super::heap_lu::HeapLU;

// =============================================================================
// Woodbury:
//     (A + UCV)⁻¹ = A⁻¹ - A⁻¹U(C⁻¹ + VA⁻¹U)⁻¹VA⁻¹
// =============================================================================

#[derive(Debug)]
pub struct HeapWoodbury<const NUM_A: usize, const NUM_C: usize> {
    pub a_inv: HeapLU<NUM_A>,
    pub u: HeapMatrix<NUM_A, NUM_C>,
    pub v: HeapMatrix<NUM_C, NUM_A>,
    pub c_inv: HeapMatrix<NUM_C>,

    a_u: HeapMatrix<NUM_A, NUM_C>,
    c_vau: HeapLU<NUM_C>,
    v_au: HeapMatrix<NUM_C>,
}

impl<const NUM_A: usize, const NUM_C: usize> HeapWoodbury<NUM_A, NUM_C> {
    pub fn new() -> Self {
        Self {
            a_inv: HeapLU::new(),
            u: HeapMatrix::zero(),
            v: HeapMatrix::zero(),
            c_inv: HeapMatrix::zero(),

            a_u: HeapMatrix::zero(),
            c_vau: HeapLU::new(),
            v_au: HeapMatrix::zero(),
        }
    }

    /// In most cases, this will be called once at the initialization.
    /// Make sure [`a`](Self::a) is already set, otherwise this won't work.
    pub fn prepare<U, V>(&mut self, u: &U, v: &V)
    where
        U: Container<NUM_A, NUM_C>,
        V: Container<NUM_C, NUM_A>,
    {
        self.u.copy_from_container(u);
        self.v.copy_from_container(v);
    }

    #[inline]
    pub fn initialize(&mut self) -> bool {
        if !self.a_inv.factorize() { return false }
        self.a_inv.solve_mat_into(&self.u, &mut self.a_u);
        self.v.mat_mul_into(&self.a_u, &mut self.v_au);
        true
    }

    pub fn update_c_inv(&mut self, val: f64, idx: usize) {
        self.c_inv[idx] = val;
    }

    #[inline]
    pub fn solve_vec_into(
        &mut self,
        b: &VecF<NUM_A>,
        res: &mut VecF<NUM_A>,
    ) -> bool
    {
        self.c_inv.mat_add_into(&self.v_au, &mut self.c_vau.matrix);
        if !self.c_vau.factorize() { return false }
        let x0 = self.a_inv.solve_vec(b);
        let mut v_x0 = VecF::ZERO;
        self.v.mat_vec_mul_into(&x0, &mut v_x0);
        let x1 = self.c_vau.solve_vec(&v_x0);
        x0.sub_mat_vec_mul_into(&self.a_u, &x1, res);
        true
    }

    #[inline]
    pub fn solve_mat_into<
        const NUM_C_X_COL2: usize,
        const NUM_A_X_COL2: usize,
        const COL2: usize,
        B,
        DST,
    >(
        &mut self,
        b: &B,
        res: &mut DST,
    ) -> bool
    where
        B: Container<NUM_A, COL2>,
        DST: Container<NUM_A, COL2>,
    {
        self.c_inv.mat_add_into(&self.v_au, &mut self.c_vau.matrix);
        if !self.c_vau.factorize() { return false }
        let y: Matrix<NUM_A_X_COL2, NUM_A, COL2> = self.a_inv.solve_mat(b);
        let mut vy: Matrix<NUM_C_X_COL2, NUM_C, COL2> = Matrix::ZERO;
        self.v.mat_mul_into(&y, &mut vy);
        let x = self.c_vau.solve_mat::<NUM_C_X_COL2, _, _>(&vy);
        y.sub_mat_mul_into(&self.a_u, &x, res);
        true
    }
}

// =============================================================================
// Index & IndexMut
// =============================================================================

impl<const N: usize, const C: usize> core::ops::Index<usize> for HeapWoodbury<N, C> {
    type Output = f64;

    fn index(&self, index: usize) -> &Self::Output {
        unsafe { &*self.a_inv.matrix.ptr(index) }
    }
}

impl<const N: usize, const C: usize> core::ops::IndexMut<usize> for HeapWoodbury<N, C> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        unsafe { &mut *self.a_inv.matrix.ptr_mut(index) }
    }
}
