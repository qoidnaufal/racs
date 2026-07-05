#[cfg(target_feature = "neon")]
use std::arch::aarch64::*;
use math::heap::heap_matrix::HeapMatrix;
use math::heap::heap_lu::HeapLU;
use math::heap::heap_woodbury::HeapWoodbury;
use math::matrix::Matrix;
use math::vector::VecF;

use crate::components::linear::{Potentiometer, VariResistor};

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
pub struct NonLinearState2<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> {
    pub a: HeapWoodbury<NODES, NUM_NL>,
    b: HeapMatrix<NODES, EXTRA>,
    c: HeapMatrix<EXTRA, NODES>,
    d: HeapMatrix<EXTRA>,

    a_inv_b: HeapMatrix<NODES, EXTRA>,
    schur: HeapLU<EXTRA>,

    pub x: VecF<NODES>,
    y: VecF<EXTRA>,
    pub p: VecF<NODES>,
    pub p_nl: VecF<NODES>,
    q: VecF<EXTRA>,

    prev_x: VecF<NODES>,
    pub next_x: VecF<NODES>,
    prev_y: VecF<EXTRA>,
    next_y: VecF<EXTRA>,

    tmp_nl0: HeapMatrix<NODES, EXTRA>,
    tmp_nl1: HeapMatrix<NUM_NL, EXTRA>,
    tmp_nl2: HeapMatrix<NUM_NL, EXTRA>,

    pub resistors: HeapMatrix<NODES>,

    variables_is_dirty: bool,
    switch_is_dirty: bool,

    #[cfg(feature = "stats")]
    pub stats: Stats
}

