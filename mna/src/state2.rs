use math::heap::heap_matrix::HeapMatrix;
use math::heap::heap_woodbury::HeapWoodbury;
use math::matrix::Matrix;
use math::vector::VecF;

use crate::components::linear::{Potentiometer, VariResistor};

#[cfg(feature = "stats")]
use crate::stats::Stats;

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

    pub(crate) prev_x: VecF<ELEM>,
    pub next_x: VecF<ELEM>,

    pub resistors: HeapMatrix<ELEM>,

    pub(crate) is_dirty: bool,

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

    pub(crate) fn reset(&mut self) {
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

    #[inline]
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
    #[inline]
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
    #[inline]
    pub fn set_input(&mut self, idx: usize, input: f64) {
        self.b[idx + NODES + SWITCHES] = input;
    }

    #[inline]
    pub fn stamp_current_source(&mut self, n_1: usize, n_2: usize, i: f64) {
        self.b_nl[n_1] -= i;
        self.b_nl[n_2] += i;
    }

    #[inline]
    pub fn stamp_current_source_grounded(&mut self, node: usize, i: f64) {
        self.b_nl[node] -= i;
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
    pub fn stamp_triode_incident(&mut self, n_g: usize, n_p: usize, n_k: usize) -> &mut Self {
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

    pub fn stamp_triode_incident_gnd(&mut self, n_g: usize, n_p: usize) -> &mut Self {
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

pub struct Circuit2<T: MnaCircuit> {
    pub model: T,
    pub state: T::State
}

impl<T: MnaCircuit>Circuit2<T> {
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

    pub fn set_dirty(&mut self) {
        self.state.set_dirty();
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

pub trait MnaCircuit {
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
