use math::{vecf, create_vec, vector::VecF};
use mna::{block::*, state::*, tonestack};
use components::triode::*;

use crate::VE;
use crate::Sample;

const V_N004: usize = 0;
const V_N033: usize = 1;
const V_N015: usize = 2;
const V_N005: usize = 3;
const V_N008: usize = 4;
const V_N007: usize = 5;
const V_N016: usize = 6;
const V_N028: usize = 7;
const V_N020: usize = 8;
const V_N019: usize = 9;

const NS: usize = 10;
const VS: usize = 1;
const M: usize = NS + VS;
const LEN: usize = M * M;

create_vec!(CapZState => [Sample; 10]);
tonestack!(V1AStage, V1A, NS, VS);

pub struct V1A {
    pub r1:   Sample,
    pub r2:   Sample,
    pub r4:   Sample,
    pub r5:   Sample,
    pub r5a:  Sample,

    pub c1:   Sample,
    pub c2:   Sample,
    pub c3:   Sample,
    pub c4:   Sample,
    pub c5:   Sample,
    pub c6:   Sample,
    pub c13b: Sample,
    
    pub ra_volume1: Sample,
    pub rc_volume1: Sample,
    pub ra_treble:  Sample,
    pub rc_treble:  Sample,
    pub ra_bass:    Sample,
    pub ra_mid:     Sample,
    
    pub cap_z_state: CapZState,
    pub v1a: TriodeModel,
}

const R_VOLUME: Sample = 1e6;
const R_BASS: Sample = 250e3;
const R_MIDDLE: Sample = 10e3;
const R_TREBBLE: Sample = 250e3;

impl V1A {
    pub fn set_volume1(&mut self, val: Sample) {
        // let val = val * val;
        self.ra_volume1 = R_VOLUME * (1.0 - val);
        self.rc_volume1 = R_VOLUME * val;
    }

    pub fn set_bass(&mut self, val: Sample) {
        // let val = val * val;
        self.ra_bass = R_BASS * val;
    }

    pub fn set_middle(&mut self, val: Sample) {
        // let val = val * val;
        self.ra_mid = R_MIDDLE * val;
    }

    pub fn set_treble(&mut self, val: Sample) {
        // let val = val * val;
        self.ra_treble = R_TREBBLE * (1.0 - val);
        self.rc_treble = R_TREBBLE * val;
    }
}

