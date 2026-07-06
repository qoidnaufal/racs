use math::heap::heap_matrix::HeapMatrix;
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
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> {
    pub a: HeapWoodbury<ELEM, NUM_NL>,
    pub x: VecF<ELEM>,
    pub b: VecF<ELEM>,
    pub b_nl: VecF<ELEM>,

    prev_x: VecF<ELEM>,
    pub next_x: VecF<ELEM>,

    pub resistors: HeapMatrix<ELEM>,

    is_dirty: bool,

    #[cfg(feature = "stats")]
    pub stats: Stats
}

// ================================================================
// State
// ================================================================

impl<
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL> {
    pub fn init() -> Self {
        Self {
            a: HeapWoodbury::new(),
            x: VecF::zero(),
            b: VecF::zero(),
            b_nl: VecF::zero(),
            prev_x: VecF::zero(),
            next_x: VecF::zero(),
            resistors: HeapMatrix::zero(),
            is_dirty: true,

            #[cfg(feature = "stats")]
            stats: Stats::DEFAULT,
        }
    }

    fn reset(&mut self) {
        self.x.reset();
    }

    pub fn set_resistor_state<const LEN: usize>(&mut self, resistors: Matrix<LEN, ELEM>) {
        self.resistors.copy_from_slice(resistors.as_slice());
    }

    #[inline]
    pub fn interpolate_unknowns(&mut self) {
        self.x.scalar_mul_sub_into(2.0, &self.prev_x, &mut self.next_x);
        self.prev_x = self.x;
    }

    // /// # Schur
    // /// S⁻¹ = (D - CA⁻¹B)⁻¹
    // /// make sure:
    // /// - a is already factorized,
    // /// - b, c, d are already initialized
    // /// 
    // /// # Synchronization with A⁻¹
    // /// Since [`A⁻¹`](Self::a) is a [`HeapWoodbury`], you have to recompute schur everytime
    // /// there's an update to the woodbury matrix.
    // #[inline]
    // pub fn compute_schur(&mut self) -> bool {
    //     self.a.solve_mat_into(
    //         &self.b,
    //         &mut self.tmp_nl0,
    //         &mut self.tmp_nl1,
    //         &mut self.tmp_nl2,
    //         &mut self.a_inv_b
    //     );
    //     self.d.sub_mat_mul_into(&self.c, &self.a_inv_b, &mut self.schur.matrix);
    //     self.schur.factorize()
    // }

    // /// │ A B │.│x│ = │p│ 
    // /// │ C D │ │y│   │q│
    // ///
    // /// Ax + By = p  =>  x = A⁻¹(p - By)
    // /// Cx + Dy = q
    // /// 
    // /// --- step1: solve y ---
    // /// 
    // /// C(A⁻¹(p - By)) + Dy = q
    // /// CA⁻¹p - CA⁻¹By + Dy = q
    // /// 
    // /// (D - CA⁻¹B)y = q - CA⁻¹p
    // /// q' = q - CA⁻¹p
    // /// 
    // /// Sy = q' => S⁻¹ = (D - CA⁻¹B)⁻¹
    // /// y = (D - CA⁻¹B)⁻¹(q - CA⁻¹p)
    // /// 
    // /// --- step2: solve x ---
    // /// 
    // /// x = A⁻¹(p - By)
    // /// x = A⁻¹p - A⁻¹By
    // pub fn solve_unknown(&mut self) {
    //     let mut a_inv_p = math::vecf!();
    //     let mut q_ca_inv_p = math::vecf!();
    //     self.a.solve_vec_into(&self.b_nl, &mut a_inv_p);
    //     self.q.sub_mat_vec_mul_into(&self.c, &a_inv_p, &mut q_ca_inv_p);
    //     self.schur.solve_vec_into(&q_ca_inv_p, &mut self.next_y);
    //     a_inv_p.sub_mat_vec_mul_into(&self.a_inv_b, &self.next_y, &mut self.next_x);
    // }

    pub fn get_voltage(&self, node: usize) -> f64 {
        self.x[node]
    }
}

