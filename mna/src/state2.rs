#[cfg(target_feature = "neon")]
use std::arch::aarch64::*;
use math::heap::heap_matrix::HeapMatrix;
use math::heap::heap_matrix::HeapVector;
use math::heap::heap_lu::HeapLU;
use math::heap::heap_woodbury::HeapWoodbury;

use crate::state::MnaState;

#[cfg(feature = "stats")]
use crate::stats::Stats;

/// # Mna Matrices
/// 
/// │ A B │.│x│ = │p│ 
/// │ C D │ │y│   │q│
/// 
/// # Partitions
/// 
/// A = Conductances (G)
/// B = Incidents
/// C = Modified Incident: OP Amps (`1`, `-1`, & `1/a_ol`) & Switch states (`p` & `-p`)
/// D = OP Amp `r_out/a_ol` & Switch state `1-p`
/// 
/// # Matrix updates
/// Switches will be updated via schur, not Woodbury (a)
/// Potentiometers & non-linears will be updated via Woodbury
#[derive(Debug)]
pub struct MnaState2<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> {
    a: HeapWoodbury<NODES, NUM_NL>,
    b: HeapMatrix<NODES, EXTRA>,
    c: HeapMatrix<EXTRA, NODES>,
    d: HeapMatrix<EXTRA>,

    a_inv_b: HeapMatrix<NODES, EXTRA>,
    schur: HeapLU<EXTRA>,

    x: HeapVector<NODES>,
    y: HeapVector<EXTRA>,
    p: HeapVector<NODES>,
    p_nl: HeapVector<NODES>,
    q: HeapVector<EXTRA>,

    prev_x: HeapVector<NODES>,
    next_x: HeapVector<NODES>,
    prev_y: HeapVector<EXTRA>,
    next_y: HeapVector<EXTRA>,

    tmp_x1: HeapMatrix<NODES, EXTRA>,

    a_inv_p: HeapVector<NODES>,
    q_ca_inv_p: HeapVector<EXTRA>,

    resistors: HeapMatrix<NODES>,

    nr_solver: NewtonRaphson<NUM_NL>,

    is_dirty: bool,

    #[cfg(feature = "stats")]
    pub stats: Stats
}

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> crate::state::sealed::Sealed for MnaState2<NODES, EXTRA, SWITCHES, NUM_NL> {}

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> MnaState for MnaState2<NODES, EXTRA, SWITCHES, NUM_NL> {
    fn new() -> Self {
        Self::init()
    }

    fn reset_rhs_vec(&mut self) {
        self.p.reset();
        self.q.reset();
    }

    fn set_dirty(&mut self) {
        self.is_dirty = true;
    }

    fn voltage(&self, node: usize) -> f64 {
        self.x[node]
    }
}

