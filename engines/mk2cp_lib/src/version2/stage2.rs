use math::matrix::Matrix;
use mna::state2::MnaState2;
use mna::state2::Model;
use mna::state2::Circuit;
use mna::state2::{ReactiveBuilder, VariablesBuilder};
use components::triode::{self, TriodeModel, SimdState};
use components::linear::*;

const N014: usize = 0;
const N016: usize = 1;
const N017: usize = 2;
const N022: usize = 3;
const N026: usize = 4;
const N027: usize = 5;
const N028: usize = 6;
const N029: usize = 7;
const N030: usize = 8;
const N018: usize = 9;

const N019: usize = 10;
const N020: usize = 11;
const N021: usize = 12;
const N023: usize = 13;
const N024: usize = 14;
const N025: usize = 15;

const NODES: usize = 16;
const VS: usize = 2;
const SWITCHES: usize = 3;
const NUM_X: usize = 18;

const R_LEAD_DRIVE: f64 = 1e6;

mna::build_resistor!(
    NODES, ResistorState, 16 {
        r10: 100e3             => (N016,),
        r11: 3.3e6             => (N016, N030),
        r12: 680e3             => (N030,),

        r13: 680e3             => (N017, N018),
        r14: 470e3             => (N019,),
        r15: 1.5e3             => (N021,),
        r16: 82e3              => (N027, N020),
        r17: 270e3             => (N022, N023),
        r18: 68e3              => (N023,),
        r19: 274e3             => (N027, N024),
        r20: 15e3              => (N026,),      // 15e3 / 6.8e3 / (22e3) mark iv
        r21: 3.3e3             => (N025,),
        r22: 220e3             => (N028, N029),
        r23: 100e3             => (N029,),

        lead_top: R_LEAD_DRIVE => (N018, N019),
        lead_bot: R_LEAD_DRIVE => (N019,)
    }
);

// mna::build_reactive!(
//     NODES, ReactiveState,
//     c: 18 {
//         c10: 0.047e-6 => (N014, N016),
//         c11: 20e-12   => (N016, N030),
//         c12: 47e-12   => (N030,),

//         c14: 120e-12  => (N021, N019),
//         c15: 2.2e-6   => (N021,),
//         c17: 0.022e-6 => (N020, N022),
//         c18: 1000e-12 => (N023,),
//         c19: 1000e-12 => (N027, N024),  // 1000pF / (500pF) mark iv
//         c20: 0.22e-6  => (N025, N026),  // c_bright
//         c21: 0.047e-6 => (N024, N028),
//         c22: 250e-12  => (N028, N029),
//         c23: 500e-12  => (N029,),

//         v3b_cag: triode::CAG => (N020, N019),
//         v3b_cak: triode::CAK => (N020, N021),
//         v3b_cgk: triode::CGK => (N019, N021),
//         v4a_cag: triode::CAG => (N024, N023),
//         v4a_cak: triode::CAK => (N024, N025),
//         v4a_cgk: triode::CGK => (N023, N025),
//     }
// );

mna::define_state!(Stage2, Stage2Inner, NODES, VS, SWITCHES, 2, 1, 0, NUM_X);

pub struct Stage2Inner {
    pub lead_drive: Potentiometer,
    pub lead: bool,
    pub lead_bright: bool,
    pub v3b: TriodeModel,
    pub v4a: TriodeModel,
}

impl Stage2Inner {
    pub fn set_lead_drive(&mut self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, scale: f64) {
        const G_GAIN: f64 = 1.0 / R_LEAD_DRIVE;
        self.lead_drive.update(R_LEAD_DRIVE, scale);
        mna.update_variable_state(1.0/(self.lead_drive.g_top - G_GAIN), 0);
        mna.update_variable_state(1.0/(self.lead_drive.g_bot - G_GAIN), 1);
    }

    pub fn toggle_lead(&mut self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, active: bool) {
        self.lead = active;
        mna.update_switch_state(N016, N017, 0, active);
        mna.update_switch_state(N029, N030, 1, active);
    }

    pub fn toggle_lead_bright(&mut self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, active: bool) {
        self.lead_bright = active;
        mna.update_switch_state_grounded(N026, 2, active);
    }
}

impl Model<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X> for Stage2Inner {
    fn new() -> Self {
        Self {
            lead_drive: Potentiometer::new(R_LEAD_DRIVE, 0.6),
            lead: true,
            lead_bright: true,
            v3b: TriodeModel::Rsd1,
            v4a: TriodeModel::Rsd1,
        }
    }

    fn set_constant_input_state(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>) {
        mna.stamp_voltage_source_incident(N014, 0);
        mna.stamp_voltage_source_incident(N027, 1);
        mna.set_input(1, crate::VC3);
    }