// ================================================================
// Stamp lhs
// ================================================================

impl<
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL> {
    pub fn set_voltage_source(&mut self, node: usize, v_idx: usize) {
        let idx = NODES + SWITCHES + v_idx;
        self.a[node * ELEM + idx] += 1.0;
        self.a[idx * ELEM + node] += 1.0;
    }

    /// Update switch state happens on c & d
    pub fn stamp_switch(
        &mut self,
        n_1: usize,
        n_2: usize,
        idx: usize,
        closed: bool
    ) {
        let p = closed as u8 as f64;
        let idx = NODES + idx;
        self.a[n_1 * ELEM + idx] = 1.0;
        self.a[n_2 * ELEM + idx] = -1.0;
        self.a[idx * ELEM + n_1] = p;
        self.a[idx * ELEM + n_2] = -p;
        self.a[idx * ELEM + idx] = 1.0 - p;
    }

    pub fn stamp_switch_gnd(
        &mut self,
        n_0: usize,
        idx: usize,
        closed: bool
    ) {
        let p = closed as u8 as f64;
        let idx = NODES + idx;
        self.a[n_0 * ELEM + idx] = 1.0;
        self.a[idx * ELEM + n_0] = p;
        self.a[idx * ELEM + idx] = 1.0 - p;
    }

    pub fn stamp_potentiometer(
        &mut self,
        n_top: usize,
        n_mid: usize,
        n_bot: usize,
        pot: &Potentiometer,
    ) {
        let n_top_offset = n_top * ELEM;
        let n_mid_offset = n_mid * ELEM;
        let n_bot_offset = n_bot * ELEM;

        self.a[n_top_offset + n_top] += pot.g_top;
        self.a[n_top_offset + n_mid] -= pot.g_top;
        self.a[n_mid_offset + n_top] -= pot.g_top;
        self.a[n_mid_offset + n_mid] += pot.g_top;

        self.a[n_mid_offset + n_mid] += pot.g_bot;
        self.a[n_mid_offset + n_bot] -= pot.g_bot;
        self.a[n_bot_offset + n_mid] -= pot.g_bot;
        self.a[n_bot_offset + n_bot] += pot.g_bot;
    }

    pub fn stamp_potentiometer_gnd(
        &mut self,
        n_top: usize,
        n_mid: usize,
        pot: &Potentiometer,
    ) {
        let n_top_offset = n_top * ELEM;
        let n_mid_offset = n_mid * ELEM;

        self.a[n_top_offset + n_top] += pot.g_top;
        self.a[n_top_offset + n_mid] -= pot.g_top;
        self.a[n_mid_offset + n_top] -= pot.g_top;
        self.a[n_mid_offset + n_mid] += pot.g_top;

        self.a[n_mid_offset + n_mid] += pot.g_bot;
    }

    pub fn stamp_vari_resistor(&mut self, n1: usize, n2: usize, vr: &VariResistor) {
        self.a[n1 * ELEM + n1] += vr.g;
        self.a[n1 * ELEM + n2] -= vr.g;
        self.a[n2 * ELEM + n1] -= vr.g;
        self.a[n2 * ELEM + n2] += vr.g;
    }

    pub fn stamp_vari_resistor_gnd(&mut self, node: usize, vr: &VariResistor) {
        self.a[node * ELEM + node] += vr.g;
    }
}

// ================================================================
// Stamp NL-jacobian
// ================================================================