// ================================================================
// State
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_NL> {
    pub fn init() -> Self {
        Self {
            a: HeapWoodbury::new(),
            b: HeapMatrix::zero(),
            c: HeapMatrix::zero(),
            d: HeapMatrix::zero(),

            a_inv_b: HeapMatrix::zero(),
            schur: HeapLU::new(),

            x: HeapVector::zero(),
            y: HeapVector::zero(),
            p: HeapVector::zero(),
            p_nl: HeapVector::zero(),
            q: HeapVector::zero(),

            prev_x: HeapVector::zero(),
            next_x: HeapVector::zero(),
            prev_y: HeapVector::zero(),
            next_y: HeapVector::zero(),

            tmp_x1: HeapMatrix::zero(),

            a_inv_p: HeapVector::zero(),
            q_ca_inv_p: HeapVector::zero(),

            resistors: HeapMatrix::zero(),

            nr_solver: NewtonRaphson::init(),

            is_dirty: false,

            #[cfg(feature = "stats")]
            stats: Stats::DEFAULT,
        }
    }

    fn reset(&mut self) {
        self.x.reset();
        self.y.reset();
    }

    #[inline]
    fn interpolate_unknowns(&mut self) {
        self.x.scalar_mul_sub_into(2.0, &self.prev_x, &mut self.next_x);
        self.y.scalar_mul_sub_into(2.0, &self.prev_y, &mut self.next_y);
        self.prev_x.copy_data(&self.x);
        self.prev_y.copy_data(&self.y);
    }

    /// # Schur
    /// S⁻¹ = (D - CA⁻¹B)⁻¹
    /// make sure:
    /// - a is already factorized,
    /// - b, c, d are already initialized
    /// 
    /// # Synchronization with A⁻¹
    /// If A⁻¹ is a [`HeapWoodbury`], you have to recompute schur everytime
    /// there's an update to the woodbury matrix.
    fn compute_schur(&mut self) -> bool {
        self.a.solve_mat_into(&self.b, &mut self.a_inv_b, &mut self.tmp_x1);
        self.d.sub_mat_mul_into(&self.c, &self.a_inv_b, &mut self.schur.matrix);
        self.schur.factorize()
    }

    /// │ A B │.│x│ = │p│ 
    /// │ C D │ │y│   │q│
    ///
    /// Ax + By = p  =>  x = A⁻¹(p - By)
    /// Cx + Dy = q
    /// 
    /// --- step1: solve y ---
    /// 
    /// C(A⁻¹(p - By)) + Dy = q
    /// CA⁻¹p - CA⁻¹By + Dy = q
    /// 
    /// (D - CA⁻¹B)y = q - CA⁻¹p
    /// q' = q - CA⁻¹p
    /// 
    /// Sy = q' => S⁻¹ = (D - CA⁻¹B)⁻¹
    /// y = (D - CA⁻¹B)⁻¹(q - CA⁻¹p)
    /// 
    /// --- step2: solve x ---
    /// 
    /// x = A⁻¹(p - By)
    /// x = A⁻¹p - A⁻¹By
    pub fn solve_unknown(&mut self) {
        self.a.solve_vec_into(&self.p_nl, &mut self.a_inv_p);
        self.q.sub_mat_vec_mul_into(&self.c, &self.a_inv_p, &mut self.q_ca_inv_p);
        self.schur.solve_vec(&self.q_ca_inv_p, &mut self.y);
        self.a_inv_p.sub_mat_vec_mul_into(&self.a_inv_b, &self.y, &mut self.x);
    }

    pub fn get_voltage(&self, node: usize) -> f64 {
        self.x[node]
    }
}

// ================================================================
// Builders
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_NL> {
    pub fn constant_state_builder(&mut self)
    -> ConstantStateBuilder<'_, NODES, EXTRA, SWITCHES, NUM_NL> {
        ConstantStateBuilder {
            resistors: &mut self.resistors,
            b: &mut self.b,
            c: &mut self.c,
            q: &mut self.q,
            v_nl: &mut self.a.v,
            u_nl: &mut self.a.u,
            num_nl: 0,
        }
    }

    pub fn variables_builder(&mut self)
    -> VariablesBuilder<'_, NODES, EXTRA, SWITCHES, NUM_NL> {
        VariablesBuilder {
            a: &mut self.a,
            b: &mut self.b,
            c: &mut self.c,
            d: &mut self.d,
            num_switch: 0,
        }
    }
}

// ================================================================
// Stamp NL-jacobian
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_NL> {
    pub fn stamp_triode_conductance(&mut self, g_grid: f64, g_plate: f64, g_m: f64, idx: usize) {
        let offset0 = idx * 2;
        let offset1 = offset0 + 1;

        self.a.c_inv[offset0 * NUM_NL + offset0] = 1.0/g_grid;
        self.a.c_inv[offset1 * NUM_NL + offset0] = -g_m/(g_grid * g_plate);
        self.a.c_inv[offset1 * NUM_NL + offset1] = 1.0/g_plate;
    }
}