// ================================================================
// State
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> NonLinearState2<NODES, EXTRA, SWITCHES, NUM_NL> {
    pub fn init() -> Self {
        Self {
            a: HeapWoodbury::new(),
            b: HeapMatrix::zero(),
            c: HeapMatrix::zero(),
            d: HeapMatrix::zero(),

            a_inv_b: HeapMatrix::zero(),
            schur: HeapLU::new(),

            x: VecF::zero(),
            y: VecF::zero(),
            p: VecF::zero(),
            p_nl: VecF::zero(),
            q: VecF::zero(),

            prev_x: VecF::zero(),
            next_x: VecF::zero(),
            prev_y: VecF::zero(),
            next_y: VecF::zero(),

            tmp_nl0: HeapMatrix::zero(),
            tmp_nl1: HeapMatrix::zero(),
            tmp_nl2: HeapMatrix::zero(),

            resistors: HeapMatrix::zero(),

            variables_is_dirty: true,
            switch_is_dirty: true,

            #[cfg(feature = "stats")]
            stats: Stats::DEFAULT,
        }
    }

    fn reset(&mut self) {
        self.x.reset();
        self.y.reset();
    }

    pub fn set_resistor_state<const LEN: usize>(&mut self, resistors: Matrix<LEN, NODES>) {
        self.resistors.copy_from_slice(resistors.as_slice());
    }

    #[inline]
    pub fn interpolate_unknowns(&mut self) {
        self.x.scalar_mul_sub_into(2.0, &self.prev_x, &mut self.next_x);
        self.y.scalar_mul_sub_into(2.0, &self.prev_y, &mut self.next_y);
        self.prev_x = self.x;
        self.prev_y = self.y;
    }

    /// # Schur
    /// S⁻¹ = (D - CA⁻¹B)⁻¹
    /// make sure:
    /// - a is already factorized,
    /// - b, c, d are already initialized
    /// 
    /// # Synchronization with A⁻¹
    /// Since [`A⁻¹`](Self::a) is a [`HeapWoodbury`], you have to recompute schur everytime
    /// there's an update to the woodbury matrix.
    #[inline]
    pub fn compute_schur(&mut self) -> bool {
        self.a.solve_mat_into(
            &self.b,
            &mut self.tmp_nl0,
            &mut self.tmp_nl1,
            &mut self.tmp_nl2,
            &mut self.a_inv_b
        );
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
        let mut a_inv_p = math::vecf!();
        let mut q_ca_inv_p = math::vecf!();
        // let mut p_by = math::vecf!();
        self.a.solve_vec_into(&self.p_nl, &mut a_inv_p);
        self.q.sub_mat_vec_mul_into(&self.c, &a_inv_p, &mut q_ca_inv_p);
        self.schur.solve_vec_into(&q_ca_inv_p, &mut self.next_y);
        // self.p_nl.sub_mat_vec_mul_into(&self.b, &self.y, &mut p_by);
        // self.a.solve_vec_into(&p_by, &mut self.next_x);
        a_inv_p.sub_mat_vec_mul_into(&self.a_inv_b, &self.next_y, &mut self.next_x);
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
> NonLinearState2<NODES, EXTRA, SWITCHES, NUM_NL> {
    pub fn constant_state_builder(&mut self)
    -> ConstantStateBuilder<'_, NODES, EXTRA, SWITCHES, NUM_NL> {
        ConstantStateBuilder {
            a: &mut self.a,
            b: &mut self.b,
            c: &mut self.c,
            q: &mut self.q,
            num_nl: 0,
        }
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
> NonLinearState2<NODES, EXTRA, SWITCHES, NUM_NL> {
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

    pub fn stamp_potentiometer(
        &mut self,
        n_top: usize,
        n_mid: usize,
        n_bot: usize,
        p: &Potentiometer,
    ) {
        self.a[n_top * NODES + n_top] += p.g_top;
        self.a[n_top * NODES + n_mid] -= p.g_top;
        self.a[n_mid * NODES + n_top] -= p.g_top;
        self.a[n_mid * NODES + n_mid] += p.g_top;

        self.a[n_mid * NODES + n_mid] += p.g_bot;
        self.a[n_mid * NODES + n_bot] -= p.g_bot;
        self.a[n_bot * NODES + n_mid] -= p.g_bot;
        self.a[n_bot * NODES + n_bot] += p.g_bot;
    }

    pub fn stamp_potentiometer_gnd(
        &mut self,
        n_top: usize,
        n_mid: usize,
        p: &Potentiometer,
    ) {
        self.a[n_top * NODES + n_top] += p.g_top;
        self.a[n_top * NODES + n_mid] -= p.g_top;
        self.a[n_mid * NODES + n_top] -= p.g_top;
        self.a[n_mid * NODES + n_mid] += p.g_top;

        self.a[n_mid * NODES + n_mid] += p.g_bot;
    }

    pub fn stamp_vari_resistor(&mut self, n1: usize, n2: usize, vr: &VariResistor) {
        self.a[n1 * NODES + n1] += vr.g;
        self.a[n1 * NODES + n2] -= vr.g;
        self.a[n2 * NODES + n1] -= vr.g;
        self.a[n2 * NODES + n2] += vr.g;
    }

    pub fn stamp_vari_resistor_gnd(&mut self, node: usize, vr: &VariResistor) {
        self.a[node * NODES + node] += vr.g;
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
// Stamp NL-jacobian
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> NonLinearState2<NODES, EXTRA, SWITCHES, NUM_NL> {
    pub fn stamp_triode_conductance(&mut self, g_grid: f64, g_plate: f64, g_m: f64, idx: usize) {
        let offset0 = idx * 2;
        let offset1 = offset0 + 1;

        self.a.c_inv[offset0 * NUM_NL + offset0] = 1.0/g_grid;
        self.a.c_inv[offset1 * NUM_NL + offset0] = -g_m/(g_grid * g_plate);
        self.a.c_inv[offset1 * NUM_NL + offset1] = 1.0/g_plate;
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
> NonLinearState2<NODES, EXTRA, SWITCHES, NUM_NL> {
    pub fn set_input(&mut self, idx: usize, input: f64) {
        let idx = idx + SWITCHES;
        self.q[idx] = input;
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
> NonLinearState2<NODES, EXTRA, SWITCHES, NUM_NL> {
    /// Newton-raphson solver
    pub fn solve<T: Mna2<State = Self>>(&mut self, model: &T) {
        if self.variables_is_dirty {
            self.a.a_inv.matrix.copy_data(&self.resistors);
            model.stamp_linear_state(self);

            if !self.a.initialize() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }
            self.variables_is_dirty = false;
        }

        if self.switch_is_dirty {
            model.update_switch_state(self);
            self.switch_is_dirty = false;
        }

        self.interpolate_unknowns();

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);

            self.p_nl = self.p;
            model.stamp_non_linear(self);

            if !self.a.factorize_update() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }
            if !self.compute_schur() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed3();
                return;
            }

            self.solve_unknown();

            let y_converged = convergence_check(&self.y, &self.next_y);
            let x_converged = convergence_check(&self.x, &self.next_x);
            self.x = self.next_x;
            self.y = self.next_y;

            if x_converged & y_converged {
                #[cfg(feature = "stats")] self.stats.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] self.stats.diverged();
    }
}

const ABS_TOL: f64 = 1e-6;
const REL_TOL: f64 = 1e-3;

#[inline(always)]
#[cfg(not(target_feature = "neon"))]
pub fn convergence_check<const ELEM: usize>(prev: &VecF<ELEM>, next: &VecF<ELEM>) -> bool {
    let mut delta_norm: f64 = 0.0;
    let mut prev_norm: f64 = 0.0;

    for i in 0..ELEM {
        let p = prev[i];
        let d = next[i] - p;
        delta_norm = delta_norm.max(d.abs());
        prev_norm = prev_norm.max(p.abs());
    }

    delta_norm < ABS_TOL + REL_TOL * prev_norm
}

#[inline(always)]
#[cfg(target_feature = "neon")]
pub fn convergence_check<const ELEM: usize>(prev: &VecF<ELEM>, next: &VecF<ELEM>) -> bool {
    let mut dv0 = unsafe { vdupq_n_f64(0.0) };
    let mut dv1 = unsafe { vdupq_n_f64(0.0) };
    let mut pv0 = unsafe { vdupq_n_f64(0.0) };
    let mut pv1 = unsafe { vdupq_n_f64(0.0) };

    let mut j = 0;
    while j + 4 <= ELEM {
        unsafe {
            let prev_v = vld1q_f64_x2(prev.ptr(j));
            let next_v = vld1q_f64_x2(next.ptr(j));

            dv0 = vmaxq_f64(dv0, vabdq_f64(next_v.0, prev_v.0));
            dv1 = vmaxq_f64(dv1, vabdq_f64(next_v.1, prev_v.1));
            pv0 = vmaxq_f64(pv0, vabsq_f64(prev_v.0));
            pv1 = vmaxq_f64(pv1, vabsq_f64(prev_v.1));
        }
        j += 4;
    }

    let mut dv = unsafe { vmaxq_f64(dv0, dv1) };
    let mut pv = unsafe { vmaxq_f64(pv0, pv1) };

    if j + 2 <= ELEM {
        unsafe {
            let prev_v = vld1q_f64(prev.ptr(j));
            let next_v = vld1q_f64(next.ptr(j));
            dv = vmaxq_f64(dv, vabdq_f64(next_v, prev_v));
            pv = vmaxq_f64(pv, vabsq_f64(prev_v));
        }
        j += 2;
    }

    let mut delta_norm = unsafe { vmaxvq_f64(dv) };
    let mut prev_norm = unsafe { vmaxvq_f64(pv) };

    if j < ELEM {
        let p = prev[j];
        let d = p - next[j];
        delta_norm = delta_norm.max(d.abs());
        prev_norm = prev_norm.max(p.abs());
    }

    delta_norm < ABS_TOL + REL_TOL * prev_norm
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
    a: &'a mut HeapWoodbury<NODES, NUM_NL>,
    b: &'a mut HeapMatrix<NODES, EXTRA>,
    c: &'a mut HeapMatrix<EXTRA, NODES>,
    q: &'a mut VecF<EXTRA>,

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

    pub fn stamp_non_linear_incident(&mut self, n_g: usize, n_p: usize, n_k: usize) -> &mut Self {
        let offset_0 = self.num_nl * NODES;
        let offset_1 = (self.num_nl + 1) * NODES;

        self.a.v[offset_0 + n_g] = 1.0;
        self.a.v[offset_0 + n_k] = -1.0;
        self.a.v[offset_1 + n_p] = 1.0;
        self.a.v[offset_1 + n_k] = -1.0;

        let idx_0 = self.num_nl;
        let idx_1 = self.num_nl + 1;

        self.a.u[n_g * NUM_NL + idx_0] = 1.0;
        self.a.u[n_k * NUM_NL + idx_0] = -1.0;
        self.a.u[n_p * NUM_NL + idx_1] = 1.0;
        self.a.u[n_k * NUM_NL + idx_1] = -1.0;

        self.num_nl += 2;
        self
    }

    pub fn stamp_non_linear_incident_grounded(&mut self, n_g: usize, n_p: usize) -> &mut Self {
        let offset_0 = self.num_nl * NODES;
        let offset_1 = (self.num_nl + 1) * NODES;

        self.a.v[offset_0 + n_g] = 1.0;
        self.a.v[offset_1 + n_p] = 1.0;

        let idx_0 = self.num_nl;
        let idx_1 = self.num_nl + 1;

        self.a.u[n_g * NUM_NL + idx_0] = 1.0;
        self.a.u[n_p * NUM_NL + idx_1] = 1.0;

        self.num_nl += 2;
        self
    }

    pub fn stamp_switch_incident(&mut self, n1: usize, n2: usize, idx: usize) -> &mut Self {
        self.b[n1 * EXTRA + idx] = 1.0;
        self.b[n2 * EXTRA + idx] = -1.0;
        self
    }

    pub fn stamp_switch_incident_gnd(&mut self, node: usize, idx: usize) -> &mut Self {
        self.b[node * EXTRA + idx] = 1.0;
        self
    }

    pub fn finish(&mut self) {
        assert_eq!(self.num_nl, NUM_NL)
    }
}

// ================================================================
// Circuit Wrapper
// ================================================================

pub struct Circuit2<T: Mna2> {
    pub model: T,
    pub state: T::State
}

impl<
    T: Mna2<State = NonLinearState2<NODES, EXTRA, SWITCHES, NUM_NL>>,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
>Circuit2<T> {
    pub fn new(sample_rate: f64) -> Self {
        let mut state = T::State::new();

        let model = T::new(sample_rate);
        model.stamp_resistors(&mut state);
        model.stamp_constant_state(&mut state);

        Self {
            model,
            state,
        }
    }

    pub fn set_sample_rate(&mut self, new: f64, old: f64) {
        self.model.update_sample_rate(new, old);
    }

    pub fn process(&mut self, input: f64) -> f64 {
        self.state.reset_rhs();
        self.model.stamp_reactive_state(&mut self.state);
        self.model.set_input(&mut self.state, input);
        self.model.process(&mut self.state)
    }
}

pub trait MnaState2 {
    fn new() -> Self;
    fn reset_rhs(&mut self);
    fn set_variable_dirty(&mut self);
    fn set_switch_dirty(&mut self);
}

impl<const NODES: usize, const EXTRA: usize, const SWITCHES: usize, const NUM_NL: usize>
MnaState2 for NonLinearState2<NODES, EXTRA, SWITCHES, NUM_NL> {
    fn new() -> Self {
        Self::init()
    }

    fn reset_rhs(&mut self) {
        self.p = math::vecf!();
    }

    fn set_variable_dirty(&mut self) {
        self.variables_is_dirty = true;
    }

    fn set_switch_dirty(&mut self) {
        self.switch_is_dirty = true;
    }
}

pub trait Mna2 {
    type State: MnaState2;

    fn new(sample_rate: f64) -> Self;
    fn update_sample_rate(&mut self, new: f64, old: f64);
    fn stamp_resistors(&self, state: &mut Self::State);
    fn stamp_constant_state(&self, state: &mut Self::State);
    fn stamp_linear_state(&self, state: &mut Self::State);
    fn update_switch_state(&self, state: &mut Self::State);
    fn stamp_reactive_state(&self, state: &mut Self::State);
    fn stamp_non_linear(&self, state: &mut Self::State);
    fn set_input(&self, state: &mut Self::State, input: f64);
    fn process(&mut self, state: &mut Self::State) -> f64;
}
