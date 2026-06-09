use components::triode::*;
use math::vector::VecF;
use math::vecf;
use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::*;
use components::linear::*;

use crate::VC;

const N014: usize = 0;
const N016: usize = 1;
const N017: usize = 2;
const N018: usize = 3;
const N022: usize = 4;
const N026: usize = 5;
const N027: usize = 6;
const N028: usize = 7;
const N029: usize = 8;
const N030: usize = 9;

const N019: usize = 10;
const N020: usize = 11;
const N021: usize = 12;
const N023: usize = 13;
const N024: usize = 14;
const N025: usize = 15;

const SWITCHES: usize = 3;
const NODES: usize = 16 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

mna::tonestack!(Stage2, V3bV4a, NODES, VS);

pub struct V3bV4a {
    // ============================
    // Rhythm path
    // ============================

    pub c10: Capacitor,
    pub c11: Capacitor,
    pub c12: Capacitor,

    // ============================
    // Lead path
    // ============================

    pub lead_drive: Potentiometer,

    pub c14: Capacitor,
    pub c15: Capacitor,
    pub c18: Capacitor,
    pub c17: Capacitor,
    pub c19: Capacitor,
    pub c20: Capacitor,
    pub c22: Capacitor,
    pub c21: Capacitor,
    pub c23: Capacitor,

    pub v3b_cag: Capacitor,
    pub v3b_cak: Capacitor,
    pub v3b_cgk: Capacitor,

    pub v4a_cag: Capacitor,
    pub v4a_cak: Capacitor,
    pub v4a_cgk: Capacitor,

    pub lead: bool,
    pub bright_lead: bool,

    // 0: rhythm, 1: lead
    cached_x: [VecF<ELEM>; 2],
    cache_index: Option<usize>,

    pub v3b: TriodeModel,
    pub v4a: TriodeModel,
}

impl V3bV4a {
    pub fn set_lead_drive(&mut self, val: f64) {
        self.lead_drive.update(R_GAIN, val);
    }

    pub fn lead_bright(&mut self, active: bool) {
        self.bright_lead = active;
    }

    pub fn lead_channel(&mut self, active: bool) {
        if active != self.lead {
            self.cache_index = Some(self.lead as usize);
            self.lead = active;
        }
    }

    fn swap_state_if_necessary(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        if let Some(idx) = self.cache_index.take() {
            self.cached_x[idx] = mna.x;
            mna.x = self.cached_x[1 - idx];
        }
    }
}

const R_GAIN: f64 = 1e6;

impl Model<NODES, ELEM, LEN> for V3bV4a {
    const LINEAR: Matrix<LEN, ELEM> = mna::build_resistor!(
        ELEM, NODES, {
            // --- rhythm path ---

            r10: 100e3 => (N016,),
            r11: 3.3e6 => (N016, N030),
            r12: 680e3 => (N030,),

            // --- lead path ---

            r13: 680e3 => (N017, N018),
            r14: 470e3 => (N019,),
            r15: 1.5e3 => (N021,),
            r16: 82e3  => (N027, N020),
            r17: 270e3 => (N022, N023),
            r18: 68e3  => (N023,),
            r19: 274e3 => (N027, N024),
            r20: 15e3  => (N026,),       // 15e3 / 6.8e3 / (22e3) mark iv
            r21: 3.3e3 => (N025,),
            r22: 220e3 => (N028, N029),
            r23: 100e3 => (N029,),
        }
    );