// ================================================================
// Stamp lhs
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_NL> {
    /// Update switch state happens on c & d
    pub fn update_switch_state(
        &mut self,
        n_1: usize,
        n_2: usize,
        idx: usize,
        closed: bool
    ) {
        let p = closed as u8 as f64;
        self.c[idx * NODES + n_1] = p;
        self.c[idx * NODES + n_2] = -p;
        self.d[idx * EXTRA + idx] = 1.0 - p;
    }

    pub fn update_switch_state_grounded(
        &mut self,
        n_0: usize,
        idx: usize,
        closed: bool
    ) {
        let p = closed as u8 as f64;
        self.c[idx * NODES + n_0] = p;
        self.d[idx * EXTRA + idx] = 1.0 - p;
    }

    pub fn stamp_op_amp(
        &mut self, 
        n_p: usize, 
        n_n: usize, 
        n_o: usize, 
        idx: usize, 
        a_ol: f64,
        r_out: f64
    ) {
        let idx = SWITCHES + idx;

        self.c[idx * NODES + n_p] += 1.0;
        self.c[idx * NODES + n_n] -= 1.0;
        self.c[idx * NODES + n_o] -= a_ol.recip();

        self.d[idx * EXTRA + idx] -= r_out / a_ol;
        self.b[n_o * EXTRA + idx] += 1.0;
    }
}

// ================================================================
// Stamp rhs
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_NL> {
    pub fn set_input(&mut self, idx: usize, v_in: f64) {
        let idx = idx + SWITCHES;
        self.q[idx] = v_in;
    }

    pub fn stamp_current_source(&mut self, n_1: usize, n_2: usize, i: f64) {
        self.p_nl[n_1] -= i;
        self.p_nl[n_2] += i;
    }

    pub fn stamp_current_source_grounded(&mut self, n_0: usize, i: f64) {
        self.p_nl[n_0] -= i;
    }
}

// ================================================================
// Newton-raphson solver
// ================================================================

const MAX_ITER: usize = 10;

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_NL> {
    /// Newton-raphson solver
    pub fn solve<T: crate::circuit::Mna<State = Self>>(&mut self, model: &T) {
        if self.is_dirty {
            self.a.a_inv.matrix.copy_data(&self.resistors);
            model.stamp_linear(self);

            if !self.a.initialize() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }
            self.is_dirty = false;
        }

        self.interpolate_unknowns();
        self.nr_solver.set_prev_x(&self.x);

        // copy p -> p_nl
        // stamp_nl -> solve once
        // check convergence:
        //     if good, return
        //     if not, extract current at nl_nodes, proceed to newton raphson

        for _ in 0..MAX_ITER {
            self.nr_solver.set_rhs(&self.p_nl);
            model.stamp_non_linear(self);
            self.nr_solver.a_nl.mat_mul_into(&self.nr_solver.b_nl, &mut self.nr_solver.x_nl);
            if convergence_check(&self.nr_solver.x_nl, &self.nr_solver.prev_x) {
                break
            }
        }

        model.stamp_non_linear(self);

        // for _i in 0..MAX_ITER {
        //     #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);

        //     self.p_nl.copy_data(&self.p);
        //     model.stamp_non_linear(self);

        //     if !self.a.factorize_update() {
        //         self.reset();
        //         #[cfg(feature = "stats")] self.stats.failed2();
        //         return;
        //     }
        //     if !self.compute_schur() {
        //         self.reset();
        //         #[cfg(feature = "stats")] self.stats.failed3();
        //         return;
        //     }

        //     self.prev_y.copy_data(&self.y);
        //     self.solve_unknown();

        //     let y_converged = convergence_check(&self.y, &self.prev_y);
        //     let x_converged = convergence_check(&self.x, &self.prev_x);

        //     if x_converged & y_converged {
        //         #[cfg(feature = "stats")] self.stats.converged();
        //         return;
        //     }
        // }

        #[cfg(feature = "stats")] self.stats.diverged();
    }
}

#[derive(Debug)]
pub struct NewtonRaphson<const NUM_NL: usize> {
    /// jacobian matrix
    pub a_nl: HeapMatrix<NUM_NL>,
    /// unknown vector
    pub x_nl: HeapVector<NUM_NL>,
    /// n_l current
    pub b_nl: HeapVector<NUM_NL>,

    pub prev_x: HeapVector<NUM_NL>,
    pub nodes: [usize; NUM_NL],
}

