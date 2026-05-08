use math::lu::LUMatrix;
use math::matrix::Matrix;
use math::vector::VecF;

#[cfg(feature = "stats")]
use crate::stats::*;

pub const GND: usize = usize::MAX;

pub trait Circuit<
    const NODES: usize, const ELEM: usize, const LEN: usize,
    const NL: usize, const NL_LEN: usize,
    const LL: usize, const LL_LEN: usize,
    const KL_LEN: usize
> {
    const INIT: Self;

    /// stamp the circuit topology
    fn stamp_linear(&self, mna: &mut NodalDKState<NODES, ELEM, LEN, NL, NL_LEN, LL, LL_LEN, KL_LEN>);

    /// stamp the voltage input and reactive components (capacitor & inductor z-state)
    fn stamp_dynamic(&self,mna: &mut NodalDKState<NODES, ELEM, LEN, NL, NL_LEN, LL, LL_LEN, KL_LEN>, v_in: f64);

    /// stamp non linear contributions, and update the remaining non-factorized nodes
    fn stamp_non_linear(&self, x: &VecF<NL>, mna: &mut NodalDKState<NODES, ELEM, LEN, NL, NL_LEN, LL, LL_LEN, KL_LEN>);

    /// process the sample
    fn process(&mut self, mna: &mut NodalDKState<NODES, ELEM, LEN, NL, NL_LEN, LL, LL_LEN, KL_LEN>, v_in: f64) -> f64;
}

// Schur Complement
// ┌         ┐
// │  A   B  │
// │  C   D  │
// └         ┘
// 
// Schur D      = A - B · D⁻¹ · C
// Schur A      = D - C · A⁻¹ · B
// Schur linear = A_nn - A_nl · A_ll⁻¹ · A_ln
//
// ===================================================================
//
// DKMatrix:
// ┌              ┐
// │  A_ll  VSrc  │
// │  VSrc  A_nl  │
// └              ┘
// A_ll -> Linear nodes + Switches (if any)
// A_nl -> Non-linear nodes