    fn new(sample_rate: f64) -> Self {
        Self {
            c10: Capacitor::new(0.047e-6, sample_rate),
            c11: Capacitor::new(20e-12, sample_rate),
            c12: Capacitor::new(47e-12, sample_rate),

            lead_drive: Potentiometer::new(R_GAIN, 0.7),

            c14: Capacitor::new(120e-12, sample_rate),
            c15: Capacitor::new(2.2e-6, sample_rate),
            c17: Capacitor::new(0.022e-6, sample_rate),
            c18: Capacitor::new(1000e-12, sample_rate),
            c19: Capacitor::new(1000e-12, sample_rate), // 1000pF / (500pF) mark iv
            c20: Capacitor::new(0.22e-6, sample_rate),  // c_bright
            c21: Capacitor::new(0.047e-6, sample_rate),
            c22: Capacitor::new(250e-12, sample_rate),
            c23: Capacitor::new(500e-12, sample_rate),

            v3b_cag: Capacitor::cag_triode(sample_rate),
            v3b_cak: Capacitor::cak_triode(sample_rate),
            v3b_cgk: Capacitor::cgk_triode(sample_rate),

            v4a_cag: Capacitor::cag_triode(sample_rate),
            v4a_cak: Capacitor::cak_triode(sample_rate),
            v4a_cgk: Capacitor::cgk_triode(sample_rate),

            lead: true,
            bright_lead: true,

            cached_x: [vecf!(); 2],
            cache_index: None,

            v3b: TriodeModel::Rsd1,
            v4a: TriodeModel::Rsd1,
        }
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.c10.update_sample_rate(new, old);
        self.c11.update_sample_rate(new, old);
        self.c12.update_sample_rate(new, old);

        self.c14.update_sample_rate(new, old);
        self.c15.update_sample_rate(new, old);
        self.c17.update_sample_rate(new, old);
        self.c18.update_sample_rate(new, old);
        self.c19.update_sample_rate(new, old);
        self.c20.update_sample_rate(new, old);
        self.c21.update_sample_rate(new, old);
        self.c22.update_sample_rate(new, old);
        self.c23.update_sample_rate(new, old);

        self.v3b_cag.update_sample_rate(new, old);
        self.v3b_cak.update_sample_rate(new, old);
        self.v3b_cgk.update_sample_rate(new, old);

        self.v4a_cag.update_sample_rate(new, old);
        self.v4a_cak.update_sample_rate(new, old);
        self.v4a_cgk.update_sample_rate(new, old);
    }

    #[inline]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N014, 0);
        mna.stamp_voltage_source_a_gnd(N027, 1);

        mna.stamp_switch_ideal(N016, N017, SWITCHES, 0, self.lead);
        mna.stamp_switch_ideal(N029, N030, SWITCHES, 1, self.lead);
        mna.stamp_switch_ideal_gnd(N026, SWITCHES, 2, self.bright_lead);

        // ================================================================
        // Rhythm path
        // ================================================================

        mna.stamp_capacitor(N014, N016, &self.c10);
        mna.stamp_capacitor(N016, N030, &self.c11);
        mna.stamp_capacitor_gnd(N030, &self.c12);

        // ================================================================
        // Lead path
        // ================================================================

        mna.stamp_potentiometer_gnd(N018, N019, &self.lead_drive);

        mna.stamp_capacitor(N021, N019, &self.c14);
        mna.stamp_capacitor_gnd(N021, &self.c15);
        mna.stamp_capacitor(N020, N022, &self.c17);
        mna.stamp_capacitor_gnd(N023, &self.c18);
        mna.stamp_capacitor(N027, N024, &self.c19);
        mna.stamp_capacitor(N025, N026, &self.c20);  // c_bright
        mna.stamp_capacitor(N024, N028, &self.c21);
        mna.stamp_capacitor(N028, N029, &self.c22);
        mna.stamp_capacitor_gnd(N029, &self.c23);

        mna.stamp_capacitor(N020, N019, &self.v3b_cag);
        mna.stamp_capacitor(N020, N021, &self.v3b_cak);
        mna.stamp_capacitor(N019, N021, &self.v3b_cgk);