impl<const NUM_NL: usize> NewtonRaphson<NUM_NL> {
    pub fn init() -> Self {
        Self {
            a_nl: HeapMatrix::zero(),
            x_nl: HeapVector::zero(),
            b_nl: HeapVector::zero(),
            prev_x: HeapVector::zero(),
            nodes: [0; NUM_NL],
        }
    }

    pub fn set_prev_x<const N: usize>(&mut self, x: &HeapVector<N>) {
        for i in 0..NUM_NL {
            self.prev_x[i] = x[self.nodes[i]]
        }
    }

    pub fn set_rhs<const N: usize>(&mut self, b_nl: &HeapVector<N>) {
        for i in 0..NUM_NL {
            self.b_nl[i] = b_nl[self.nodes[i]]
        }
    }

    pub fn solve(&mut self) {
        self.a_nl.mat_vec_mul_into(&self.b_nl, &mut self.x_nl);
    }
}

const ABS_TOL: f64 = 1e-6;
const REL_TOL: f64 = 1e-3;

#[inline]
#[cfg(target_feature = "neon")]
fn convergence_check<const N: usize>(new: &HeapVector<N>, old: &HeapVector<N>) -> bool {
    let mut d_acc0 = unsafe { vdupq_n_f64(0.0) };
    let mut d_acc1 = unsafe { vdupq_n_f64(0.0) };
    let mut n_acc0 = unsafe { vdupq_n_f64(0.0) };
    let mut n_acc1 = unsafe { vdupq_n_f64(0.0) };

    let mut j = 0;
    while j + 4 <= N {
        unsafe {
            let ox_v = vld1q_f64_x2(old.ptr(j));
            let nx_v = vld1q_f64_x2(new.ptr(j));

            d_acc0 = vmaxq_f64(d_acc0, vabdq_f64(nx_v.0, ox_v.0));
            d_acc1 = vmaxq_f64(d_acc1, vabdq_f64(nx_v.1, ox_v.1));
            n_acc0 = vmaxq_f64(n_acc0, vabsq_f64(nx_v.0));
            n_acc1 = vmaxq_f64(n_acc1, vabsq_f64(nx_v.1));
        }
        j += 4;
    }

    let mut d_acc = unsafe { vmaxq_f64(d_acc0, d_acc1) };
    let mut n_acc = unsafe { vmaxq_f64(n_acc0, n_acc1) };

    while j + 2 <= N {
        unsafe {
            let ox_v = vld1q_f64(old.ptr(j));
            let nx_v = vld1q_f64(new.ptr(j));

            d_acc = vmaxq_f64(d_acc, vabdq_f64(nx_v, ox_v));
            n_acc = vmaxq_f64(n_acc, vabsq_f64(nx_v));
        }
        j += 2;
    }

    let mut delta_norm = unsafe { vmaxvq_f64(d_acc) };
    let mut v_norm = unsafe { vmaxvq_f64(n_acc) };

    if j < N {
        let n = new[j];
        let d = n - old[j];
        delta_norm = delta_norm.max(d.abs());
        v_norm = v_norm.max(n.abs());
    }

    delta_norm < ABS_TOL + REL_TOL * v_norm
}

#[inline]
#[cfg(not(target_feature = "neon"))]
fn convergence_check<const N: usize>(new: &HeapVector<N>, old: &HeapVector<N>) -> bool {
    let mut delta_norm: f64 = 0.0;
    let mut v_norm: f64 = 0.0;

    for i in 0..N {
        let n = new[i];
        let d = n - old[i];
        delta_norm = delta_norm.max(d.abs());
        v_norm = v_norm.max(n.abs());
    }

    delta_norm < ABS_TOL + REL_TOL * v_norm
}

// ================================================================
// Constant State Builder
// ================================================================