    fn build_resistor_state(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>) {
        mna.set_resistor_state(ResistorState::STATE.as_slice());
    }

    fn build_reactive_state(&self, builder: &mut ReactiveBuilder<'_, NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>) {
        builder
            .stamp_capacitor(N014, N016, 0.047e-6)
            .stamp_capacitor(N016, N030, 20e-12)
            .stamp_capacitor_grounded(N030, 47e-12)
            .stamp_capacitor(N021, N019, 120e-12)
            .stamp_capacitor_grounded(N021, 2.2e-6)
            .stamp_capacitor(N020, N022, 0.022e-6)
            .stamp_capacitor_grounded(N023, 1000e-12)
            .stamp_capacitor(N027, N024, 1000e-12)   // v4a plate input cap -> 1000pF / (500pF on mark iv)
            .stamp_capacitor(N025, N026, 0.22e-6)    // c_bright
            .stamp_capacitor(N024, N028, 0.047e-6)
            .stamp_capacitor(N028, N029, 250e-12)
            .stamp_capacitor_grounded(N029, 500e-12)
            .stamp_capacitor(N020, N019, triode::CAG)
            .stamp_capacitor(N020, N021, triode::CAK)
            .stamp_capacitor(N019, N021, triode::CGK)
            .stamp_capacitor(N024, N023, triode::CAG)
            .stamp_capacitor(N024, N025, triode::CAK)
            .stamp_capacitor(N023, N025, triode::CGK)
            .finish();
    }

    fn build_variables(&self, builder: &mut VariablesBuilder<'_, NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL>) {
        builder
            .stamp_switch_ideal(N016, N017, self.lead)
            .stamp_switch_ideal(N029, N030, self.lead)
            .stamp_switch_ideal_grounded(N026, self.lead_bright)
            .stamp_pot_incident_grounded(N018, N019)
            .stamp_non_linear_incident(N019, N020, N021)
            .stamp_non_linear_incident(N023, N024, N025)
            .finish();
    }

    fn stamp_non_linear(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>) {
        let v_p_3b = mna.get_voltage(N020);
        let v_g_3b = mna.get_voltage(N019);
        let v_k_3b = mna.get_voltage(N021);

        let v_p_4a = mna.get_voltage(N024);
        let v_g_4a = mna.get_voltage(N023);
        let v_k_4a = mna.get_voltage(N025);

        let SimdState {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m,
        } = triode::calc_simd_2(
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

        // let j_nl_inv = math::mat!(NUM_NL_2 => [
        //     1.0/g_grid[0],                  0.0,             0.0,                            0.0,
        //     -g_m[0]/(g_grid[0]*g_plate[0]), 1.0/g_plate[0],  0.0,                            0.0,
        //     0.0,                            0.0,             1.0/g_grid[1],                  0.0,
        //     0.0,                            0.0,             -g_m[1]/(g_grid[1]*g_plate[1]), 1.0/g_plate[1],
        // ]);

        mna.stamp_nl_conductance(g_grid[0], g_plate[0], g_m[0], 0);
        mna.stamp_nl_conductance(g_grid[1], g_plate[1], g_m[1], 1);
    }

    fn process(&mut self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, v_in: f64) -> f64 {
        mna.set_input(0, v_in);
        mna.solve(self);
        mna.get_voltage(N030)
    }
}

#[cfg(test)]
mod s2_mna2 {
    use super::*;
    use crate::version2::stage1::{Stage1, Stage1Inner};
    use math::heap::heap_matrix::HeapVector;

    const NUM_SAMPLE: usize = 200;

    #[allow(unused)]
    fn sine_wave() -> Box<[f64]> {
        (0..NUM_SAMPLE).map(|n| {
            let t = n as f64 / 48e3;
            (2.0 * core::f64::consts::PI * 440.0 * t).sin()
        }).collect()
    }

    #[test]
    fn circuit_test() {
        let mut stage1 = Stage1::new(48e3, 1.0);
        let mut stage2 = Stage2::new(48e3, 1.0);

        stage1.update_pot(Stage1Inner::set_vol, 0.75);
        stage1.update_pot(Stage1Inner::set_treble, 0.8);
        stage1.update_pot(Stage1Inner::set_bass, 0.25);
        stage1.update_pot(Stage1Inner::set_mid, 0.33);
        stage2.update_pot(Stage2Inner::set_lead_drive, 0.7);

        let samples = sine_wave();
        let mut out: HeapVector<NUM_SAMPLE> = HeapVector::zero();
        for i in 0..NUM_SAMPLE {
            let out1 = stage1.process(samples[i]);
            out[i] = stage2.process(out1);
        }
        println!(" >> output: {:?}", out.data);
        #[cfg(feature = "stats")]
        stage2.mna.stats.print_stats("stage2 - state2", NUM_SAMPLE as f64);
    }
}