        mna.stamp_capacitor(N024, N023, &self.v4a_cag);
        mna.stamp_capacitor(N024, N025, &self.v4a_cak);
        mna.stamp_capacitor(N023, N025, &self.v4a_cgk);
    }

    #[inline]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.set_input(0, v_in);
        mna.set_input(1, VC);

        // ================================================================
        // Rhythm path
        // ================================================================

        mna.stamp_capacitor_z_state(N014, N016, &self.c10);
        mna.stamp_capacitor_z_state(N016, N030, &self.c11);
        mna.stamp_capacitor_z_state_gnd(N030, &self.c12);

        // ================================================================
        // Lead path
        // ================================================================

        mna.stamp_capacitor_z_state(N021, N019, &self.c14);
        mna.stamp_capacitor_z_state_gnd(N021, &self.c15);
        mna.stamp_capacitor_z_state(N020, N022, &self.c17);
        mna.stamp_capacitor_z_state_gnd(N023, &self.c18);
        mna.stamp_capacitor_z_state(N027, N024, &self.c19);
        mna.stamp_capacitor_z_state(N025, N026, &self.c20);
        mna.stamp_capacitor_z_state(N024, N028, &self.c21);
        mna.stamp_capacitor_z_state(N028, N029, &self.c22);
        mna.stamp_capacitor_z_state_gnd(N029, &self.c23);

        mna.stamp_capacitor_z_state(N020, N019, &self.v3b_cag);
        mna.stamp_capacitor_z_state(N020, N021, &self.v3b_cak);
        mna.stamp_capacitor_z_state(N019, N021, &self.v3b_cgk);

        mna.stamp_capacitor_z_state(N024, N023, &self.v4a_cag);
        mna.stamp_capacitor_z_state(N024, N025, &self.v4a_cak);
        mna.stamp_capacitor_z_state(N023, N025, &self.v4a_cgk);
    }

    #[cfg(target_feature = "neon")]
    #[inline]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let v_g_3b = x[N019];
        let v_p_3b = x[N020];
        let v_k_3b = x[N021];

        let v_g_4a = x[N023];
        let v_p_4a = x[N024];
        let v_k_4a = x[N025];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = calc_simd_2(
            self.v3b,
            self.v4a,
            [v_p_3b - v_k_3b, v_p_4a - v_k_4a],
            [v_g_3b - v_k_3b, v_g_4a - v_k_4a],
        );

        let i_p3b_lin = ip[0] - g_plate[0] * (v_p_3b - v_k_3b) - g_m[0] * (v_g_3b - v_k_3b);
        let i_g3b_lin = ig[0] - g_grid[0] * (v_g_3b - v_k_3b);
        let i_p4a_lin = ip[1] - g_plate[1] * (v_p_4a - v_k_4a) - g_m[1] * (v_g_4a - v_k_4a);
        let i_g4a_lin = ig[1] - g_grid[1] * (v_g_4a - v_k_4a);

        mna.stamp_current_source(N020, N021, i_p3b_lin);
        mna.stamp_current_source(N019, N021, i_g3b_lin);
        mna.stamp_current_source(N024, N025, i_p4a_lin);
        mna.stamp_current_source(N023, N025, i_g4a_lin);

        mna.stamp_triode_conductance(N019, N020, N021, g_grid[0], g_plate[0], g_m[0]);
        mna.stamp_triode_conductance(N023, N024, N025, g_grid[1], g_plate[1], g_m[1]);

        // mna.stamp_conductance(N020, N021, g_plate[0]);
        // mna.stamp_conductance(N019, N021, g_grid[0]);
        // mna.stamp_transconductance(N020, N019, N021, g_m[0]);

        // mna.stamp_conductance(N024, N025, g_plate[1]);
        // mna.stamp_conductance(N023, N025, g_grid[1]);
        // mna.stamp_transconductance(N024, N023, N025, g_m[1]);
    }

    #[cfg(not(target_feature = "neon"))]
    #[inline]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>) {
        let v_p_3b = x[N020];
        let v_g_3b = x[N019];
        let v_k_3b = x[N021];

        let v_p_4a = x[N024];
        let v_g_4a = x[N023];
        let v_k_4a = x[N025];

        let ts_3b = self.v3b.calc(v_p_3b - v_k_3b, v_g_3b - v_k_3b);
        let ts_4a = self.v4a.calc(v_p_4a - v_k_4a, v_g_4a - v_k_4a);

        let i_p3b_lin = ts_3b.ip - ts_3b.g_plate * (v_p_3b - v_k_3b) - ts_3b.g_m * (v_g_3b - v_k_3b);
        let i_g3b_lin = ts_3b.ig - ts_3b.g_grid * (v_g_3b - v_k_3b);
        let i_p4a_lin = ts_4a.ip - ts_4a.g_plate * (v_p_4a - v_k_4a) - ts_4a.g_m * (v_g_4a - v_k_4a);
        let i_g4a_lin = ts_4a.ig - ts_4a.g_grid * (v_g_4a - v_k_4a);

        mna.stamp_current_source(N020, N021, i_p3b_lin);
        mna.stamp_current_source(N019, N021, i_g3b_lin);
        mna.stamp_current_source(N024, N025, i_p4a_lin);
        mna.stamp_current_source(N023, N025, i_g4a_lin);

        mna.stamp_conductance(N020, N021, ts_3b.g_plate);
        mna.stamp_conductance(N019, N021, ts_3b.g_grid);
        mna.stamp_transconductance(N020, N019, N021, ts_3b.g_m);

        mna.stamp_conductance(N024, N025, ts_4a.g_plate);
        mna.stamp_conductance(N023, N025, ts_4a.g_grid);
        mna.stamp_transconductance(N024, N023, N025, ts_4a.g_m);
    }

    #[inline]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        self.swap_state_if_necessary(mna);
        mna.solve(self, v_in, N019);

        // ================================================================
        // Rhythm path
        // ================================================================

        mna.update_capacitor_z_state(N014, N016, &mut self.c10);
        mna.update_capacitor_z_state(N016, N030, &mut self.c11);
        mna.update_capacitor_z_state_gnd(N030, &mut self.c12);

        // ================================================================
        // Lead path
        // ================================================================

        mna.update_capacitor_z_state(N021, N019, &mut self.c14);
        mna.update_capacitor_z_state_gnd(N021, &mut self.c15);
        mna.update_capacitor_z_state(N020, N022, &mut self.c17);
        mna.update_capacitor_z_state_gnd(N023, &mut self.c18);
        mna.update_capacitor_z_state(N027, N024, &mut self.c19);
        mna.update_capacitor_z_state(N025, N026, &mut self.c20);
        mna.update_capacitor_z_state(N024, N028, &mut self.c21);
        mna.update_capacitor_z_state(N028, N029, &mut self.c22);
        mna.update_capacitor_z_state_gnd(N029, &mut self.c23);

        mna.update_capacitor_z_state(N019, N021, &mut self.v3b_cgk);
        mna.update_capacitor_z_state(N020, N019, &mut self.v3b_cag);
        mna.update_capacitor_z_state(N020, N021, &mut self.v3b_cak);

        mna.update_capacitor_z_state(N023, N025, &mut self.v4a_cgk);
        mna.update_capacitor_z_state(N024, N023, &mut self.v4a_cag);
        mna.update_capacitor_z_state(N024, N025, &mut self.v4a_cak);

        mna.x[N030]
    }
}

#[cfg(test)]
mod s2_standard {
    use super::*;
    use crate::stage1::Stage1;

    const NUM_SAMPLE: usize = 200;

    fn sine_wave() -> [f64; NUM_SAMPLE] {
        let mut b = [0f64; NUM_SAMPLE];
        (0..NUM_SAMPLE).for_each(|n| {
            let t = n as f64 / 48e3;
            b[n] = (2.0 * core::f64::consts::PI * 440.0 * t).sin();
        });
        b
    }

    #[test]
    fn abc() {
        let mut s1 = Stage1::new(48e3, 1.0);
        let mut s2 = Stage2::new(48e3, 1.0);
        let mut out: VecF<NUM_SAMPLE> = math::vecf!();
        let sine = sine_wave();
        for i in 0..NUM_SAMPLE {
            let out1 = s1.process(sine[i]);
            out[i] = s2.process(out1);
        }
        println!(" >> output: {out:?}");
        #[cfg(feature = "stats")]
        s2.mna.stats.print_stats("stage2 - standard", NUM_SAMPLE as f64);
    }
}
