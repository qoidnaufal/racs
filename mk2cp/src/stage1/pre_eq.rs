use math::vector::VecF;
use math::vecf;
use mna::block::*;
use mna::state::*;

const V_N004: usize = 0;
const V_N005: usize = 1;
const V_N008: usize = 2;
const V_N015: usize = 3;
const V_N016: usize = 4;
const V_N028: usize = 5;
const V_N007: usize = 6;
const V_N011: usize = 7;
const V_N020: usize = 8;

const NS: usize = 9;
const VS: usize = 1;
const M: usize = NS + VS;
const LEN: usize = M * M;

math::create_vec!(VecF5 => [f64; 5]);
mna::sub_circuit!(PreGainEq, ToneControl, 9, 1);

pub struct ToneControl {
    pub r5: f64,
    pub r6: f64,
    pub r_trebble_shift: f64,
    pub r_bright: f64,

    pub rtop_vol1: f64,
    pub rbot_vol1: f64,
    pub rtop_treble: f64,
    pub rbot_treble: f64,
    pub r_bass: f64,
    pub r_mid: f64,

    pub c3: f64,
    pub c4: f64,
    pub c5: f64,
    pub c6: f64,
    pub c8: f64,

    pub cap_z_state: VecF5,
}

const R_VOL1: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBBLE: f64 = 250e3;

impl ToneControl {
    /// val between 0-1
    #[inline(always)]
    pub fn set_volume1(&mut self, volume: f64) {
        let val = volume * volume;
        self.rtop_vol1 = (R_VOL1 * (1.0 - val)).max(1e-12);
        self.rbot_vol1 = (R_VOL1 * val).max(1e-12);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_treble(&mut self, trebble: f64) {
        let val = trebble * trebble;
        self.rtop_treble = (R_TREBBLE * (1.0 - val)).max(1e-12);
        self.rbot_treble = (R_TREBBLE * val).max(1e-12);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_bass(&mut self, bass: f64) {
        let val = bass * bass;
        self.r_bass = (R_BASS * val).max(1e-12);
    }

    /// val between 0-1
    #[inline(always)]
    pub fn set_middle(&mut self, middle: f64) {
        let val = middle * middle;
        self.r_mid = (R_MIDDLE * val).max(1e-12);
    }

    #[inline(always)]
    pub fn trebble_shift(&mut self, active: bool) {
        if active {
            self.r_trebble_shift = 1.0
        } else {
            self.r_trebble_shift = 1e12
        }
    }

    #[inline(always)]
    pub fn bright_switch(&mut self, active: bool) {
        if active {
            self.r_trebble_shift = 1.0
        } else {
            self.r_trebble_shift = 1e12
        }
    }
}

impl Block<NS, VS, M, LEN> for ToneControl {
    const INIT: Self = Self {
        r5: 100e3,
        r6: 10e6,
        r_trebble_shift: 1.0,
        r_bright: 1e12,
        rtop_vol1: R_VOL1 * (1.0 - (0.75 * 0.75)),
        rbot_vol1: R_VOL1 * (0.75 * 0.75),
        rtop_treble: R_TREBBLE * (1.0 - (0.6 * 0.6)),
        rbot_treble: R_TREBBLE * (0.6 * 0.6),
        r_bass: R_BASS * (0.25 * 0.25),
        r_mid: R_MIDDLE * (0.45 * 0.45),
        c3: 0.047e-6,
        c4: 0.1e-6,
        c5: 250e-12,
        c6: 750e-12,
        c8: 180e-12,
        cap_z_state: vecf!(),
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(V_N004, GND, 0);

        mna.stamp_resistor_linear(V_N004, V_N015, self.r5);
        mna.stamp_resistor_linear(V_N008, V_N005, self.r6);
        mna.stamp_resistor_linear(V_N008, V_N005, self.r_trebble_shift);
        mna.stamp_resistor_linear(V_N011, V_N020, self.r_bright);

        mna.stamp_resistor_linear(V_N020, V_N007, self.rtop_vol1);
        mna.stamp_resistor_linear(V_N020, GND,    self.rbot_vol1);
        mna.stamp_resistor_linear(V_N005, V_N007, self.rtop_treble);
        mna.stamp_resistor_linear(V_N007, V_N016, self.rbot_treble);
        mna.stamp_resistor_linear(V_N016, V_N028, self.r_bass);
        mna.stamp_resistor_linear(V_N028, GND,    self.r_mid);

        mna.stamp_capacitor_a(V_N004, V_N005, self.c5);
        mna.stamp_capacitor_a(V_N004, V_N008, self.c6);
        mna.stamp_capacitor_a(V_N015, V_N016, self.c4);
        mna.stamp_capacitor_a(V_N015, V_N028, self.c3);
        mna.stamp_capacitor_a(V_N011, V_N007, self.c8);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);

        mna.stamp_capacitor_b(V_N004, V_N005, self.cap_z_state[0]);
        mna.stamp_capacitor_b(V_N004, V_N008, self.cap_z_state[1]);
        mna.stamp_capacitor_b(V_N015, V_N016, self.cap_z_state[2]);
        mna.stamp_capacitor_b(V_N015, V_N028, self.cap_z_state[3]);
        mna.stamp_capacitor_b(V_N011, V_N007, self.cap_z_state[4]);
    }

    #[inline(always)]
    fn stamp_non_linear(&self, _x: &VecF<M>, _mna: &mut MnaState<NS, VS, M, LEN>, _mode: StampMode) {
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[V_N004], mna.x[V_N005], self.c5, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N004], mna.x[V_N008], self.c6, &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[V_N015], mna.x[V_N016], self.c4, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[V_N015], mna.x[V_N028], self.c3, &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[V_N011], mna.x[V_N007], self.c8, &mut self.cap_z_state[4]);

        mna.x[V_N020]
    }
}