/// NODES   => LL + Switches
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
    /// full matrix
    pub m: Matrix<LEN, ELEM>,

    // ================================================================
    // Offline — recomputed only when is_dirty
    // ================================================================

    /// Factorized A_ll block (linear nodes only)
    pub a_ll: LUMatrix<LL_LEN, LL>,

    /// Schur complement of linear block:
    ///   S_linear = A_nn - A_nl · A_ll⁻¹ · A_ln
    /// Constant as long as linear elements don't change.
    pub schur_linear: Matrix<NL_LEN, NL>,

    /// K = A_nl · A_ll⁻¹  (NL × LL)
    /// Pre-computed for cheap b_eff reduction each sample.
    pub k: Matrix<KL_LEN, NL, LL>,

    // ================================================================
    // Per-sample — Newton loop over port variables only
    // ================================================================

    /// Nonlinear Jacobian stamp added each Newton step.
    ///   S(x_n) = S_linear + Δ A_nn(x_n)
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
    #[inline(always)]
    pub fn stamp_resistor(&mut self, n1: usize, n2: usize, r: f64) {
        let gr = r.recip();

        self.m[n1 * ELEM + n1] += gr;
        self.m[n1 * ELEM + n2] -= gr;
        self.m[n2 * ELEM + n1] -= gr;
        self.m[n2 * ELEM + n2] += gr;
    }

    #[inline(always)]
    pub fn stamp_resistor_gnd(&mut self, node: usize, r: f64) {
        let gr = r.recip();
        self.m[node * ELEM + node] += gr
    }

    #[inline(always)]
    pub fn stamp_capacitor(&mut self, n1: usize, n2: usize, c: f64) {
        let gc = 2.0 * self.sample_rate * c;

        self.m[n1 * ELEM + n1] += gc;
        self.m[n1 * ELEM + n2] -= gc;
        self.m[n2 * ELEM + n1] -= gc;
        self.m[n2 * ELEM + n2] += gc;
    }

    #[inline(always)]
    pub fn stamp_capacitor_gnd(&mut self, node: usize, c: f64) {
        let gc = 2.0 * self.sample_rate * c;
        self.m[node * ELEM + node] += gc;
    }

    #[inline(always)]
    pub fn stamp_switch_ideal(
        &mut self,
        n_1: usize,
        n_2: usize,
        total_switches: usize,
        idx: usize,
        closed: bool
    ) {
        let p = closed as u8 as f64;
        let idx = NODES - total_switches + idx;
        self.m[n_1 * ELEM + idx] = 1.0;
        self.m[n_2 * ELEM + idx] = -1.0;
        self.m[idx * ELEM + n_1] = p;
        self.m[idx * ELEM + n_2] = -p;
        self.m[idx * ELEM + idx] = 1.0 - p;
    }

    #[inline(always)]
    pub fn stamp_switch_ideal_gnd(
        &mut self,
        n_0: usize,
        total_switches: usize,
        idx: usize,
        closed: bool
    ) {
        let p = closed as u8 as f64;
        let idx = NODES - total_switches + idx;
        self.m[n_0 * ELEM + idx] = 1.0;
        self.m[idx * ELEM + n_0] = p;
        self.m[idx * ELEM + idx] = 1.0 - p;
    }

    #[inline(always)]
    pub fn stamp_voltage_source(&mut self, n_p: usize, n_n: usize, v_idx: usize) {
        let idx = NODES + v_idx;
        self.m[n_p * ELEM + idx] += 1.0;
        self.m[n_n * ELEM + idx] -= 1.0;
        self.m[idx * ELEM + n_n] -= 1.0;
        self.m[idx * ELEM + n_p] += 1.0;
    }

    #[inline(always)]
    pub fn stamp_voltage_source_a_gnd(&mut self, node: usize, v_idx: usize) {
        let idx = NODES + v_idx;
        self.m[node * ELEM + idx] += 1.0;
        self.m[idx * ELEM + node] += 1.0;
    }

    #[inline(always)]
    pub fn stamp_voltage_source_b(&mut self, v_idx: usize, voltage: f64) {
        self.b_l[NODES + v_idx] = voltage;
    }

    #[inline(always)]
    pub fn stamp_opamp_non_ideal(
        &mut self, 
        n_p: usize, 
        n_n: usize, 
        n_o: usize, 
        v_idx: usize, 
        a_ol: f64,
        r_out: f64
    ) {
        let idx = NODES + v_idx;

        self.m[idx * ELEM + n_p] += 1.0;
        self.m[idx * ELEM + n_n] -= 1.0;
        self.m[idx * ELEM + n_o] -= a_ol.recip(); 
        self.m[idx * ELEM + idx] -= r_out / a_ol;
        self.m[n_o * ELEM + idx] += 1.0;
    }

    #[inline(always)]
    pub fn stamp_opamp_non_ideal_with_gnd(
        &mut self, 
        n_p: usize, 
        n_n: usize, 
        n_o: usize, 
        v_idx: usize, 
        a_ol: f64,
        r_out: f64
    ) {
        let idx = NODES + v_idx;

        if n_p != GND { self.m[idx * ELEM + n_p] += 1.0; }
        if n_n != GND { self.m[idx * ELEM + n_n] -= 1.0; }
        if n_o != GND {
            self.m[idx * ELEM + n_o] -= a_ol.recip(); 
            self.m[idx * ELEM + idx] -= r_out / a_ol;
            self.m[n_o * ELEM + idx] += 1.0;
        }
    }

    #[inline(always)]
    pub fn stamp_transformer(
        &mut self,
        n0_top: usize,
        n0_mid: usize,
        n0_bot: usize,
        n1_top: usize,
        idx0_top: usize,
        idx0_bot: usize,
        idx1_top: usize,
    ) {
        let idx0_top = NODES + idx0_top;
        let idx0_bot = NODES + idx0_bot;
        let idx1_top = NODES + idx1_top;

        self.m[n0_top * ELEM + idx0_top] += 1.0;
        self.m[n0_mid * ELEM + idx0_top] -= 1.0;
        self.m[n0_mid * ELEM + idx0_bot] -= 1.0;
        self.m[n0_bot * ELEM + idx0_bot] += 1.0;
        self.m[n1_top * ELEM + idx1_top] += 1.0;
    }

    #[inline(always)]
    pub fn stamp_current_source(&mut self, n1: usize, n2: usize, i: f64) {
        self.b_n_eff[n1] -= i;
        self.b_n_eff[n2] += i;
    }

    #[inline(always)]
    pub fn stamp_current_source_gnd(&mut self, node: usize, i: f64) {
        self.b_n_eff[node] -= i;
    }

    #[inline(always)]
    pub fn stamp_conductance(&mut self, n1: usize, n2: usize, g: f64) {
        self.s[n1 * NL + n1] += g;
        self.s[n1 * NL + n2] -= g;
        self.s[n2 * NL + n1] -= g;
        self.s[n2 * NL + n2] += g;
    }

    #[inline(always)]
    pub fn stamp_conductance_gnd(&mut self, node: usize, g: f64) {
        self.s[node * NL + node] += g;
    }

    #[inline(always)]
    pub fn stamp_transconductance(
        &mut self,
        np: usize,
        ng: usize,
        nk: usize,
        g_m: f64,
    ) {
        self.s[np * NL + ng] += g_m;
        self.s[np * NL + nk] -= g_m;
        self.s[nk * NL + ng] -= g_m;
        self.s[nk * NL + nk] += g_m;
    }

    #[inline(always)]
    pub fn stamp_capacitor_z_state(&mut self, n1: usize, n2: usize, z_state: f64) {
        self.b_l[n1] += z_state;
        self.b_l[n2] -= z_state;
    }

    #[inline(always)]
    pub fn stamp_capacitor_z_state_gnd(&mut self, node: usize, z_state: f64) {
        self.b_l[node] += z_state
    }

    #[inline(always)]
    pub fn stamp_inductor_z_state(&mut self, n1: usize, n2: usize, z_state: f64) {
        self.b_l[n1] -= z_state;
        self.b_l[n2] += z_state;
    }

    #[inline(always)]
    pub fn stamp_inductor_z_state_gnd(&mut self, node: usize, z_state: f64) {
        self.b_l[node] -= z_state
    }

    #[inline(always)]
    pub fn update_c_z_state(
        &mut self,
        n1: usize,
        n2: usize,
        c: f64,
        z_state: &mut f64,
    ) {
        let gc = 2.0 * self.sample_rate * c;
        let vc = self.x_l[n1] - self.x_l[n2];
        *z_state = 2.0 * gc * vc - *z_state;
    }

    #[inline(always)]
    pub fn update_c_z_state_gnd(
        &mut self,
        node: usize,
        c: f64,
        z_state: &mut f64,
    ) {
        let gc = 2.0 * self.sample_rate * c;
        *z_state = 2.0 * gc * self.x_l[node] - *z_state;
    }

    #[inline(always)]
    pub fn update_c_z_state_nl(
        &mut self,
        n1: usize,
        n2: usize,
        c: f64,
        z_state: &mut f64,
    ) {
        let gc = 2.0 * self.sample_rate * c;
        let vc = self.x_n[n1] - self.x_l[n2];
        *z_state = 2.0 * gc * vc - *z_state;
    }

    #[inline(always)]
    pub fn update_c_z_state_gnd_nl(
        &mut self,
        node: usize,
        c: f64,
        z_state: &mut f64,
    ) {
        let gc = 2.0 * self.sample_rate * c;
        *z_state = 2.0 * gc * self.x_n[node] - *z_state;
    }

    #[inline(always)]
    pub fn update_inductor_z_state(
        &mut self,
        n1: usize,
        n2: usize,
        l: f64,
        z_state: &mut f64
    ) {
        let gl = 1.0 / (2.0 * self.sample_rate * l);
        let vl = self.x_n[n1] - self.x_n[n2];
        *z_state += 2.0 * gl * vl;
    }

    #[inline(always)]
    pub fn update_rl_z_state(
        &self,
        n1: usize,
        n2: usize,
        r: f64,
        l: f64,
        z: &mut f64
    ) {
        let t = 1.0 / self.sample_rate;
        let lrt = 2.0 * l + r * t;
        let g_rl = t / lrt;
        let beta  = (2.0 * l - r * t) / lrt;
        let v_n = self.x_n[n1] - self.x_n[n2];
        let i_n = g_rl * v_n + *z;
        *z = beta * i_n + g_rl * v_n;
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
    // pub fn solve<T: Circuit<NODES, ELEM, LEN, NL, NL_LEN, LL, LL_LEN, KL_LEN>>(&mut self, circuit: &T, input: f64) {
    //     // ================================================================
    //     // Offline precomputation (only when circuit topology changes)
    //     // ================================================================

    //     if self.is_dirty {
    //         self.m = mat!();
    //         circuit.stamp_linear(&mut self.m);

    //         // Factor the linear block A_ll
    //         partition(&mut self.a_ll.matrix, &self.m, LL, LL);
    //         self.a_ll.factorize();

    //         // Compute K = A_nl · A_ll⁻¹
    //         compute_k(&mut self.k, &self.m, &self.a_ll);
    //         self.k.compute_k(&self.m, &self.a_ll);

    //         // Compute S_linear = A_nn - K · A_ln
    //         self.s_linear.compute_schur(&self.m, &self.k);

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

#[inline(always)]
pub fn partition<
    const LEN: usize,
    const ROW: usize,
    const COL: usize,
    const LEN2: usize,
    const ROW2: usize,
    const COL2: usize
>(
    dst: &mut Matrix<LEN, ROW, COL>,
    src: &Matrix<LEN2, ROW2, COL2>,
    row_start: usize,
    column_start: usize,
) {
    for i in 0..ROW {
        let src_offset = (row_start + i) * COL2 + column_start;
        let src_row = &src[src_offset..src_offset + COL];

        let dst_offset = i * COL;
        let dst_row = &mut dst[dst_offset..dst_offset + COL];

        unsafe {
            core::ptr::copy_nonoverlapping(src_row.as_ptr(), dst_row.as_mut_ptr(), COL);
        }
    }
}

/// K = A_nl · A_ll⁻¹  (NL × LL)
#[inline(always)]
pub fn compute_k<
    const K_LEN: usize,
    const M_LEN: usize,
    const M_ELEM: usize,
    const LL_LEN: usize,
    const LL_ELEM: usize,
    const NL_LEN: usize,
    const NN_ELEM: usize,
>(
    k: &mut Matrix<K_LEN, NN_ELEM, LL_ELEM>,
    m: &Matrix<M_LEN, M_ELEM>,
    a_ll: &LUMatrix<LL_LEN, LL_ELEM>,
) {
    let mut a_nl: Matrix<NL_LEN, NN_ELEM, LL_ELEM> = math::mat!();
    partition(&mut a_nl, m, LL_ELEM, 0);
    a_nl.matmul_into(&a_ll.matrix, k);
}
