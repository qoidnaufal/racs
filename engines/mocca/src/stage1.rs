use math::{vecf, vecb, create_vec};
use math::vector::*;
use mna::{circuit::*, state::*, tonestack, solver::StampMode};
use components::triode::*;

use crate::VE;

const N000: usize = 0;
const N001: usize = 1;
const N002: usize = 2;
const N003: usize = 3;
const N004: usize = 4;
const N005: usize = 5;
const N006: usize = 6;
const N007: usize = 7;
const N008: usize = 8;

const N009: usize = 9;
const N010: usize = 10;
const N011: usize = 11;
const N012: usize = 12;
const N013: usize = 13;
const N014: usize = 14;

const SWITCHES: usize = 3;
const NODES: usize = 15 + SWITCHES;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

const CAPS: usize = 14;
create_vec!(CapZState => [f64; 28]);
tonestack!(Stage1, V1AV1B, NODES, VS);

pub struct V1AV1B {
    pub r1: f64,
    pub r2: f64,
    pub r3: f64,
    pub r4: f64,
    pub r7: f64,
    pub r9: f64,

    pub c2: f64,
    pub c3: f64,
    pub c9: f64,

    pub config: ChannelConfig,

    pub r5: f64,
    pub r6: f64,
    pub c4: f64,
    pub c5: f64,
    pub c6: f64,
    pub c7: f64,
    pub c8: f64,

    pub cap_z_state: CapZState,
    pub lead: bool,
    pub cached_x: [VecF<ELEM>; 2],
    pub cache_index: Option<usize>,

    pub v1a: TriodeModel,
    pub v1b: TriodeModel,
}

pub struct ChannelConfig {
    pub rtop_vol: VecF<2>,
    pub rbot_vol: VecF<2>,
    pub rtop_treble: VecF<2>,
    pub rbot_treble: VecF<2>,
    pub r_bass: VecF<2>,
    pub r_mid: VecF<2>,
    pub bright: VecBool<2>,
    pub treble_shift: VecBool<2>,
    pub bass_shift: VecBool<2>,
}

const DEFAULT_CONFIG: ChannelConfig = ChannelConfig {
    rtop_vol: vecf!([R_VOL1 * (1.0 - 0.75); 2]),
    rbot_vol: vecf!([R_VOL1 * 0.75; 2]),
    rtop_treble: vecf!([R_TREBBLE * (1.0 - 0.8); 2]),
    rbot_treble: vecf!([R_TREBBLE * 0.8; 2]),
    r_bass: vecf!([R_BASS * 0.25; 2]),
    r_mid: vecf!([R_MIDDLE * 0.33; 2]),
    bright: vecb!([true, false]),
    treble_shift: vecb!([false, true]),
    bass_shift: vecb!([true, false]),
};

const R_VOL1: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBBLE: f64 = 250e3;

