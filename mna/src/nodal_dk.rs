use math::lu::LUMatrix;
use math::matrix::Matrix;
use math::vector::VecF;

#[cfg(feature = "stats")]
use crate::stats::*;

// Schur Complement
// 
// │ A  B │
// │ C  D │
// 
// Sd = A - B · D⁻¹ · C
// Sa = D - C · A⁻¹ · B
// Slin = A_nn - A_nl · A_ll⁻¹ · A_ln

/// NODES   => Nodes + Switches
/// ELEM    => NODES + Voltage Sources
/// LEN     => ELEM * ELEM
/// NL      => nonlinear node count (new: replaces runtime linear_end)
/// NL_LEN  => NL * NL
/// LL      => ELEM - NL (linear node count)
/// LL_LEN  => LL * LL
/// KL_LEN  => NL * LL (for the K coupling matrix)
pub struct NodalDKState<
    const NODES: usize,
    const ELEM: usize,
    const LEN: usize,
    const NL: usize,
    const NL_LEN: usize,
    const LL: usize,
    const LL_LEN: usize,
    const KL_LEN: usize,
> {
    pub a_linear: Matrix<LEN, ELEM>,

    // ================================================================
    // Offline — recomputed only when is_dirty
    // ================================================================

    /// Factored A_ll block (linear nodes only)
    pub a_ll: LUMatrix<LL_LEN, LL>,

    /// Schur complement of linear block:
    ///   S_linear = A_nn - A_nl · A_ll⁻¹ · A_ln
    /// Constant as long as linear elements don't change.
    pub s_linear: Matrix<NL_LEN, NL>,

    /// K = A_nl · A_ll⁻¹  (NL × LL)
    /// Pre-computed for cheap b_eff reduction each sample.
    pub k: Matrix<KL_LEN, NL>,

    // ================================================================
    // Per-sample — Newton loop over port variables only
    // ================================================================

    /// Working port admittance matrix:
    ///   S(x_n) = S_linear + ΔA_nn(x_n)
    /// Gets nonlinear Jacobian stamp added each Newton step.
    pub s: LUMatrix<NL_LEN, NL>,

    /// Nonlinear port voltages (iterated, NL-sized — not ELEM-sized)
    pub x_n: VecF<NL>,

    /// Linear node voltages (recovered once after convergence)
    pub x_l: VecF<LL>,

    /// Reduced RHS:
    ///   b_eff = b_n - K · b_l
    pub b_n_eff: VecF<NL>,

    /// Full RHS (needed for x_l recovery)
    pub b_l: VecF<LL>,

    pub base_sample_rate: f64,
    pub sample_rate: f64,
    pub is_dirty: bool,

    #[cfg(feature = "stats")]
    pub stats: Stats,
}

impl<const NODES: usize,
    const ELEM: usize,
    const LEN: usize,
    const NL: usize,
    const NL_LEN: usize,
    const LL: usize,
    const LL_LEN: usize,
    const KL_LEN: usize,
> NodalDKState<NODES, ELEM, LEN, NL, NL_LEN, LL, LL_LEN, KL_LEN> {
    pub fn stamp_resistor(&mut self, n1: usize, n2: usize, r: f64) {
        let gr = r.recip();

        self.a_linear[n1 * ELEM + n1] += gr;
        self.a_linear[n1 * ELEM + n2] -= gr;
        self.a_linear[n2 * ELEM + n1] -= gr;
        self.a_linear[n2 * ELEM + n2] += gr;
    }
}

impl<const NODES: usize,
    const ELEM: usize,
    const LEN: usize,
    const NL: usize,
    const NL_LEN: usize,
    const LL: usize,
    const LL_LEN: usize,
    const KL_LEN: usize,
> NodalDKState<NODES, ELEM, LEN, NL, NL_LEN, LL, LL_LEN, KL_LEN> {
    // pub fn solve<T: DkCircuit<...>>(&mut self, circuit: &T, input: f64) {
    //     // ================================================================
    //     // Offline precomputation (only when circuit topology changes)
    //     // ================================================================

    //     if self.is_dirty {
    //         let mut a_full = Matrix::<LEN, ELEM>::new();
    //         circuit.stamp_linear(&mut a_full);

    //         // Factor the linear block A_ll
    //         self.a_ll.copy_from_block::<LL>(&a_full);
    //         self.a_ll.factorize();

    //         // Compute K = A_nl · A_ll⁻¹
    //         self.k.compute_k(&a_full, &self.a_ll);

    //         // Compute S_linear = A_nn - K · A_ln
    //         self.s_linear.compute_schur(&a_full, &self.k);

    //         self.is_dirty = false;
    //     }

    //     // ================================================================
    //     // Per-sample: reduce RHS
    //     //   b_eff = b_n - K · b_l
    //     // ================================================================

    //     circuit.stamp_dynamic_split(&mut self.b_l, &mut self.b_n_eff, input);
    //     self.b_n_eff.sub_assign(&self.k.mul_vec(&self.b_l));

    //     // ================================================================
    //     // Newton-Raphson — over x_n (NL-sized) instead of x (ELEM-sized)
    //     // ================================================================

    //     let mut next_xn = self.x_n;

    //     for _ in 0..MAX_ITER {
    //         // S(x_n) = S_linear + ΔA_nn(x_n)
    //         self.s.copy_from(&self.s_linear);
    //         circuit.stamp_non_linear_port(&next_xn, &mut self.s, &mut self.b_n_eff);
    //         self.s.factorize();
    //         self.s.solve_for(&self.b_n_eff, &mut next_xn);

    //         // convergence check (same norm logic as before, over NL elements)
    //         let (delta_sq, x_sq) = norm_sq(&next_xn, &self.x_n);
    //         self.x_n = next_xn;
    //         if delta_sq < x_sq * RELATIVE_TOLERANCE || delta_sq < ABSOLUTE_TOLERANCE {
    //             break;
    //         }
    //     }

    //     // ================================================================
    //     // Recover linear node voltages (once, post-convergence)
    //     //   x_l = A_ll⁻¹ · (b_l - A_ln · x_n)
    //     // ================================================================

    //     self.recover_linear();
    // }
}