pub struct ConstantStateBuilder<
    'a,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> {
    resistors: &'a mut HeapMatrix<NODES>,
    b: &'a mut HeapMatrix<NODES, EXTRA>,
    c: &'a mut HeapMatrix<EXTRA, NODES>,
    q: &'a mut HeapVector<EXTRA>,
    v_nl: &'a mut HeapMatrix<NUM_NL, NODES>,
    u_nl: &'a mut HeapMatrix<NODES, NUM_NL>,

    num_nl: usize,
}

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> ConstantStateBuilder<'_, NODES, EXTRA, SWITCHES, NUM_NL> {
    pub fn stamp_voltage_source_incident(&mut self, node: usize, idx: usize) -> &mut Self {
        let idx = idx + SWITCHES;
        self.b[node * EXTRA + idx] = 1.0;
        self.c[idx * NODES + node] = 1.0;
        self
    }

    pub fn set_power_supply(&mut self, idx: usize, v: f64) -> &mut Self {
        self.q[idx + SWITCHES] = v;
        self
    }

    /// Use this to add the resistors one-by-one,
    /// or you can use [`set_resistor_state`](Self::set_resistor_state),
    /// to add them in one go
    pub fn stamp_resistor(&mut self, n1: usize, n2: usize, r: f64) -> &mut Self {
        let g = r.recip();
        self.resistors[n1 * NODES + n1] += g;
        self.resistors[n1 * NODES + n2] -= g;
        self.resistors[n2 * NODES + n1] -= g;
        self.resistors[n2 * NODES + n2] += g;
        self
    }

    /// Use this to add the resistors one-by-one,
    /// or you can use [`set_resistor_state`](Self::set_resistor_state),
    /// to add them in one go
    pub fn stamp_resistor_grounded(&mut self, node: usize, r: f64) -> &mut Self {
        let g = r.recip();
        self.resistors[node * NODES + node] += g;
        self
    }

    /// Use this to automatically add all the resistors in one go,
    /// or you can use [`stamp_resistor`](Self::stamp_resistor) and [`stamp_resistor_grounded`](Self::stamp_resistor_grounded),
    /// to add them one-by-one
    pub fn set_resistor_state(&mut self, src: &[f64]) -> &mut Self {
        self.resistors.copy_from_slice(src);
        self
    }

    pub fn stamp_non_linear_incident(&mut self, n_g: usize, n_p: usize, n_k: usize) -> &mut Self {
        let offset_0 = self.num_nl * NODES;
        let offset_1 = (self.num_nl + 1) * NODES;

        self.v_nl[offset_0 + n_g] = 1.0;
        self.v_nl[offset_0 + n_k] = -1.0;
        self.v_nl[offset_1 + n_p] = 1.0;
        self.v_nl[offset_1 + n_k] = -1.0;

        let idx_0 = self.num_nl;
        let idx_1 = self.num_nl + 1;

        self.u_nl[n_g * NUM_NL + idx_0] = 1.0;
        self.u_nl[n_k * NUM_NL + idx_0] = -1.0;
        self.u_nl[n_p * NUM_NL + idx_1] = 1.0;
        self.u_nl[n_k * NUM_NL + idx_1] = -1.0;

        self.num_nl += 2;
        self
    }

    pub fn stamp_non_linear_incident_grounded(&mut self, n_g: usize, n_p: usize) -> &mut Self {
        let offset_0 = self.num_nl * NODES;
        let offset_1 = (self.num_nl + 1) * NODES;

        self.v_nl[offset_0 + n_g] = 1.0;
        self.v_nl[offset_1 + n_p] = 1.0;

        let idx_0 = self.num_nl;
        let idx_1 = self.num_nl + 1;

        self.u_nl[n_g * NUM_NL + idx_0] = 1.0;
        self.u_nl[n_p * NUM_NL + idx_1] = 1.0;

        self.num_nl += 2;
        self
    }

    pub fn finish(&mut self) {}
}

// ===================================================================
// Variables Builder (Switches, Pots, VariResistors, Input Incidents)
// ===================================================================

