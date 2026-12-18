use math::stack::matrix::Matrix;
use math::stack::lu::LUMatrix;
use math::vector::VecF;
use math::vecf;

use crate::components::linear::*;
use crate::components::opamp::*;

#[cfg(feature = "stats")]
use crate::stats::*;

pub struct LinearState<const NODES: usize, const ELEM: usize, const LEN: usize> {
    pub a: LUMatrix<LEN, ELEM>,
    pub b: VecF<ELEM>,
    pub x: VecF<ELEM>,

    pub(crate) resistors: Matrix<LEN, ELEM>,

    pub(crate) is_dirty: bool,

    // --- debug stats ---
    #[cfg(feature = "stats")]
    pub stats: Stats
}

impl<const NODES: usize, const ELEM: usize, const LEN: usize>
LinearState<NODES, ELEM, LEN> {
    pub const fn new() -> Self {
        Self {
            a: LUMatrix::INIT,
            b: vecf!(),
            x: vecf!(),
            resistors: Matrix::ZERO,
            is_dirty: true,

            #[cfg(feature = "stats")]
            stats: Stats::DEFAULT,
        }
    }

    pub fn set_resistors(&mut self, resistors: Matrix<LEN, ELEM>) {
        self.resistors = resistors;
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn clean_dirty_state_if_necessary<T>(&mut self, model: &T) -> bool
    where
        T: crate::circuit::Mna<State = Self> {
        if self.is_dirty {
            self.a.matrix = self.resistors;
            model.stamp_linear(self);

            if !self.a.factorize() {
                self.x = math::vecf!();
                #[cfg(feature = "stats")] self.stats.failed1();
                return false;
            }

            self.is_dirty = false;
        }
        true
    }

    // ================================================================
    // Linear stamps
    // ================================================================

    pub fn stamp_vari_resistor(&mut self, n1: usize, n2: usize, pot: &Potentiometer2) {
        self.a[n1 * ELEM + n1] += pot.g;
        self.a[n1 * ELEM + n2] -= pot.g;
        self.a[n2 * ELEM + n1] -= pot.g;
        self.a[n2 * ELEM + n2] += pot.g;
    }

    pub fn stamp_vari_resistor_gnd(&mut self, node: usize, pot: &Potentiometer2) {
        self.a[node * ELEM + node] += pot.g;
    }

    pub fn stamp_potentiometer(
        &mut self,
        n_top: usize,
        n_mid: usize,
        n_bot: usize,
        pot: &Potentiometer3
    ) {
        self.a[n_top * ELEM + n_top] += pot.g_top;
        self.a[n_top * ELEM + n_mid] -= pot.g_top;
        self.a[n_mid * ELEM + n_top] -= pot.g_top;
        self.a[n_mid * ELEM + n_mid] += pot.g_top;

        self.a[n_mid * ELEM + n_mid] += pot.g_bot;
        self.a[n_mid * ELEM + n_bot] -= pot.g_bot;
        self.a[n_bot * ELEM + n_mid] -= pot.g_bot;
        self.a[n_bot * ELEM + n_bot] += pot.g_bot;
    }

    pub fn stamp_potentiometer_gnd(&mut self, n_top: usize, n_mid: usize, pot: &Potentiometer3) {
        self.a[n_top * ELEM + n_top] += pot.g_top;
        self.a[n_top * ELEM + n_mid] -= pot.g_top;
        self.a[n_mid * ELEM + n_top] -= pot.g_top;
        self.a[n_mid * ELEM + n_mid] += pot.g_top;

        self.a[n_mid * ELEM + n_mid] += pot.g_bot;
    }

    pub fn stamp_capacitor(&mut self, n1: usize, n2: usize, c: &Capacitor) {
        self.a[n1 * ELEM + n1] += c.g;
        self.a[n1 * ELEM + n2] -= c.g;
        self.a[n2 * ELEM + n1] -= c.g;
        self.a[n2 * ELEM + n2] += c.g;
    }

    pub fn stamp_capacitor_gnd(&mut self, node: usize, c: &Capacitor) {
        self.a[node * ELEM + node] += c.g;
    }

    pub fn stamp_inductor(&mut self, n1: usize, n2: usize, l: &Inductor) {
        self.a[n1 * ELEM + n1] += l.g;
        self.a[n1 * ELEM + n2] -= l.g;
        self.a[n2 * ELEM + n1] -= l.g;
        self.a[n2 * ELEM + n2] += l.g;
    }

    pub fn stamp_inductor_gnd(&mut self, node: usize, l: &Inductor) {
        self.a[node * ELEM + node] += l.g;
    }

    // ================================================================
    // Switch
    // ================================================================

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
        self.a[n_1 * ELEM + idx] = 1.0;
        self.a[n_2 * ELEM + idx] = -1.0;
        self.a[idx * ELEM + n_1] = p;
        self.a[idx * ELEM + n_2] = -p;
        self.a[idx * ELEM + idx] = 1.0 - p;
    }

    pub fn stamp_switch_ideal_gnd(
        &mut self,
        n_0: usize,
        total_switches: usize,
        idx: usize,
        closed: bool
    ) {
        let p = closed as u8 as f64;
        let idx = NODES - total_switches + idx;
        self.a[n_0 * ELEM + idx] = 1.0;
        self.a[idx * ELEM + n_0] = p;
        self.a[idx * ELEM + idx] = 1.0 - p;
    }

    // ================================================================
    // Stamp voltage source
    // ================================================================

    pub fn stamp_voltage_source_a(&mut self, n_p: usize, n_n: usize, v_idx: usize) {
        let idx = NODES + v_idx;
        self.a[n_p * ELEM + idx] += 1.0;
        self.a[n_n * ELEM + idx] -= 1.0;
        self.a[idx * ELEM + n_n] -= 1.0;
        self.a[idx * ELEM + n_p] += 1.0;
    }

    pub fn stamp_voltage_source_a_gnd(&mut self, node: usize, v_idx: usize) {
        let idx = NODES + v_idx;
        self.a[node * ELEM + idx] += 1.0;
        self.a[idx * ELEM + node] += 1.0;
    }

    #[inline]
    pub fn set_input(&mut self, v_idx: usize, voltage: f64) {
        self.b[NODES + v_idx] = voltage;
    }

    // ================================================================
    // Op Amps
    // ================================================================

    pub fn stamp_opamp_vcvs_pure(
        &mut self,
        n_p: usize,
        n_n: usize,
        n_o: usize,
        v_idx: usize,
    ) {
        let idx = NODES + v_idx;
        let idx_offset = idx * ELEM;

        self.a[n_o * ELEM + idx] = 1.0;
        self.a[idx_offset + n_p] = 1.0;
        self.a[idx_offset + n_n] = -1.0;
    }

    pub fn stamp_opamp_vcvs(
        &mut self,
        n_p: usize,
        n_n: usize,
        n_o: usize,
        v_idx: usize,
        op_amp: OpAmpKind,
    ) {
        let params = op_amp.params();
        let idx = NODES + v_idx;
        let idx_offset = idx * ELEM;

        self.a[n_o * ELEM + idx] = 1.0;
        self.a[idx_offset + n_p] = 1.0;
        self.a[idx_offset + n_n] = -1.0;

        self.a[n_o * ELEM + n_o] += params.r_out.recip();

        let g_in = params.r_in.recip();
        let n_p_offset = n_p * ELEM;
        let n_n_offset = n_n * ELEM;

        self.a[n_p_offset + n_p] += g_in;
        self.a[n_p_offset + n_n] -= g_in;
        self.a[n_n_offset + n_p] -= g_in;
        self.a[n_n_offset + n_n] += g_in;
    }

    pub fn stamp_opamp_vccs(
        &mut self,
        n_p: usize,
        n_n: usize,
        n_o: usize,
        op_amp: OpAmpKind,
    ) {
        let params = op_amp.params();
        let g_out = params.r_out.recip();
        let gm = params.a_ol * g_out;
        let g_in = params.r_in.recip();

        let n_o_offset = n_o * ELEM;
        self.a[n_o_offset + n_p] += gm;
        self.a[n_o_offset + n_n] -= gm;
        self.a[n_o_offset + n_o] += g_out;

        let n_p_offset = n_p * ELEM;
        let n_n_offset = n_n * ELEM;
        self.a[n_p_offset + n_p] += g_in;
        self.a[n_p_offset + n_n] -= g_in;
        self.a[n_n_offset + n_p] -= g_in;
        self.a[n_n_offset + n_n] += g_in;
    }

    pub fn stamp_opamp_vccs_inverting(
        &mut self,
        n_n: usize,
        n_o: usize,
        op_amp: OpAmpKind,
    ) {
        let params = op_amp.params();
        let g_out = params.r_out.recip();
        let gm = params.a_ol * g_out;
        let g_in = params.r_in.recip();

        self.a[n_o * ELEM + n_n] -= gm;
        self.a[n_o * ELEM + n_o] += g_out;
        self.a[n_n * ELEM + n_n] += g_in;
    }

    // ================================================================
    // Transformer
    // ================================================================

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

        self.a[n0_top * ELEM + idx0_top] += 1.0;
        self.a[n0_mid * ELEM + idx0_top] -= 1.0;
        self.a[n0_mid * ELEM + idx0_bot] -= 1.0;
        self.a[n0_bot * ELEM + idx0_bot] += 1.0;
        self.a[n1_top * ELEM + idx1_top] += 1.0;
    }

    // ================================================================
    // Z-state
    // ================================================================

    #[inline]
    pub fn stamp_capacitor_z_state(&mut self, n1: usize, n2: usize, c: &Capacitor) {
        self.b[n1] += c.z_state;
        self.b[n2] -= c.z_state;
    }

    #[inline]
    pub fn stamp_capacitor_z_state_gnd(&mut self, node: usize, c: &Capacitor) {
        self.b[node] += c.z_state
    }

    #[inline]
    pub fn stamp_inductor_z_state(&mut self, n1: usize, n2: usize, l: &Inductor) {
        self.b[n1] -= l.z_state;
        self.b[n2] += l.z_state;
    }

    #[inline]
    pub fn stamp_inductor_z_state_gnd(&mut self, node: usize, l: &Inductor) {
        self.b[node] -= l.z_state;
    }

    #[inline]
    pub fn update_capacitor_z_state(&self, n1: usize, n2: usize, c: &mut Capacitor) {
        c.update_z_state(self.x[n1] - self.x[n2]);
    }

    #[inline]
    pub fn update_capacitor_z_state_gnd(&self, node: usize, c: &mut Capacitor) {
        c.update_z_state(self.x[node]);
    }

    #[inline]
    pub fn update_inductor_z_state(&self, n1: usize, n2: usize, l: &mut Inductor) {
        l.update_z_state(self.x[n1] - self.x[n2]);
    }
}
