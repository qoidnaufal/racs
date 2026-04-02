use math::{vecf, create_vec, vector::VecF};
use mna::{block::*, state::*, sub_circuit};
use wdf::tree::WdfPort;
use wdf::adaptor::*;
use wdf::linear_elements::*;
use components::triode::TriodeModel;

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

const NS: usize = 15;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

create_vec!(CapZState => [f64; 13]);
sub_circuit!(Stage1, V1AV1B, 15, 2);

pub fn vin_r1() -> impl WdfPort {
    let vin = VoltageSource::new(1e-9);
    let r1 = Resistor::new(1e6);
    let p1 = ParallelAdaptor::new(vin, r1);

    p1
}

pub struct V1AV1B {
    pub r1: f64,
    pub r2: f64,
    pub r3: f64,
    pub r4: f64,
    pub r_bass_shift: f64,
    pub c1: f64,
    pub c2: f64,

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

    pub r7: f64,
    pub r8: f64,
    pub r9: f64,
    pub c7: f64,
    pub c13: f64,

    pub cap_z_state: CapZState,
    pub v1a_triode: TriodeModel,
    pub v1b_triode: TriodeModel,
}

const R_VOL1: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBBLE: f64 = 250e3;

impl Block<NS, VS, M, LEN> for V1AV1B {
    const INIT: Self = Self {
        r1: 1e6,
        r2: 1.5e3,
        r3: 15e3,
        r4: 150e3,
        r_bass_shift: 1.0,
        c1: 0.47e-6,
        c2: 15e-6,
        r5: 100e3,
        r6: 10e6,
        r_trebble_shift: 1e12,
        r_bright: 1e12,
        rtop_vol1: R_VOL1 * (1.0 - 0.75),
        rbot_vol1: R_VOL1 * 0.75,
        rtop_treble: R_TREBBLE * (1.0 - 0.6),
        rbot_treble: R_TREBBLE * 0.6,
        r_bass: R_BASS * 0.3,
        r_mid: R_MIDDLE * 0.45,
        c3: 0.047e-6,
        c4: 0.1e-6,
        c5: 250e-12,
        c6: 750e-12,
        c8: 180e-12,
        r7: 1.5e3,
        r8: 100e3,
        r9: 100e3,
        c7: 0.047e-6,
        c13: 15e-6,
        cap_z_state: vecf!(),
        v1a_triode: TriodeModel::Rsd1,
        v1b_triode: TriodeModel::Rsd1,
    };

    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(N000, GND, 0);
        mna.stamp_voltage_source_a(N014, GND, 1);
        mna.b[NS + 1] = VE;

        mna.stamp_resistor_linear(N000, GND, self.r1);
        mna.stamp_resistor_linear(N001, GND, self.r2);
        mna.stamp_resistor_linear(N003, GND, self.r3);
        mna.stamp_resistor_linear(N003, GND, self.r_bass_shift);
        mna.stamp_resistor_linear(N002, N014, self.r4);
        mna.stamp_resistor_linear(N002, N004, self.r5);
    }

    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
    }

    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
    }

    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.x[N011]
    }
}
