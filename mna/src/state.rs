use math::vector::VecF;
use math::lu::LUMatrix;
use math::vecf;
use components::linear::*;

#[cfg(feature = "stats")]
use crate::stats::*;

pub const GND: usize = usize::MAX;

// ====================================================
// schur
// ====================================================
// 
// S = D - (CA⁻¹B)
// S⁻¹ = (D - CA⁻¹B)⁻¹
// 
// │ A B │.│x│ = │p│ 
// │ C D │ │y│   │q│
//
// Ax + By = p  =>  x = A⁻¹(p - By)
// Cx + Dy = q
// 
// --- step1: solve y ---
// 
// C(A⁻¹(p - By)) + Dy = q
// CA⁻¹p - CA⁻¹By + Dy = q
// 
// (D - CA⁻¹B)y = q - CA⁻¹p
// q' = q - CA⁻¹p
// 
// Sy = q'  =>  y = (D - CA⁻¹B)⁻¹(q - CA⁻¹p)
// 
// --- step2: solve x ---
// 
// x = A⁻¹(p - By)
// 
// ====================================================
// woodbury
// ====================================================
// 
// (A + UCV)⁻¹ = A⁻¹ - A⁻¹U(C⁻¹ + VA⁻¹U)⁻¹VA⁻¹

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

    pub base_sample_rate: f64,
    pub sample_rate: f64,
    pub is_dirty: bool,

    // --- debug stats ---
    #[cfg(feature = "stats")]
    pub stats: Stats
}