impl<
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL> {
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
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL> {
    pub fn set_input(&mut self, idx: usize, input: f64) {
        self.b[idx + NODES + SWITCHES] = input;
    }

    pub fn stamp_current_source(&mut self, n_1: usize, n_2: usize, i: f64) {
        self.b_nl[n_1] -= i;
        self.b_nl[n_2] += i;
    }

    pub fn stamp_current_source_grounded(&mut self, node: usize, i: f64) {
        self.b_nl[node] -= i;
    }
}

// ================================================================
// Newton-raphson solver
// ================================================================

const MAX_ITER: usize = 10;

impl<
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL> {
    /// Newton-raphson solver
    pub fn solve<T: Mna2<State = Self>>(&mut self, model: &T) {
        if self.is_dirty {
            self.a.a_inv.matrix.copy_data(&self.resistors);
            model.stamp_linear_state(self);

            if !self.a.initialize() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }
            self.is_dirty = false;
        }

        self.interpolate_unknowns();

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);

            self.b_nl = self.b;
            model.stamp_non_linear(self);

            if !self.a.factorize_update() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }

            self.a.solve_vec_into(&self.b_nl, &mut self.next_x);
            let converged = crate::solver::convergence_check(&self.x, &self.next_x);
            self.x = self.next_x;

            if converged {
                #[cfg(feature = "stats")] self.stats.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] self.stats.diverged();
    }
}

// ================================================================
// Non Linear State Builder
// ================================================================

impl<
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL> {
    pub fn nl_state_builder(&mut self) -> NLStateBuilder<'_, ELEM, NUM_NL> {
        NLStateBuilder {
            a: &mut self.a,
            num_nl: 0,
        }
    }
}

pub struct NLStateBuilder<
    'a,
    const ELEM: usize,
    const NUM_NL: usize,
> {
    a: &'a mut HeapWoodbury<ELEM, NUM_NL>,
    num_nl: usize,
}

impl<
    const ELEM: usize,
    const NUM_NL: usize,
> NLStateBuilder<'_, ELEM, NUM_NL> {
    pub fn stamp_incident(&mut self, n_g: usize, n_p: usize, n_k: usize) -> &mut Self {
        let offset_0 = self.num_nl * ELEM;
        let offset_1 = (self.num_nl + 1) * ELEM;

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

    pub fn stamp_incident_gnd(&mut self, n_g: usize, n_p: usize) -> &mut Self {
        let offset_0 = self.num_nl * ELEM;
        let offset_1 = (self.num_nl + 1) * ELEM;

        self.a.v[offset_0 + n_g] = 1.0;
        self.a.v[offset_1 + n_p] = 1.0;

        let idx_0 = self.num_nl;
        let idx_1 = self.num_nl + 1;

        self.a.u[n_g * NUM_NL + idx_0] = 1.0;
        self.a.u[n_p * NUM_NL + idx_1] = 1.0;

        self.num_nl += 2;
        self
    }

    pub fn finish(&mut self) {
        assert_eq!(self.num_nl, NUM_NL);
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
    T: Mna2<State = NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL>>,
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
>Circuit2<T> {
    pub fn new(sample_rate: f64) -> Self {
        let mut state = T::State::new();

        let model = T::new(sample_rate);
        model.stamp_resistors(&mut state);
        model.build_non_linear_incident(&mut state);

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
    fn set_dirty(&mut self);
}

impl<const ELEM: usize, const NODES: usize, const SWITCHES: usize, const NUM_NL: usize>
MnaState2 for NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL> {
    fn new() -> Self {
        Self::init()
    }

    fn reset_rhs(&mut self) {
        self.b = math::vecf!();
    }

    fn set_dirty(&mut self) {
        self.is_dirty = true;
    }
}

pub trait Mna2 {
    type State: MnaState2;

    fn new(sample_rate: f64) -> Self;
    fn update_sample_rate(&mut self, new: f64, old: f64);
    fn stamp_resistors(&self, state: &mut Self::State);
    fn stamp_linear_state(&self, state: &mut Self::State);
    fn stamp_reactive_state(&self, state: &mut Self::State);
    fn build_non_linear_incident(&self, state: &mut Self::State);
    fn stamp_non_linear(&self, state: &mut Self::State);
    fn set_input(&self, state: &mut Self::State, input: f64);
    fn process(&mut self, state: &mut Self::State) -> f64;
}