impl V1AV1B {
    /// val between 0-1
    #[inline(always)]
    pub fn set_volume1(&mut self, val: f64) -> bool {
        self.config.rtop_vol[0] = (R_VOL1 * (1.0 - val)).max(1e-3);
        self.config.rbot_vol[0] = (R_VOL1 * val).max(1e-3);
        !self.lead
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_treble1(&mut self, val: f64) -> bool {
        self.config.rtop_treble[0] = (R_TREBBLE * (1.0 - val)).max(1e-3);
        self.config.rbot_treble[0] = (R_TREBBLE * val).max(1e-3);
        !self.lead
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_bass1(&mut self, val: f64) -> bool {
        self.config.r_bass[0] = (R_BASS * val).max(1e-3);
        !self.lead
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_middle1(&mut self, val: f64) -> bool {
        self.config.r_mid[0] = (R_MIDDLE * val).max(1e-3);
        !self.lead
    }

    #[inline(always)]
    pub fn bass_shift1(&mut self, active: bool) -> bool {
        // active = closed
        self.config.bass_shift[0] = active;
        !self.lead
    }

    #[inline(always)]
    pub fn trebble_shift1(&mut self, active: bool) -> bool {
        // active = closed
        self.config.treble_shift[0] = active;
        !self.lead
    }

    #[inline(always)]
    pub fn rhythm_bright1(&mut self, active: bool) -> bool {
        // active = closed
        self.config.bright[0] = active;
        !self.lead
    }
}

impl V1AV1B {
    /// val between 0-1
    #[inline(always)]
    pub fn set_volume2(&mut self, val: f64) -> bool {
        self.config.rtop_vol[1] = (R_VOL1 * (1.0 - val)).max(1e-3);
        self.config.rbot_vol[1] = (R_VOL1 * val).max(1e-3);
        self.lead
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_treble2(&mut self, val: f64) -> bool {
        self.config.rtop_treble[1] = (R_TREBBLE * (1.0 - val)).max(1e-3);
        self.config.rbot_treble[1] = (R_TREBBLE * val).max(1e-3);
        self.lead
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_bass2(&mut self, val: f64) -> bool {
        self.config.r_bass[1] = (R_BASS * val).max(1e-3);
        self.lead
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_middle2(&mut self, val: f64) -> bool {
        self.config.r_mid[1] = (R_MIDDLE * val).max(1e-3);
        self.lead
    }

    #[inline(always)]
    pub fn bass_shift2(&mut self, active: bool) -> bool {
        // active = closed
        self.config.bass_shift[1] = active;
        self.lead
    }

    #[inline(always)]
    pub fn trebble_shift2(&mut self, active: bool) -> bool {
        // active = closed
        self.config.treble_shift[1] = active;
        self.lead
    }

    #[inline(always)]
    pub fn lead(&mut self, active: bool) {
        if active != self.lead {
            self.cache_index = Some(self.lead as usize);
            self.lead = active;
        }
    }

    #[inline(always)]
    fn swap_state_if_necessary(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        if let Some(idx) = self.cache_index.take() {
            let stored = &mut self.cached_x[idx];
            *stored = mna.x;
            mna.x = self.cached_x[1 - idx];
        }
    }
}

impl Circuit<NODES, ELEM, LEN> for V1AV1B {
    const INIT: Self = Self {
        r1: 1e6,
        r2: 1.5e3,
        r3: 15e3,
        r4: 150e3,
        r7: 100e3,
        r9: 1.5e3,

        c2: 0.47e-6,
        c3: 15e-6,
        c9: 15e-6,

        config: DEFAULT_CONFIG,

        r5: 100e3,
        r6: 10e6,

        c4: 0.047e-6,
        c5: 0.1e-6,
        c6: 250e-12,
        c7: 750e-12,
        c8: 120e-12,

        cap_z_state: vecf!(),
        cached_x: [vecf!(); 2],
        cache_index: None,
        lead: true,

        v1a: TriodeModel::Rsd1,
        v1b: TriodeModel::Rsd1,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N010, 0);
        mna.stamp_voltage_source_a_gnd(N008, 1);

        mna.stamp_switch_ideal(N002, N006, SWITCHES, 0, self.config.bright[self.lead as usize]);
        mna.stamp_switch_ideal(N000, N001, SWITCHES, 1, self.config.treble_shift[self.lead as usize]);
        mna.stamp_switch_ideal_gnd(N007, SWITCHES, 2, self.config.bass_shift[self.lead as usize]);

        mna.stamp_resistor_gnd(N011, self.r1);
        mna.stamp_resistor_gnd(N012, self.r2);
        mna.stamp_resistor_gnd(N007, self.r3);
        mna.stamp_resistor(N008, N009, self.r4);
        mna.stamp_resistor(N008, N012, self.r7);
        mna.stamp_resistor_gnd(N014, self.r9);

        mna.stamp_capacitor_gnd(N011, self.c2);
        mna.stamp_capacitor(N011, N007, self.c3);

        mna.stamp_resistor(N001, N002, self.config.rtop_treble[self.lead as usize]);
        mna.stamp_resistor(N002, N003, self.config.rbot_treble[self.lead as usize]);
        mna.stamp_resistor(N003, N005, self.config.r_bass[self.lead as usize]);
        mna.stamp_resistor_gnd(N005, self.config.r_mid[self.lead as usize]);
        mna.stamp_resistor(N002, N013, self.config.rtop_vol[self.lead as usize]);
        mna.stamp_resistor_gnd(N013, self.config.rbot_vol[self.lead as usize]);

        mna.stamp_resistor(N009, N004, self.r5);
        mna.stamp_resistor(N000, N001, self.r6);

        mna.stamp_capacitor(N004, N005, self.c4);
        mna.stamp_capacitor(N004, N003, self.c5);
        mna.stamp_capacitor(N009, N001, self.c6);
        mna.stamp_capacitor(N009, N000, self.c7);
        mna.stamp_capacitor(N006, N013, self.c8);
        mna.stamp_capacitor_gnd(N014, self.c9);

        mna.stamp_capacitor(N009, N010, CAG);
        mna.stamp_capacitor(N009, N011, CAK);
        mna.stamp_capacitor(N010, N011, CGK);

        mna.stamp_capacitor(N012, N013, CAG);
        mna.stamp_capacitor(N012, N014, CAK);
        mna.stamp_capacitor(N013, N014, CGK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, VE);

        let offset = self.lead as usize * CAPS;

        mna.stamp_capacitor_z_state_gnd(N011, self.cap_z_state[offset + 0]);    // self.c2;
        mna.stamp_capacitor_z_state(N011, N007, self.cap_z_state[offset + 1]);  // self.c3;
        mna.stamp_capacitor_z_state(N004, N005, self.cap_z_state[offset + 2]);  // self.c4;
        mna.stamp_capacitor_z_state(N004, N003, self.cap_z_state[offset + 3]);  // self.c5;
        mna.stamp_capacitor_z_state(N009, N001, self.cap_z_state[offset + 4]);  // self.c6;
        mna.stamp_capacitor_z_state(N009, N009, self.cap_z_state[offset + 5]);  // self.c7;
        mna.stamp_capacitor_z_state(N006, N013, self.cap_z_state[offset + 6]);  // self.c8;
        mna.stamp_capacitor_z_state_gnd(N014, self.cap_z_state[offset + 7]);    // self.c9;

        mna.stamp_capacitor_z_state(N009, N010, self.cap_z_state[offset + 8]);  // Triode::CAG;
        mna.stamp_capacitor_z_state(N009, N011, self.cap_z_state[offset + 9]);  // Triode::CAK;
        mna.stamp_capacitor_z_state(N010, N011, self.cap_z_state[offset + 10]); // Triode::CGK;

        mna.stamp_capacitor_z_state(N012, N013, self.cap_z_state[offset + 11]); // Triode::CAG;
        mna.stamp_capacitor_z_state(N012, N014, self.cap_z_state[offset + 12]); // Triode::CAK;
        mna.stamp_capacitor_z_state(N013, N014, self.cap_z_state[offset + 13]); // Triode::CGK;
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>, mode: StampMode) {
        let v_p_1a = x[N009];
        let v_g_1a = x[N010];
        let v_k_1a = x[N011];

        let v_p_1b = x[N012];
        let v_g_1b = x[N013];
        let v_k_1b = x[N014];

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = Triode::calc_simd_2(
            self.v1a,
            self.v1b,
            [v_p_1a - v_k_1a, v_p_1b - v_k_1b],
            [v_g_1a - v_k_1a, v_g_1b - v_k_1b]
        );

        let i_p_1a = ip[0] - g_plate[0] * (v_p_1a - v_k_1a) - g_m[0] * (v_g_1a - v_k_1a);
        let i_g_1a = ig[0] - g_grid[0] * (v_g_1a - v_k_1a);
        let i_p_1b = ip[1] - g_plate[1] * (v_p_1b - v_k_1b) - g_m[1] * (v_g_1b - v_k_1b);
        let i_g_1b = ig[1] - g_grid[1] * (v_g_1b - v_k_1b);

        mna.stamp_current_source(N009, N011, i_p_1a);
        mna.stamp_current_source(N010, N011, i_g_1a);
        mna.stamp_current_source(N012, N014, i_p_1b);
        mna.stamp_current_source(N013, N014, i_g_1b);

        match mode {
            StampMode::AB(update_lu) => {
                mna.stamp_conductance(N009, N011, g_plate[0], update_lu);
                mna.stamp_conductance(N010, N011, g_grid[0], update_lu);
                mna.stamp_transconductance(N009, N010, N011, g_m[0], update_lu);

                mna.stamp_conductance(N012, N014, g_plate[1], update_lu);
                mna.stamp_conductance(N013, N014, g_grid[1], update_lu);
                mna.stamp_transconductance(N012, N013, N014, g_m[1], update_lu);
            },
            _ => {}
        }
    }

    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    fn stamp_non_linear(&self, x: &VecF<ELEM>, mna: &mut MnaState<NODES, ELEM, LEN>, mode: StampMode) {
        let v_p_1a = x[N009];
        let v_g_1a = x[N010];
        let v_k_1a = x[N011];

        let v_p_1b = x[N012];
        let v_g_1b = x[N013];
        let v_k_1b = x[N014];

        let state_1a = self.v1a.calc(v_p_1a - v_k_1a, v_g_1a - v_k_1a);
        let state_1b = self.v1b.calc(v_p_1b - v_k_1b, v_g_1b - v_k_1b);

        let i_p_1a = state_1a.ip - state_1a.g_plate * (v_p_1a - v_k_1a) - state_1a.g_m * (v_g_1a - v_k_1a);
        let i_g_1a = state_1a.ig - state_1a.g_grid * (v_g_1a - v_k_1a);
        let i_p_1b = state_1b.ip - state_1b.g_plate * (v_p_1b - v_k_1b) - state_1b.g_m * (v_g_1b - v_k_1b);
        let i_g_1b = state_1b.ig - state_1b.g_grid * (v_g_1b - v_k_1b);

        mna.stamp_current_source(N009, N011, i_p_1a);
        mna.stamp_current_source(N010, N011, i_g_1a);
        mna.stamp_current_source(N012, N014, i_p_1b);
        mna.stamp_current_source(N013, N014, i_g_1b);

        match mode {
            StampMode::AB(update_lu) => {
                mna.stamp_conductance(N009, N011, state_1a.g_plate, update_lu);
                mna.stamp_conductance(N010, N011, state_1a.g_grid, update_lu);
                mna.stamp_transconductance(N009, N010, N011, state_1a.g_m, update_lu);

                mna.stamp_conductance(N012, N014, state_1b.g_plate, update_lu);
                mna.stamp_conductance(N013, N014, state_1b.g_grid, update_lu);
                mna.stamp_transconductance(N012, N013, N014, state_1b.g_m, update_lu);
            },
            _ => {}
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        self.swap_state_if_necessary(mna);
        mna.solve(self, v_in, N008);

        let offset = self.lead as usize * CAPS;

        mna.update_capacitor_z_state_gnd(mna.x[N011], self.c2, &mut self.cap_z_state[offset + 0]);
        mna.update_capacitor_z_state(mna.x[N011], mna.x[N007], self.c3, &mut self.cap_z_state[offset + 1]);
        mna.update_capacitor_z_state(mna.x[N004], mna.x[N005], self.c4, &mut self.cap_z_state[offset + 2]);
        mna.update_capacitor_z_state(mna.x[N004], mna.x[N003], self.c5, &mut self.cap_z_state[offset + 3]);
        mna.update_capacitor_z_state(mna.x[N009], mna.x[N001], self.c6, &mut self.cap_z_state[offset + 4]);
        mna.update_capacitor_z_state(mna.x[N009], mna.x[N009], self.c7, &mut self.cap_z_state[offset + 5]);
        mna.update_capacitor_z_state(mna.x[N006], mna.x[N013], self.c8, &mut self.cap_z_state[offset + 6]);
        mna.update_capacitor_z_state_gnd(mna.x[N014], self.c9, &mut self.cap_z_state[offset + 7]);

        mna.update_capacitor_z_state(mna.x[N009], mna.x[N010], CAG, &mut self.cap_z_state[offset + 8]);
        mna.update_capacitor_z_state(mna.x[N009], mna.x[N011], CAK, &mut self.cap_z_state[offset + 9]);
        mna.update_capacitor_z_state(mna.x[N010], mna.x[N011], CGK, &mut self.cap_z_state[offset + 10]);

        mna.update_capacitor_z_state(mna.x[N012], mna.x[N013], CAG, &mut self.cap_z_state[offset + 11]);
        mna.update_capacitor_z_state(mna.x[N012], mna.x[N014], CAK, &mut self.cap_z_state[offset + 12]);
        mna.update_capacitor_z_state(mna.x[N013], mna.x[N014], CGK, &mut self.cap_z_state[offset + 13]);

        mna.x[N012]
    }
}

#[cfg(test)]
mod stage1 {
    use super::*;

    #[test]
    fn s1() {
        let mut c = Stage1::new();

        let inputs = [0.0, 0.5, 1.0];
        let mut outputs = [0.0, 0.0, 0.0];
        for i in 0..3 {
            outputs[i] = c.process(inputs[i]);
        }
        #[cfg(feature = "stats")] c.mna.print_stats("stage 1", 3.0);
        println!("{inputs:?} => {outputs:?}");
    }
}