pub struct VariablesBuilder<
    'a,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> {
    a: &'a mut HeapWoodbury<NODES, NUM_NL>,
    b: &'a mut HeapMatrix<NODES, EXTRA>,
    c: &'a mut HeapMatrix<EXTRA, NODES>,
    d: &'a mut HeapMatrix<EXTRA>,
    num_switch: usize,
}

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> VariablesBuilder<'_, NODES, EXTRA, SWITCHES, NUM_NL> {
    pub fn stamp_switch_ideal(&mut self, n_1: usize, n_2: usize, closed: bool) -> &mut Self {
        let p = closed as u8 as f64;

        let idx = self.num_switch;
        let offset = idx * NODES;

        self.c[offset + n_1] = p;
        self.c[offset + n_2] = -p;
        self.d[idx * EXTRA + idx] = 1.0 - p;

        self.b[n_1 * EXTRA + idx] = 1.0;
        self.b[n_2 * EXTRA + idx] = -1.0;

        self.num_switch += 1;
        self
    }

    pub fn stamp_switch_ideal_grounded(&mut self, n_0: usize, closed: bool) -> &mut Self {
        let p = closed as u8 as f64;
        let idx = self.num_switch;

        self.c[idx * NODES + n_0] = p;
        self.d[idx * EXTRA + idx] = 1.0 - p;

        self.b[n_0 * EXTRA + idx] = 1.0;

        self.num_switch += 1;
        self
    }

    pub fn stamp_potentiometer(
        &mut self,
        n_top: usize,
        n_mid: usize,
        n_bot: usize,
        g_top: f64,
        g_bot: f64,
    ) -> &mut Self {
        self.a[n_top * NODES + n_top] += g_top;
        self.a[n_top * NODES + n_mid] -= g_top;
        self.a[n_mid * NODES + n_top] -= g_top;
        self.a[n_mid * NODES + n_mid] += g_top;

        self.a[n_mid * NODES + n_mid] += g_bot;
        self.a[n_mid * NODES + n_bot] -= g_bot;
        self.a[n_bot * NODES + n_mid] -= g_bot;
        self.a[n_bot * NODES + n_bot] += g_bot;

        self
    }

    pub fn stamp_potentiometer_grounded(
        &mut self,
        n_top: usize,
        n_mid: usize,
        g_top: f64,
        g_bot: f64
    ) -> &mut Self {
        self.a[n_top * NODES + n_top] += g_top;
        self.a[n_top * NODES + n_mid] -= g_top;
        self.a[n_mid * NODES + n_top] -= g_top;
        self.a[n_mid * NODES + n_mid] += g_top;

        self.a[n_mid * NODES + n_mid] += g_bot;
        self
    }

    pub fn stamp_var_resistor(&mut self, n1: usize, n2: usize, g: f64) -> &mut Self {
        self.a[n1 * NODES + n1] += g;
        self.a[n1 * NODES + n2] -= g;
        self.a[n2 * NODES + n1] -= g;
        self.a[n2 * NODES + n2] += g;
        self
    }

    pub fn stamp_var_resistor_grounded(&mut self, node: usize, g: f64) -> &mut Self {
        self.a[node * NODES + node] += g;
        self
    }

    pub fn finish(&mut self) {}
}

// ================================================================
// Circuit Wrapper
// ================================================================

pub struct Circuit<
    T: crate::circuit::Mna,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> {
    pub model: T,
    pub state: T::State
}

impl<
    T: crate::circuit::Mna<State = MnaState2<NODES, EXTRA, SWITCHES, NUM_NL>>,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
>Circuit<T, NODES, EXTRA, SWITCHES, NUM_NL> {
    pub fn new(sample_rate: f64) -> Self {
        let model = T::new(sample_rate);
        let mut state = T::State::new();
        model.stamp_resistors(&mut state);
        model.stamp_linear(&mut state);

        if !state.a.initialize() {
            panic!("Linear State is singular")
        }

        Self {
            model,
            state,
        }
    }

    pub fn set_sample_rate(&mut self, old: f64, new: f64) {
        self.model.update_sample_rate(new, old);
    }

    pub fn process(&mut self, input: f64) -> f64 {
        self.state.reset_rhs_vec();
        self.model.stamp_reactive_state(&mut self.state);
        self.model.set_input(&mut self.state, input);
        self.model.process(&mut self.state)
    }
}
