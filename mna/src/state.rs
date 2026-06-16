use math::vector::VecF;
use math::lu::LUMatrix;
use math::vecf;
use components::linear::*;
use components::opamp::OpAmp;

#[cfg(feature = "stats")]
use crate::stats::*;

pub const GND: usize = usize::MAX;

/// NODES => Nodes + Switches
/// ELEM  => NODES + Voltage Sources
/// LEN   => ELEM * ELEM
pub struct MnaState<const NODES: usize, const ELEM: usize, const LEN: usize> {
    pub a: LUMatrix<LEN, ELEM>,
    pub x: VecF<ELEM>,
    pub b: VecF<ELEM>,

    // ==================================
    // cached linear state
    // ==================================

    pub a_linear: LUMatrix<LEN, ELEM>,
    pub b_linear: VecF<ELEM>,
    pub prev_x: VecF<ELEM>,

    pub base_sample_rate: f64,
    pub sample_rate: f64,
    pub is_dirty: bool,

    // --- debug stats ---
    #[cfg(feature = "stats")]
    pub stats: Stats
}

impl<const NODES: usize, const ELEM: usize, const LEN: usize>
MnaState<NODES, ELEM, LEN> {
    pub const fn new(sample_rate: f64, oversampling: f64) -> Self {
        let base_sample_rate = sample_rate;
        let sample_rate = sample_rate * oversampling;
        Self {
            a: LUMatrix::INIT,
            x: vecf!(),
            b: vecf!(),
            a_linear: LUMatrix::INIT,
            b_linear: vecf!(),
            prev_x: vecf!(),
            base_sample_rate,
            sample_rate,
            is_dirty: true,

            #[cfg(feature = "stats")]
            stats: Stats::DEFAULT,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64, oversampling: f64) {
        self.base_sample_rate = sample_rate;
        self.sample_rate = sample_rate * oversampling;
        self.is_dirty = true;
    }

    // ================================================================
    // Linear stamps
    // ================================================================

    pub fn stamp_resistor(&mut self, n1: usize, n2: usize, r: &Resistor) {
        self.a_linear[n1 * ELEM + n1] += r.g;
        self.a_linear[n1 * ELEM + n2] -= r.g;
        self.a_linear[n2 * ELEM + n1] -= r.g;
        self.a_linear[n2 * ELEM + n2] += r.g;
    }

    pub fn stamp_resistor_gnd(&mut self, node: usize, r: &Resistor) {
        self.a_linear[node * ELEM + node] += r.g;
    }

    pub fn stamp_vari_resistor(&mut self, n1: usize, n2: usize, pot: &VariResistor) {
        self.a_linear[n1 * ELEM + n1] += pot.g;
        self.a_linear[n1 * ELEM + n2] -= pot.g;
        self.a_linear[n2 * ELEM + n1] -= pot.g;
        self.a_linear[n2 * ELEM + n2] += pot.g;
    }

    pub fn stamp_vari_resistor_gnd(&mut self, node: usize, pot: &VariResistor) {
        self.a_linear[node * ELEM + node] += pot.g;
    }

    pub fn stamp_potentiometer(
        &mut self,
        n_top: usize,
        n_mid: usize,
        n_bot: usize,
        pot: &Potentiometer
    ) {
        self.a_linear[n_top * ELEM + n_top] += pot.g_top;
        self.a_linear[n_top * ELEM + n_mid] -= pot.g_top;
        self.a_linear[n_mid * ELEM + n_top] -= pot.g_top;
        self.a_linear[n_mid * ELEM + n_mid] += pot.g_top;

        self.a_linear[n_mid * ELEM + n_mid] += pot.g_bot;
        self.a_linear[n_mid * ELEM + n_bot] -= pot.g_bot;
        self.a_linear[n_bot * ELEM + n_mid] -= pot.g_bot;
        self.a_linear[n_bot * ELEM + n_bot] += pot.g_bot;
    }

    pub fn stamp_potentiometer_gnd(&mut self, n_top: usize, n_mid: usize, pot: &Potentiometer) {
        self.a_linear[n_top * ELEM + n_top] += pot.g_top;
        self.a_linear[n_top * ELEM + n_mid] -= pot.g_top;
        self.a_linear[n_mid * ELEM + n_top] -= pot.g_top;
        self.a_linear[n_mid * ELEM + n_mid] += pot.g_top;

        self.a_linear[n_mid * ELEM + n_mid] += pot.g_bot;
    }

    pub fn stamp_capacitor(&mut self, n1: usize, n2: usize, c: &Capacitor) {
        self.a_linear[n1 * ELEM + n1] += c.g;
        self.a_linear[n1 * ELEM + n2] -= c.g;
        self.a_linear[n2 * ELEM + n1] -= c.g;
        self.a_linear[n2 * ELEM + n2] += c.g;
    }

    pub fn stamp_capacitor_gnd(&mut self, node: usize, c: &Capacitor) {
        self.a_linear[node * ELEM + node] += c.g;
    }

    pub fn stamp_inductor(&mut self, n1: usize, n2: usize, l: &Inductor) {
        self.a_linear[n1 * ELEM + n1] += l.g;
        self.a_linear[n1 * ELEM + n2] -= l.g;
        self.a_linear[n2 * ELEM + n1] -= l.g;
        self.a_linear[n2 * ELEM + n2] += l.g;
    }

    pub fn stamp_inductor_gnd(&mut self, node: usize, l: &Inductor) {
        self.a_linear[node * ELEM + node] += l.g;
    }

    pub fn stamp_rc(&mut self, n1: usize, n2: usize, rc: &FoldedRC) {
        self.a_linear[n1 * ELEM + n1] += rc.g;
        self.a_linear[n1 * ELEM + n2] -= rc.g;
        self.a_linear[n2 * ELEM + n1] -= rc.g;
        self.a_linear[n2 * ELEM + n2] += rc.g;
    }

    pub fn stamp_rc_gnd(&mut self, node: usize, rc: &FoldedRC) {
        self.a_linear[node * ELEM + node] += rc.g
    }

    pub fn stamp_rl(&mut self, n1: usize, n2: usize, rl: &FoldedRL) {
        self.a_linear[n1 * ELEM + n1] += rl.g;
        self.a_linear[n1 * ELEM + n2] -= rl.g;
        self.a_linear[n2 * ELEM + n1] -= rl.g;
        self.a_linear[n2 * ELEM + n2] += rl.g;
    }

    pub fn stamp_rl_gnd(&mut self, node: usize, rl: &FoldedRL) {
        self.a_linear[node * ELEM + node] += rl.g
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
        self.a_linear[n_1 * ELEM + idx] = 1.0;
        self.a_linear[n_2 * ELEM + idx] = -1.0;
        self.a_linear[idx * ELEM + n_1] = p;
        self.a_linear[idx * ELEM + n_2] = -p;
        self.a_linear[idx * ELEM + idx] = 1.0 - p;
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
        self.a_linear[n_0 * ELEM + idx] = 1.0;
        self.a_linear[idx * ELEM + n_0] = p;
        self.a_linear[idx * ELEM + idx] = 1.0 - p;
    }

    // ================================================================
    // Stamp voltage source
    // ================================================================

    pub fn stamp_voltage_source_a(&mut self, n_p: usize, n_n: usize, v_idx: usize) {
        let idx = NODES + v_idx;
        self.a_linear[n_p * ELEM + idx] += 1.0;
        self.a_linear[n_n * ELEM + idx] -= 1.0;
        self.a_linear[idx * ELEM + n_n] -= 1.0;
        self.a_linear[idx * ELEM + n_p] += 1.0;
    }

    pub fn stamp_voltage_source_a_gnd(&mut self, node: usize, v_idx: usize) {
        let idx = NODES + v_idx;
        self.a_linear[node * ELEM + idx] += 1.0;
        self.a_linear[idx * ELEM + node] += 1.0;
    }

    #[inline]
    pub fn set_input(&mut self, v_idx: usize, voltage: f64) {
        self.b_linear[NODES + v_idx] = voltage;
    }

    // ================================================================
    // Op Amps
    // ================================================================

    pub fn stamp_opamp_vcvs(
        &mut self, 
        n_p: usize, 
        n_n: usize, 
        n_o: usize, 
        v_idx: usize, 
        op_amp: &OpAmp,
    ) {
        let params = op_amp.params();
        let idx = NODES + v_idx;

        self.a_linear[n_o * ELEM + idx] = 1.0;
        self.a_linear[idx * ELEM + n_o] = 1.0; 
        self.a_linear[idx * ELEM + n_p] = -params.a_ol;
        self.a_linear[idx * ELEM + n_n] = params.a_ol;
    }

    pub fn stamp_opamp_buffer_vcvs(
        &mut self,
        n_p: usize,
        n_o: usize,
        v_idx: usize,
        op_amp: &OpAmp,
    ) {
        let params = op_amp.params();
        let idx = NODES + v_idx;

        self.a_linear[n_o * ELEM + idx] = 1.0;
        self.a_linear[idx * ELEM + n_o] = 1.0; 
        self.a_linear[idx * ELEM + n_p] = -params.a_ol;
    }

    pub fn stamp_opamp_inverting_vcvs(
        &mut self, 
        n_n: usize, 
        n_o: usize, 
        v_idx: usize, 
        op_amp: &OpAmp,
    ) {
        let params = op_amp.params();
        let idx = NODES + v_idx;

        self.a_linear[n_o * ELEM + idx] = 1.0;
        self.a_linear[idx * ELEM + n_o] = 1.0; 
        self.a_linear[idx * ELEM + n_n] = params.a_ol;
    }

    pub fn stamp_opamp_vccs(
        &mut self,
        n_p: usize,
        n_n: usize,
        n_o: usize,
        op_amp: &OpAmp,
    ) {
        let params = op_amp.params();
        let g_out = params.r_out.recip();
        let gm = params.a_ol * g_out;

        self.a_linear[n_o * ELEM + n_p] += gm;
        self.a_linear[n_o * ELEM + n_n] -= gm;

        self.a_linear[n_o * ELEM + n_o] += g_out;

        let g_in = params.r_in.recip();
        self.a_linear[n_p * ELEM + n_p] += g_in;
        self.a_linear[n_p * ELEM + n_n] -= g_in;
        self.a_linear[n_n * ELEM + n_p] -= g_in;
        self.a_linear[n_n * ELEM + n_n] += g_in;
    }

    pub fn stamp_opamp_vccs_inverting(
        &mut self,
        n_n: usize,
        n_o: usize,
        op_amp: &OpAmp,
    ) {
        let params = op_amp.params();
        let g_out = params.r_out.recip();
        let gm = params.a_ol * g_out;
        let g_in = params.r_in.recip();

        self.a_linear[n_o * ELEM + n_n] -= gm;
        self.a_linear[n_o * ELEM + n_o] += g_out;
        self.a_linear[n_n * ELEM + n_n] += g_in;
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

        self.a_linear[n0_top * ELEM + idx0_top] += 1.0;
        self.a_linear[n0_mid * ELEM + idx0_top] -= 1.0;
        self.a_linear[n0_mid * ELEM + idx0_bot] -= 1.0;
        self.a_linear[n0_bot * ELEM + idx0_bot] += 1.0;
        self.a_linear[n1_top * ELEM + idx1_top] += 1.0;
    }

    // ================================================================
    // Non-linear stamps
    // ================================================================

    #[inline]
    pub fn stamp_current_source(&mut self, n1: usize, n2: usize, i: f64) {
        self.b[n1] -= i;
        self.b[n2] += i;
    }

    #[inline]
    pub fn stamp_current_source_gnd(&mut self, node: usize, i: f64) {
        self.b[node] -= i;
    }

    #[inline]
    pub fn stamp_conductance(&mut self, n1: usize, n2: usize, g: f64) {
        self.a[n1 * ELEM + n1] += g;
        self.a[n1 * ELEM + n2] -= g;
        self.a[n2 * ELEM + n1] -= g;
        self.a[n2 * ELEM + n2] += g;
    }

    #[inline]
    pub fn stamp_conductance_gnd(&mut self, node: usize, g: f64) {
        self.a[node * ELEM + node] += g;
    }

    #[inline]
    pub fn stamp_transconductance(
        &mut self,
        n_o: usize,
        n_i: usize,
        n_c: usize,
        g_m: f64,
    ) {
        self.a[n_o * ELEM + n_i] += g_m;
        self.a[n_o * ELEM + n_c] -= g_m;
        self.a[n_c * ELEM + n_i] -= g_m;
        self.a[n_c * ELEM + n_c] += g_m;
    }

    #[inline]
    pub fn stamp_triode_conductance(
        &mut self,
        ng: usize,
        np: usize,
        nk: usize,
        g_grid: f64,
        g_plate: f64,
        g_m: f64,
    ) {
        self.a[ng * ELEM + ng] += g_grid;
        self.a[ng * ELEM + nk] -= g_grid;
        self.a[nk * ELEM + ng] -= g_grid;
        self.a[nk * ELEM + nk] += g_grid;

        self.a[np * ELEM + np] += g_plate;
        self.a[np * ELEM + nk] -= g_plate;
        self.a[nk * ELEM + np] -= g_plate;
        self.a[nk * ELEM + nk] += g_plate;

        self.a[np * ELEM + ng] += g_m;
        self.a[np * ELEM + nk] -= g_m;
        self.a[nk * ELEM + ng] -= g_m;
        self.a[nk * ELEM + nk] += g_m;
    }

    pub fn stamp_bjt_conductance(
        &mut self,
        nb: usize,
        nc: usize,
        ne: usize,
        state: &components::bjt::State,
    ) {
        self.a[nb * ELEM + nb] += state.gbe;
        self.a[nb * ELEM + ne] -= state.gbe;
        self.a[ne * ELEM + nb] -= state.gbe;
        self.a[ne * ELEM + ne] += state.gbe;

        self.a[nb * ELEM + nb] += state.gbc;
        self.a[nb * ELEM + nc] -= state.gbc;
        self.a[nc * ELEM + nb] -= state.gbc;
        self.a[nc * ELEM + nc] += state.gbc;

        let gx = state.gbc - state.go;
        self.a[nc * ELEM + nb] += gx;
        self.a[nc * ELEM + nc] -= gx;
        self.a[ne * ELEM + nb] -= gx;
        self.a[ne * ELEM + nc] += gx;

        self.a[nc * ELEM + nb] += state.gm;
        self.a[nc * ELEM + ne] -= state.gm;
        self.a[ne * ELEM + nb] -= state.gm;
        self.a[ne * ELEM + ne] += state.gm;
    }

    // ================================================================
    // Z-state
    // ================================================================

    #[inline]
    pub fn stamp_capacitor_z_state(&mut self, n1: usize, n2: usize, c: &Capacitor) {
        self.b_linear[n1] += c.z_state;
        self.b_linear[n2] -= c.z_state;
    }

    #[inline]
    pub fn stamp_capacitor_z_state_gnd(&mut self, node: usize, c: &Capacitor) {
        self.b_linear[node] += c.z_state
    }

    #[inline]
    pub fn stamp_rc_z_state(&mut self, n1: usize, n2: usize, rc: &FoldedRC) {
        self.b_linear[n1] += rc.z_state;
        self.b_linear[n2] -= rc.z_state;
    }

    #[inline]
    pub fn stamp_inductor_z_state(&mut self, n1: usize, n2: usize, l: &Inductor) {
        self.b_linear[n1] -= l.z_state;
        self.b_linear[n2] += l.z_state;
    }

    #[inline]
    pub fn stamp_inductor_z_state_gnd(&mut self, node: usize, l: &Inductor) {
        self.b_linear[node] -= l.z_state;
    }

    #[inline]
    pub fn stamp_rl_z_state(&mut self, n1: usize, n2: usize, rl: &FoldedRL) {
        self.b_linear[n1] -= rl.z_state;
        self.b_linear[n2] += rl.z_state;
    }

    #[inline]
    pub fn stamp_rl_z_state_gnd(&mut self, node: usize, rl: &FoldedRL) {
        self.b_linear[node] -= rl.z_state;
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
    pub fn update_rc_z_state(&self, n1: usize, n2: usize, rc: &mut FoldedRC) {
        rc.update_z_state(self.x[n1] - self.x[n2]);
    }

    #[inline]
    pub fn update_inductor_z_state(&self, n1: usize, n2: usize, l: &mut Inductor) {
        l.update_z_state(self.x[n1] - self.x[n2]);
    }

    #[inline]
    pub fn update_rl_z_state(&self, n1: usize, n2: usize, rl: &mut FoldedRL) {
        rl.update_z_state(self.x[n1] - self.x[n2]);
    }
}
