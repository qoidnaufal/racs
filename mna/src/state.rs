use math::matrix::*;
use math::vector::VecF;
use math::lu::LUMatrix;
use math::{vecf, mat};

#[cfg(feature = "stats")]
use crate::stats::*;

pub const GND: usize = usize::MAX;

/// ELEM => (NODES + Voltage Sources)
/// LEN => ELEM * ELEM
/// if there are switches, make sure it's included in NODES
pub struct MnaState<const NODES: usize, const ELEM: usize, const LEN: usize> {
    pub a: Matrix<LEN, ELEM>,
    pub x: VecF<ELEM>,
    pub b: VecF<ELEM>,
    pub lu: LUMatrix<LEN, ELEM>,
    /// cached topology
    pub a_linear: Matrix<LEN, ELEM>,
    pub lu_linear: LUMatrix<LEN, ELEM>,
    pub sample_rate: f64,
    pub is_dirty: bool,

    // --- debug stats ---
    #[cfg(feature = "stats")]
    pub stats: Stats
}

impl<const NODES: usize, const ELEM: usize, const LEN: usize>
MnaState<NODES, ELEM, LEN> {
    pub const DEFAULT: Self = Self {
        a: mat!(),
        x: vecf!(),
        b: vecf!(),
        lu: LUMatrix::INIT,
        a_linear: mat!(),
        lu_linear: LUMatrix::INIT,
        sample_rate: 48e3,
        is_dirty: true,

        #[cfg(feature = "stats")]
        stats: Stats::DEFAULT,
    };

    pub const fn new(sample_rate: f64, oversampling: f64) -> Self {
        let sample_rate = sample_rate * oversampling;
        Self {
            a: mat!(),
            x: vecf!(),
            b: vecf!(),
            lu: LUMatrix::INIT,
            a_linear: mat!(),
            lu_linear: LUMatrix::INIT,
            sample_rate,
            is_dirty: true,

            #[cfg(feature = "stats")]
            stats: Stats::DEFAULT,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64, oversampling: f64) {
        self.sample_rate = sample_rate * oversampling;
        self.is_dirty = true;
    }

    // ================================================================
    // Linear stamps
    // ================================================================

    #[inline(always)]
    pub fn stamp_resistor(&mut self, n1: usize, n2: usize, r: f64) {
        let gr = r.recip();

        self.a_linear[n1 * ELEM + n1] += gr;
        self.a_linear[n1 * ELEM + n2] -= gr;
        self.a_linear[n2 * ELEM + n1] -= gr;
        self.a_linear[n2 * ELEM + n2] += gr;
    }

    #[inline(always)]
    pub fn stamp_resistor_gnd(&mut self, node: usize, r: f64) {
        let gr = r.recip();
        self.a_linear[node * ELEM + node] += gr;
    }

    #[inline(always)]
    pub fn stamp_capacitor(&mut self, n1: usize, n2: usize, c: f64) {
        let gc = 2.0 * self.sample_rate * c;

        self.a_linear[n1 * ELEM + n1] += gc;
        self.a_linear[n1 * ELEM + n2] -= gc;
        self.a_linear[n2 * ELEM + n1] -= gc;
        self.a_linear[n2 * ELEM + n2] += gc;
    }

    #[inline(always)]
    pub fn stamp_capacitor_gnd(&mut self, node: usize, c: f64) {
        let gc = 2.0 * self.sample_rate * c;
        self.a_linear[node * ELEM + node] += gc;
    }

    #[inline(always)]
    pub fn stamp_inductor(&mut self, n1: usize, n2: usize, l: f64) {
        let gl = 1.0 / (2.0 * self.sample_rate * l);

        self.a_linear[n1 * ELEM + n1] += gl;
        self.a_linear[n1 * ELEM + n2] -= gl;
        self.a_linear[n2 * ELEM + n1] -= gl;
        self.a_linear[n2 * ELEM + n2] += gl;
    }

    #[inline(always)]
    pub fn stamp_inductor_gnd(&mut self, node: usize, l: f64) {
        let gl = 1.0 / (2.0 * self.sample_rate * l);
        self.a_linear[node * ELEM + node] += gl;
    }

    #[inline(always)]
    pub fn stamp_rc(&mut self, n1: usize, n2: usize, r: f64, c: f64) {
        let gc = 2.0 * self.sample_rate * c;
        let g_rc = gc / (1.0 + r * gc);

        self.a_linear[n1 * ELEM + n1] += g_rc;
        self.a_linear[n1 * ELEM + n2] -= g_rc;
        self.a_linear[n2 * ELEM + n1] -= g_rc;
        self.a_linear[n2 * ELEM + n2] += g_rc;
    }

    #[inline(always)]
    pub fn stamp_rc_gnd(&mut self, node: usize, r: f64, c: f64) {
        let gc = 2.0 * self.sample_rate * c;
        let g_rc = gc / (1.0 + r * gc);

        self.a_linear[node * ELEM + node] += g_rc
    }

    #[inline(always)]
    pub fn stamp_rl(&mut self, n1: usize, n2: usize, r: f64, l: f64) {
        let t = 1.0 / self.sample_rate;
        let grl = t / (2.0 * l + r * t);

        self.a_linear[n1 * ELEM + n1] += grl;
        self.a_linear[n1 * ELEM + n2] -= grl;
        self.a_linear[n2 * ELEM + n1] -= grl;
        self.a_linear[n2 * ELEM + n2] += grl;
    }

    #[inline(always)]
    pub fn stamp_rl_gnd(&mut self, node: usize, r: f64, l: f64) {
        let t = 1.0 / self.sample_rate;
        let grl = t / (2.0 * l + r * t);

        self.a_linear[node * ELEM + node] += grl
    }

    // ================================================================
    // Switch
    // ================================================================

    #[inline(always)]
    pub fn stamp_switch_ideal(&mut self, n_1: usize, n_2: usize, count: usize, idx: usize, closed: bool) {
        let p = closed as u8 as f64;
        let idx = NODES - count + idx;
        self.a_linear[n_1 * ELEM + idx] = 1.0;
        self.a_linear[n_2 * ELEM + idx] = -1.0;
        self.a_linear[idx * ELEM + n_1] = p;
        self.a_linear[idx * ELEM + n_2] = -p;
        self.a_linear[idx * ELEM + idx] = 1.0 - p;
    }

    #[inline(always)]
    pub fn stamp_switch_ideal_gnd(&mut self, n_0: usize, count: usize, idx: usize, closed: bool) {
        let p = closed as u8 as f64;
        let idx = NODES - count + idx;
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
        self.b[NODES + v_idx] = voltage;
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

        if n_p != GND { self.a_linear[idx * ELEM + n_p] += 1.0; }
        if n_n != GND { self.a_linear[idx * ELEM + n_n] -= 1.0; }
        if n_o != GND {
            self.a_linear[idx * ELEM + n_o] -= a_ol.recip(); 
            self.a_linear[idx * ELEM + idx] -= r_out / a_ol;
            self.a_linear[n_o * ELEM + idx] += 1.0;
        }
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
    pub fn stamp_conductance_with_lu(&mut self, n1: usize, n2: usize, g: f64) {
        self.a[n1 * ELEM + n1] += g;
        self.a[n1 * ELEM + n2] -= g;
        self.a[n2 * ELEM + n1] -= g;
        self.a[n2 * ELEM + n2] += g;

        self.lu.lu[n1 * ELEM + n1] += g;
        self.lu.lu[n1 * ELEM + n2] -= g;
        self.lu.lu[n2 * ELEM + n1] -= g;
        self.lu.lu[n2 * ELEM + n2] += g;
    }

    #[inline(always)]
    pub fn stamp_conductance_gnd(&mut self, node: usize, g: f64) {
        self.a[node * ELEM + node] += g;
    }

    #[inline(always)]
    pub fn stamp_conductance_with_lu_gnd(&mut self, node: usize, g: f64) {
        self.a[node * ELEM + node] += g;
        self.lu.lu[node * ELEM + node] += g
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

    #[inline(always)]
    pub fn stamp_transconductance_with_lu(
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

        self.lu.lu[np * ELEM + ng] += g_m;
        self.lu.lu[np * ELEM + nk] -= g_m;
        self.lu.lu[nk * ELEM + ng] -= g_m;
        self.lu.lu[nk * ELEM + nk] += g_m;
    }

    // ================================================================
    // Z-state
    // ================================================================

    #[inline(always)]
    pub fn stamp_capacitor_z_state(&mut self, n1: usize, n2: usize, z_state: f64) {
        self.b[n1] += z_state;
        self.b[n2] -= z_state;
    }

    #[inline(always)]
    pub fn stamp_capacitor_z_state_gnd(&mut self, node: usize, z_state: f64) {
        self.b[node] += z_state
    }

    #[inline(always)]
    pub fn stamp_rc_z_state(&mut self, n1: usize, n2: usize, r: f64, c: f64, z_c: f64) {
        let gc = 2.0 * self.sample_rate * c;
        let z_eff = z_c / (1.0 + r * gc);
        self.b[n1] += z_eff;
        self.b[n2] -= z_eff;
    }

    #[inline(always)]
    pub fn stamp_inductor_z_state(&mut self, n1: usize, n2: usize, z_state: f64) {
        self.b[n1] -= z_state;
        self.b[n2] += z_state;
    }

    #[inline(always)]
    pub fn stamp_inductor_z_state_gnd(&mut self, node: usize, z_state: f64) {
        self.b[node] -= z_state
    }

    #[inline(always)]
    pub fn update_capacitor_z_state(
        &mut self,
        v_n1: f64,
        v_n2: f64,
        c: f64,
        z_state: &mut f64,
    ) {
        let gc = 2.0 * self.sample_rate * c;
        let vc = v_n1 - v_n2;
        *z_state = 2.0 * gc * vc - *z_state;
    }

    #[inline(always)]
    pub fn update_capacitor_z_state_gnd(
        &mut self,
        v: f64,
        c: f64,
        z_state: &mut f64,
    ) {
        let gc = 2.0 * self.sample_rate * c;
        *z_state = 2.0 * gc * v - *z_state;
    }

    #[inline(always)]
    pub fn update_r_capacitor_z_state(&mut self, v_n1: f64, v_n2: f64, r: f64, c: f64, z: &mut f64) {
        let gc = 2.0 * self.sample_rate * c;
        let denom = 1.0 + r * gc;
        let g_rc = gc / denom;
        let v_total = v_n1 - v_n2;
        let i_n = g_rc * v_total + (*z / denom);
        let v_c = (i_n - *z) / gc;
    
        *z = 2.0 * gc * v_c - *z;
    }

    #[inline(always)]
    pub fn update_inductor_z_state(
        &mut self,
        v_n1: f64,
        v_n2: f64,
        l: f64,
        z_state: &mut f64
    ) {
        let gl = 1.0 / (2.0 * self.sample_rate * l);
        let vl = v_n1 - v_n2;
        *z_state += 2.0 * gl * vl;
    }

    #[inline(always)]
    pub fn update_r_inductor_z_state(
        &self,
        v_n1: f64,
        v_n2: f64,
        r: f64,
        l: f64,
        z: &mut f64
    ) {
        let t = 1.0 / self.sample_rate;
        let lrt = 2.0 * l + r * t;
        let g_rl = t / lrt;
        let beta  = (2.0 * l - r * t) / lrt;
        let v_n = v_n1 - v_n2;
        let i_n = g_rl * v_n + *z;
        *z = beta * i_n + g_rl * v_n;
    }
}