impl Circuit<NS, VS, M, LEN> for V1A {
    const INIT: Self = Self {
        r1: 1e6,
        r2: 1.5e3,
        r4: 150e3,
        r5: 100e3,
        r5a: 100e3,
        c1: 0.47e-6,
        c2: 22e-6,
        c3: 0.047e-6,
        c4: 0.1e-6,
        c5: 250e-12,
        c6: 750e-12,
        c13b: 180e-12,

        // ra_volume1: R_VOLUME * (1.0 - 0.75),
        // rc_volume1: R_VOLUME * 0.75,
        // ra_treble: R_TREBBLE * (1.0 - 0.8),
        // rc_treble: R_TREBBLE * 0.8,
        // ra_bass: R_BASS * 0.25,
        // ra_mid: R_MIDDLE * 0.33,

        ra_volume1: R_VOLUME * (1.0 - (0.75 * 0.75)),
        rc_volume1: R_VOLUME * (0.75 * 0.75),
        ra_treble: R_TREBBLE * (1.0 - (0.8 * 0.8)),
        rc_treble: R_TREBBLE * (0.8 * 0.8),
        ra_bass: R_BASS * (0.25 * 0.25),
        ra_mid: R_MIDDLE * (0.33 * 0.33),

        cap_z_state: vecf!(),
        // v1a: TriodeModel::Koren,
        v1a: TriodeModel::Ehx,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(V_N019, GND, 0);
        mna.b_linear[V_N004 as usize] += VE / self.r4;

        mna.stamp_resistor_linear(V_N004, GND, self.r4);
        mna.stamp_resistor_linear(V_N033, GND, self.r2);
        mna.stamp_resistor_linear(V_N019, GND, self.r1);
        mna.stamp_resistor_linear(V_N004, V_N015, self.r5);
        mna.stamp_resistor_linear(V_N008, V_N007, self.r5a);
        mna.stamp_resistor_linear(V_N020, V_N008, self.ra_volume1);
        mna.stamp_resistor_linear(GND, V_N020, self.rc_volume1);
        mna.stamp_resistor_linear(V_N005, V_N007, self.ra_treble);
        mna.stamp_resistor_linear(V_N007, V_N016, self.rc_treble);
        mna.stamp_resistor_linear(V_N016, V_N028, self.ra_bass);
        mna.stamp_resistor_linear(V_N028, GND, self.ra_mid);

        mna.stamp_capacitor_a(V_N033, GND, self.c1);
        mna.stamp_capacitor_a(V_N033, GND, self.c2);
        mna.stamp_capacitor_a(V_N028, V_N015, self.c3);
        mna.stamp_capacitor_a(V_N016, V_N015, self.c4);
        mna.stamp_capacitor_a(V_N005, V_N004, self.c5);
        mna.stamp_capacitor_a(V_N005, V_N004, self.c6);
        mna.stamp_capacitor_a(V_N020, V_N008, self.c13b);

        mna.stamp_capacitor_a(V_N004, V_N019, CAG);
        mna.stamp_capacitor_a(V_N004, V_N033, CAK);
        mna.stamp_capacitor_a(V_N019, V_N033, CGK);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: Sample) {
        mna.stamp_voltage_source_b(0, v_in);

        mna.stamp_capacitor_b(V_N033, GND, self.cap_z_state[0]);      // C1
        mna.stamp_capacitor_b(V_N033, GND, self.cap_z_state[1]);      // C2
        mna.stamp_capacitor_b(V_N028, V_N015, self.cap_z_state[2]);   // C3
        mna.stamp_capacitor_b(V_N016, V_N015, self.cap_z_state[3]);   // C4
        mna.stamp_capacitor_b(V_N005, V_N004, self.cap_z_state[4]);   // C5
        mna.stamp_capacitor_b(V_N005, V_N004, self.cap_z_state[5]);   // C6
        mna.stamp_capacitor_b(V_N020, V_N008, self.cap_z_state[6]);   // C13B

        mna.stamp_capacitor_b(V_N004, V_N019, self.cap_z_state[7]);
        mna.stamp_capacitor_b(V_N004, V_N033, self.cap_z_state[8]);
        mna.stamp_capacitor_b(V_N019, V_N033, self.cap_z_state[9]);
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        let v_p = x[V_N004];
        let v_g = x[V_N019];
        let v_k = x[V_N033];

        // let ts = Triode::koren(v_p - v_k, v_g - v_k);
        let ts = self.v1a.calc(v_p - v_k, v_g - v_k);

        let i_p = ts.ip - ts.g_plate * (v_p - v_k) - ts.g_m * (v_g - v_k);
        mna.stamp_current_source(V_N004, V_N033, i_p);

        let i_g = ts.ig - ts.g_grid * (v_g - v_k);
        mna.stamp_current_source(V_N019, V_N033, i_g);

        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N004, V_N033, ts.g_plate);
            mna.stamp_conductance(V_N019, V_N033, ts.g_grid);
            mna.stamp_transconductance(V_N004, V_N019, V_N033, ts.g_m);
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: Sample) -> Sample {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[V_N033], 0.0,           self.c1,   &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N033], 0.0,           self.c2,   &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[V_N028], mna.x[V_N015], self.c3,   &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[V_N016], mna.x[V_N015], self.c4,   &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[V_N005], mna.x[V_N004], self.c5,   &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[V_N005], mna.x[V_N004], self.c6,   &mut self.cap_z_state[5]);
        mna.update_capacitor_state(mna.x[V_N020], mna.x[V_N008], self.c13b, &mut self.cap_z_state[6]);

        mna.update_capacitor_state(mna.x[V_N004], mna.x[V_N019], CAG, &mut self.cap_z_state[7]);
        mna.update_capacitor_state(mna.x[V_N004], mna.x[V_N033], CAK, &mut self.cap_z_state[8]);
        mna.update_capacitor_state(mna.x[V_N019], mna.x[V_N033], CGK, &mut self.cap_z_state[9]);

        mna.x[V_N020]
    }
}