impl<const NODES: usize, const ELEM: usize, const LEN: usize>
MnaState<NODES, ELEM, LEN> {
    pub const DEFAULT: Self = Self {
        a: LUMatrix::INIT,
        x: vecf!(),
        b: vecf!(),
        a_linear: LUMatrix::INIT,
        b_linear: vecf!(),
        base_sample_rate: 48e3,
        sample_rate: 48e3,
        is_dirty: true,

        #[cfg(feature = "stats")]
        stats: Stats::DEFAULT,
    };

    pub const fn new(sample_rate: f64, oversampling: f64) -> Self {
        let cached_sample_rate = sample_rate;
        let sample_rate = sample_rate * oversampling;
        Self {
            a: LUMatrix::INIT,
            x: vecf!(),
            b: vecf!(),
            a_linear: LUMatrix::INIT,
            b_linear: vecf!(),
            base_sample_rate: cached_sample_rate,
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

    #[inline(always)]
    pub fn stamp_resistor(&mut self, n1: usize, n2: usize, r: &Resistor) {
        self.a_linear[n1 * ELEM + n1] += r.g;
        self.a_linear[n1 * ELEM + n2] -= r.g;
        self.a_linear[n2 * ELEM + n1] -= r.g;
        self.a_linear[n2 * ELEM + n2] += r.g;
    }

    #[inline(always)]
    pub fn stamp_resistor_gnd(&mut self, node: usize, r: &Resistor) {
        self.a_linear[node * ELEM + node] += r.g;
    }

    #[inline(always)]
    pub fn stamp_vari_resistor(&mut self, n1: usize, n2: usize, pot: &VariResistor) {
        self.a_linear[n1 * ELEM + n1] += pot.g;
        self.a_linear[n1 * ELEM + n2] -= pot.g;
        self.a_linear[n2 * ELEM + n1] -= pot.g;
        self.a_linear[n2 * ELEM + n2] += pot.g;
    }

    #[inline(always)]
    pub fn stamp_vari_resistor_gnd(&mut self, node: usize, pot: &VariResistor) {
        self.a_linear[node * ELEM + node] += pot.g;
    }

    #[inline(always)]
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

    #[inline(always)]
    pub fn stamp_potentiometer_gnd(&mut self, n_top: usize, n_mid: usize, pot: &Potentiometer) {
        self.a_linear[n_top * ELEM + n_top] += pot.g_top;
        self.a_linear[n_top * ELEM + n_mid] -= pot.g_top;
        self.a_linear[n_mid * ELEM + n_top] -= pot.g_top;
        self.a_linear[n_mid * ELEM + n_mid] += pot.g_top;

        self.a_linear[n_mid * ELEM + n_mid] += pot.g_bot;
    }

    #[inline(always)]
    pub fn stamp_capacitor(&mut self, n1: usize, n2: usize, c: &Capacitor) {
        // let gc = 2.0 * self.sample_rate * c;
        let gc = c.get_conductance(self.sample_rate);

        self.a_linear[n1 * ELEM + n1] += gc;
        self.a_linear[n1 * ELEM + n2] -= gc;
        self.a_linear[n2 * ELEM + n1] -= gc;
        self.a_linear[n2 * ELEM + n2] += gc;
    }

    #[inline(always)]
    pub fn stamp_capacitor_gnd(&mut self, node: usize, c: &Capacitor) {
        // let gc = 2.0 * self.sample_rate * c;
        let gc = c.get_conductance(self.sample_rate);
        self.a_linear[node * ELEM + node] += gc;
    }

    #[inline(always)]
    pub fn stamp_inductor(&mut self, n1: usize, n2: usize, l: &Inductor) {
        // let gl = 1.0 / (2.0 * self.sample_rate * l);
        let gl = l.get_conductance(self.sample_rate);

        self.a_linear[n1 * ELEM + n1] += gl;
        self.a_linear[n1 * ELEM + n2] -= gl;
        self.a_linear[n2 * ELEM + n1] -= gl;
        self.a_linear[n2 * ELEM + n2] += gl;
    }

    #[inline(always)]
    pub fn stamp_inductor_gnd(&mut self, node: usize, l: &Inductor) {
        // let gl = 1.0 / (2.0 * self.sample_rate * l);
        let gl = l.get_conductance(self.sample_rate);
        self.a_linear[node * ELEM + node] += gl;
    }

    #[inline(always)]
    pub fn stamp_rc(&mut self, n1: usize, n2: usize, rc: &RCapacitor) {
        // let gc = 2.0 * self.sample_rate * c;
        // let g_rc = gc / (1.0 + r * gc);
        let g_rc = rc.get_conductance(self.sample_rate);

        self.a_linear[n1 * ELEM + n1] += g_rc;
        self.a_linear[n1 * ELEM + n2] -= g_rc;
        self.a_linear[n2 * ELEM + n1] -= g_rc;
        self.a_linear[n2 * ELEM + n2] += g_rc;
    }

    #[inline(always)]
    pub fn stamp_rc_gnd(&mut self, node: usize, rc: &RCapacitor) {
        // let gc = 2.0 * self.sample_rate * c;
        // let g_rc = gc / (1.0 + r * gc);
        let g_rc = rc.get_conductance(self.sample_rate);

        self.a_linear[node * ELEM + node] += g_rc
    }

    #[inline(always)]
    pub fn stamp_rl(&mut self, n1: usize, n2: usize, rl: &RInductor) {
        // let t = 1.0 / self.sample_rate;
        // let grl = t / (2.0 * l + r * t);
        let grl = rl.get_conductance(self.sample_rate);

        self.a_linear[n1 * ELEM + n1] += grl;
        self.a_linear[n1 * ELEM + n2] -= grl;
        self.a_linear[n2 * ELEM + n1] -= grl;
        self.a_linear[n2 * ELEM + n2] += grl;
    }

    #[inline(always)]
    pub fn stamp_rl_gnd(&mut self, node: usize, rl: &RInductor) {
        // let t = 1.0 / self.sample_rate;
        // let grl = t / (2.0 * l + r * t);
        let grl = rl.get_conductance(self.sample_rate);

        self.a_linear[node * ELEM + node] += grl
    }

    // ================================================================
    // Switch
    // ================================================================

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
        self.a_linear[n_1 * ELEM + idx] = 1.0;
        self.a_linear[n_2 * ELEM + idx] = -1.0;
        self.a_linear[idx * ELEM + n_1] = p;
        self.a_linear[idx * ELEM + n_2] = -p;
        self.a_linear[idx * ELEM + idx] = 1.0 - p;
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
        self.a_linear[n_0 * ELEM + idx] = 1.0;
        self.a_linear[idx * ELEM + n_0] = p;
        self.a_linear[idx * ELEM + idx] = 1.0 - p;
    }

    // ================================================================
    // Stamp voltage source
    // ================================================================

    #[inline(always)]
    pub fn stamp_voltage_source_a(&mut self, n_p: usize, n_n: usize, v_idx: usize) {
        let idx = NODES + v_idx;
        self.a_linear[n_p * ELEM + idx] += 1.0;
        self.a_linear[n_n * ELEM + idx] -= 1.0;
        self.a_linear[idx * ELEM + n_n] -= 1.0;
        self.a_linear[idx * ELEM + n_p] += 1.0;
    }

    #[inline(always)]
    pub fn stamp_voltage_source_a_gnd(&mut self, node: usize, v_idx: usize) {
        let idx = NODES + v_idx;
        self.a_linear[node * ELEM + idx] += 1.0;
        self.a_linear[idx * ELEM + node] += 1.0;
    }

    #[inline(always)]
    pub fn stamp_voltage_source_b(&mut self, v_idx: usize, voltage: f64) {
        self.b_linear[NODES + v_idx] = voltage;
    }

    // ================================================================
    // OpAmps
    // ================================================================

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

        self.a_linear[idx * ELEM + n_p] += 1.0;
        self.a_linear[idx * ELEM + n_n] -= 1.0;
        self.a_linear[idx * ELEM + n_o] -= a_ol.recip(); 
        self.a_linear[idx * ELEM + idx] -= r_out / a_ol;
        self.a_linear[n_o * ELEM + idx] += 1.0;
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

        if n_p != GND { self.a_linear[idx * ELEM + n_p] += 1.0; }
        if n_n != GND { self.a_linear[idx * ELEM + n_n] -= 1.0; }
        if n_o != GND {
            self.a_linear[idx * ELEM + n_o] -= a_ol.recip(); 
            self.a_linear[idx * ELEM + idx] -= r_out / a_ol;
            self.a_linear[n_o * ELEM + idx] += 1.0;
        }
    }

    // ================================================================
    // Transformer
    // ================================================================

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

        self.a_linear[n0_top * ELEM + idx0_top] += 1.0;
        self.a_linear[n0_mid * ELEM + idx0_top] -= 1.0;
        self.a_linear[n0_mid * ELEM + idx0_bot] -= 1.0;
        self.a_linear[n0_bot * ELEM + idx0_bot] += 1.0;
        self.a_linear[n1_top * ELEM + idx1_top] += 1.0;
    }

    // ================================================================
    // Non-linear stamps
    // ================================================================

    #[inline(always)]
    pub fn stamp_current_source(&mut self, n1: usize, n2: usize, i: f64) {
        self.b[n1] -= i;
        self.b[n2] += i;
    }

    #[inline(always)]
    pub fn stamp_current_source_gnd(&mut self, node: usize, i: f64) {
        self.b[node] -= i;
    }

    #[inline(always)]
    pub fn stamp_conductance(&mut self, n1: usize, n2: usize, g: f64) {
        self.a[n1 * ELEM + n1] += g;
        self.a[n1 * ELEM + n2] -= g;
        self.a[n2 * ELEM + n1] -= g;
        self.a[n2 * ELEM + n2] += g;
    }

    #[inline(always)]
    pub fn stamp_conductance_gnd(&mut self, node: usize, g: f64) {
        self.a[node * ELEM + node] += g;
    }

    #[inline(always)]
    pub fn stamp_transconductance(
        &mut self,
        np: usize,
        ng: usize,
        nk: usize,
        g_m: f64,
    ) {
        self.a[np * ELEM + ng] += g_m;
        self.a[np * ELEM + nk] -= g_m;
        self.a[nk * ELEM + ng] -= g_m;
        self.a[nk * ELEM + nk] += g_m;
    }

    // ================================================================
    // Z-state
    // ================================================================

    #[inline(always)]
    pub fn stamp_capacitor_z_state(&mut self, n1: usize, n2: usize, c: &Capacitor) {
        self.b_linear[n1] += c.z_state;
        self.b_linear[n2] -= c.z_state;
    }

    #[inline(always)]
    pub fn stamp_capacitor_z_state_gnd(&mut self, node: usize, c: &Capacitor) {
        self.b_linear[node] += c.z_state
    }

    #[inline(always)]
    pub fn stamp_rc_z_state(&mut self, n1: usize, n2: usize, rc: &RCapacitor) {
        // let gc = 2.0 * self.sample_rate * c;
        // let z_eff = z_c / (1.0 + r * gc);
        let z_state = rc.get_z_state(self.sample_rate);
        self.b_linear[n1] += z_state;
        self.b_linear[n2] -= z_state;
    }

    #[inline(always)]
    pub fn stamp_inductor_z_state(&mut self, n1: usize, n2: usize, l: &Inductor) {
        self.b_linear[n1] -= l.z_state;
        self.b_linear[n2] += l.z_state;
    }

    #[inline(always)]
    pub fn stamp_inductor_z_state_gnd(&mut self, node: usize, l: &Inductor) {
        self.b_linear[node] -= l.z_state;
    }

    #[inline(always)]
    pub fn stamp_rl_z_state(&mut self, n1: usize, n2: usize, rl: &RInductor) {
        self.b_linear[n1] -= rl.z_state;
        self.b_linear[n2] += rl.z_state;
    }

    #[inline(always)]
    pub fn stamp_rl_z_state_gnd(&mut self, node: usize, rl: &RInductor) {
        self.b_linear[node] -= rl.z_state;
    }

    #[inline(always)]
    pub fn update_capacitor_z_state(
        &mut self,
        n1: usize,
        n2: usize,
        c: &mut Capacitor,
    ) {
        c.update_z_state(self.sample_rate, self.x[n1] - self.x[n2]);
        // let gc = 2.0 * self.sample_rate * c;
        // let vc = self.x[n1] - self.x[n2];
        // *z_state = 2.0 * gc * vc - *z_state;
    }

    #[inline(always)]
    pub fn update_capacitor_z_state_gnd(
        &mut self,
        node: usize,
        c: &mut Capacitor,
    ) {
        c.update_z_state(self.sample_rate, self.x[node]);
        // let gc = 2.0 * self.sample_rate * c;
        // *z_state = 2.0 * gc * self.x[node] - *z_state;
    }

    #[inline(always)]
    pub fn update_rc_z_state(
        &mut self,
        n1: usize,
        n2: usize,
        rc: &mut RCapacitor,
    ) {
        rc.update_z_state(self.sample_rate, self.x[n1] - self.x[n2]);
        // let gc = 2.0 * self.sample_rate * c;
        // let denom = 1.0 + r * gc;
        // let g_rc = gc / denom;
        // let v_total = self.x[n1] - self.x[n2];
        // let i_n = g_rc * v_total + (*z / denom);
        // let v_c = (i_n - *z) / gc;
    
        // *z = 2.0 * gc * v_c - *z;
    }

    #[inline(always)]
    pub fn update_inductor_z_state(
        &mut self,
        n1: usize,
        n2: usize,
        l: &mut Inductor,
    ) {
        l.update_z_state(self.sample_rate, self.x[n1] - self.x[n2]);
        // let gl = 1.0 / (2.0 * self.sample_rate * l);
        // let vl = self.x[n1] - self.x[n2];
        // *z_state += 2.0 * gl * vl;
    }

    #[inline(always)]
    pub fn update_rl_z_state(
        &self,
        n1: usize,
        n2: usize,
        rl: &mut RInductor,
    ) {
        rl.update_z_state(self.sample_rate, self.x[n1] - self.x[n2]);
        // let t = 1.0 / self.sample_rate;
        // let lrt = 2.0 * l + r * t;
        // let g_rl = t / lrt;
        // let beta  = (2.0 * l - r * t) / lrt;
        // let v_n = self.x[n1] - self.x[n2];
        // let i_n = g_rl * v_n + *z;
        // *z = beta * i_n + g_rl * v_n;
    }
}
