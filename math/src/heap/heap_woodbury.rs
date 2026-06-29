use super::heap_matrix::HeapMatrix;
use super::heap_matrix::HeapVector;
use super::heap_lu::HeapLU;

// =============================================================================
// Woodbury:
//     (A + UCV)⁻¹ = A⁻¹ - A⁻¹U(C⁻¹ + VA⁻¹U)⁻¹VA⁻¹
// =============================================================================

#[derive(Debug)]
pub struct HeapWoodbury<const N: usize, const C: usize> {
    pub a_inv: HeapLU<N>,
    pub u: HeapMatrix<N, C>,
    pub v: HeapMatrix<C, N>,
    pub c_inv: HeapMatrix<C>,

    a_u: HeapMatrix<N, C>,
    c_vau: HeapLU<C>,
    v_au: HeapMatrix<C>,
    c_vau_v: HeapMatrix<C, N>,

    i_au_c_vau_v: HeapMatrix<N>,
    tmp_x1: HeapVector<N>,
}

impl<const N: usize, const C: usize> HeapWoodbury<N, C> {
    pub fn new() -> Self {
        Self {
            a_inv: HeapLU::new(),
            u: HeapMatrix::zero(),
            v: HeapMatrix::zero(),
            c_inv: HeapMatrix::zero(),

            a_u: HeapMatrix::zero(),
            c_vau: HeapLU::new(),
            v_au: HeapMatrix::zero(),
            c_vau_v: HeapMatrix::zero(),

            i_au_c_vau_v: HeapMatrix::zero(),
            tmp_x1: HeapVector::zero(),
        }
    }

    pub fn initialize(&mut self) -> bool {
        if !self.a_inv.factorize() { return false }
        self.a_inv.solve_mat(&self.u, &mut self.a_u);
        self.v.mat_mul_into(&self.a_u, &mut self.v_au);
        true
    }

    pub fn update_c_inv(&mut self, val: f64, idx: usize) {
        self.c_inv[idx] = val;
    }

    /// set I - A⁻¹U(C⁻¹ + VA⁻¹U)⁻¹V
    pub fn factorize_update(&mut self) -> bool {
        self.c_inv.mat_add_into(&self.v_au, &mut self.c_vau.matrix);
        if !self.c_vau.factorize() { return false }

        self.c_vau.solve_mat(&self.v, &mut self.c_vau_v);
        self.a_u.identity_sub_mat_mul_into(&self.c_vau_v, &mut self.i_au_c_vau_v);
        true
    }

    /// (A + UCV)⁻¹b = A⁻¹b - A⁻¹U(C⁻¹ + VA⁻¹U)⁻¹VA⁻¹b
    ///              = (I - A⁻¹U(C⁻¹ + VA⁻¹U)⁻¹V) * A⁻¹b
    pub fn solve_vec_into(&mut self, b: &HeapVector<N>, x: &mut HeapVector<N>) {
        self.a_inv.solve_vec(b, &mut self.tmp_x1);
        self.i_au_c_vau_v.mat_vec_mul_into(&self.tmp_x1, x);
    }

    /// (A + UCV)⁻¹b = A⁻¹b - A⁻¹U(C⁻¹ + VA⁻¹U)⁻¹VA⁻¹b
    ///              = (I - A⁻¹U(C⁻¹ + VA⁻¹U)⁻¹V) * A⁻¹b
    pub fn solve_mat_into<const COL2: usize>(
        &self,
        b: &HeapMatrix<N, COL2>,
        x: &mut HeapMatrix<N, COL2>,
        tmp_x1: &mut HeapMatrix<N, COL2>,
    ) {
        self.a_inv.solve_mat(b, tmp_x1);
        self.i_au_c_vau_v.mat_mul_into(tmp_x1, x);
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
