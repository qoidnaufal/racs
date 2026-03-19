use crate::triode::Triode;
use crate::vector::VecF64;
use crate::vecf64;

use super::solver::{MnaSolver, StampMode, GND};
use super::tonestack::*;

const V_N020: usize = 0;
const V_N009: usize = 1;
const V_N027: usize = 2;
const V_N003: usize = 3;
const V_N001: usize = 4;
const V_N011: usize = 5;
const V_N024: usize = 6;
const V_N029: usize = 7;
const V_N017: usize = 8;
const V_N035: usize = 9;
const V_N010: usize = 10;
const V_N018: usize = 11;
const V_N030: usize = 12;
const V_N025: usize = 13;
const V_N034: usize = 14;
const V_N026: usize = 15;
const V_N002: usize = 16;

const NS: usize = 17;
const VS: usize = 3;
const M: usize = NS + VS;
const LEN: usize = M * M;

crate::sub_circuit!(LeadStage, LeadChannel, 17, 3);
// crate::create_vec!(f64 => Vec13, 13);
crate::create_vec!(f64 => Vec22, 22);

pub struct LeadChannel {
    // --- Resistors ---
    pub r7 : f64, pub r8 : f64, pub r9 : f64,
    pub r10: f64, pub r11: f64, pub r21: f64,
    pub r22: f64, pub r23: f64, pub r24: f64,
    pub r25: f64, pub r26: f64, pub r27: f64,
    pub r30: f64, pub r31: f64, pub r32: f64,

    // --- Capacitors ---
    pub c7 : f64, pub c10: f64, pub c11: f64,
    pub c13: f64, pub c21: f64, pub c22: f64,
    pub c23: f64, pub c24: f64, pub c25: f64,
    pub c29: f64, pub c30: f64, pub c31: f64,
    pub c32: f64,

    pub ra_lead_drive: f64,
    pub rc_lead_drive: f64,

    // State variables for capacitors (z-domain history)
    // [0]  c13   V1B cathode bypass
    // [1]  c7    V1B plate coupling
    // [2]  c10   mixer path
    // [3]  c21   lead path input
    // [4]  c23   V3B cathode bypass
    // [5]  c22   V3B cathode-grid
    // [6]  c25   V3B->V4A coupling
    // [7]  c24   V4A grid shunt
    // [8]  c29   V4A cathode bypass
    // [9]  c30   V4A plate coupling
    // [10] c31   V4A->mixer coupling
    // [11] c11   mixer shunt
    // [12] c32   mixer shunt
    // [13] V1B Cgk  grid(V_N020) - cathode(V_N027)
    // [14] V1B Cag  plate(V_N009) - grid(V_N020)
    // [15] V1B Cak  plate(V_N009) - cathode(V_N027)
    // [16] V3B Cgk  grid(V_N029) - cathode(V_N035)
    // [17] V3B Cag  plate(V_N017) - grid(V_N029)
    // [18] V3B Cak  plate(V_N017) - cathode(V_N035)
    // [19] V4A Cgk  grid(V_N030) - cathode(V_N034)
    // [20] V4A Cag  plate(V_N025) - grid(V_N030)
    // [21] V4A Cak  plate(V_N025) - cathode(V_N034)
    pub cap_z_state: Vec22,
    // pub cap_z_state: Vec13,
}

const R_VOLUME: f64 = 1e6;
const VE: f64 = 405.0;
const VC: f64 = 410.0;

impl LeadChannel {
    #[inline(always)]
    pub fn set_gain(&mut self, val: f64) {
        let p = val.powi(2);

        self.ra_lead_drive = R_VOLUME * (1.0 - p);
        self.rc_lead_drive = R_VOLUME * p;

        if self.ra_lead_drive < 1.0 { self.ra_lead_drive = 1.0 }
        if self.rc_lead_drive < 1.0 { self.rc_lead_drive = 1.0 }
    }

    // #[inline(always)]
    // pub fn stamp_non_linear_simd(&self, x: &VecF64<M>, _mna: &mut MnaSolver<NS, VS, M>, _mode: StampMode) {
    //     let _s = crate::triode::simd::calculate_simd(
    //         [x[V_N009] - x[V_N027], x[V_N017] - x[V_N035]],
    //         [x[V_N020] - x[V_N027], x[V_N029] - x[V_N035]],
    //     );
    // }
}

impl ToneStack<NS, VS, M, LEN> for LeadChannel {
    const INIT: Self = Self {
        r7 : 1.5e3, r8 : 100e3, r9 : 100e3,
        r10: 3.3e6, r11: 680e3, r21: 680e3,
        r22: 475e3, r23: 1.5e3, r24: 68e3,
        r25: 270e3, r26: 82e3,  r27: 274e3,
        r30: 3.3e3, r31: 220e3, r32: 100e3,

        c7 : 0.1e-6,  c10: 20e-12,   c11: 47e-12,
        c13: 22e-6,   c21: 0.02e-6,  c22: 120e-12,
        c23: 2.2e-6,  c24: 1000e-12, c25: 0.022e-6,
        c29: 0.22e-6, c30: 0.047e-6, c31: 250e-12,
        c32: 500e-12,

        ra_lead_drive: {
            let p: f64 = 0.5 * 0.5;
            R_VOLUME * (1.0 - p)
        },
        rc_lead_drive: {
            let p: f64 = 0.5 * 0.5;
            R_VOLUME * p
        },
        cap_z_state: vecf64!(),
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaSolver<NS, VS, M, LEN>) {
        // --- Sources Topology ---
        mna.stamp_voltage_source_a(V_N020, GND, 0);
        mna.stamp_voltage_source_a(V_N003, GND, 1);
        mna.stamp_voltage_source_a(V_N010, GND, 2);
        mna.b_linear[NS + 1] = VE;
        mna.b_linear[NS + 2] = VC;

        // --- V1B Stage ---
        mna.stamp_resistor_linear(V_N027, GND, self.r7);
        mna.stamp_resistor_linear(V_N009, V_N003, self.r8);
        mna.stamp_capacitor_a(V_N027, GND, self.c13);

        // --- V1B Output Coupling (CRITICAL, NOW CORRECT) ---
        // C7 AC-couples the plate N009 to the junction node N001. This blocks DC.
        mna.stamp_capacitor_a(V_N001, V_N009, self.c7);
        // R9 provides the DC path to ground for N001 and everything connected to it.
        // This forces the DC voltage at N001 (and thus the lead grid) to be 0V.
        mna.stamp_resistor_linear(V_N001, GND, self.r9);

        // --- Mixer (Rhythm Path from N001) ---
        mna.stamp_resistor_linear(V_N002, V_N001, self.r10);
        mna.stamp_capacitor_a(V_N002, V_N001, self.c10);

        // --- Lead Path (Input from N001) ---
        mna.stamp_capacitor_a(V_N011, V_N001, self.c21);
        mna.stamp_resistor_linear(V_N011, V_N024, self.r21);
        mna.stamp_resistor_linear(V_N024, V_N029, self.ra_lead_drive);
        mna.stamp_resistor_linear(V_N029, GND, self.rc_lead_drive);
        mna.stamp_resistor_linear(V_N029, GND, self.r22);

        // --- V3B Stage ---
        mna.stamp_resistor_linear(V_N017, V_N010, self.r26);
        mna.stamp_resistor_linear(V_N035, GND, self.r23);
        mna.stamp_capacitor_a(V_N035, GND, self.c23);
        mna.stamp_capacitor_a(V_N035, V_N029, self.c22);

        // --- V3B->V4A Coupling ---
        mna.stamp_capacitor_a(V_N018, V_N017, self.c25);
        mna.stamp_resistor_linear(V_N030, V_N018, self.r25);
        mna.stamp_resistor_linear(V_N030, GND, self.r24);
        mna.stamp_capacitor_a(V_N030, GND, self.c24);

        // --- V4A Stage ---
        mna.stamp_resistor_linear(V_N025, V_N010, self.r27);
        mna.stamp_resistor_linear(V_N034, GND, self.r30);
        mna.stamp_capacitor_a(V_N034, GND, self.c29);

        // --- V4A->Mixer Coupling ---
        mna.stamp_capacitor_a(V_N026, V_N025, self.c30);
        mna.stamp_resistor_linear(V_N002, V_N026, self.r31);
        mna.stamp_capacitor_a(V_N002, V_N026, self.c31);

        // --- Final Mixer Load on N002 ---
        mna.stamp_resistor_linear(V_N002, GND, self.r11);
        mna.stamp_resistor_linear(V_N002, GND, self.r32);
        mna.stamp_capacitor_a(V_N002, GND, self.c11);
        mna.stamp_capacitor_a(V_N002, GND, self.c32);

        // --- Triode parasitic capacitances ---
        // V1B: plate=V_N009, grid=V_N020, cathode=V_N027
        mna.stamp_capacitor_a(V_N020, V_N027, Triode::CGK); // V1B Cgk
        mna.stamp_capacitor_a(V_N009, V_N020, Triode::CAG); // V1B Cag
        mna.stamp_capacitor_a(V_N009, V_N027, Triode::CAK); // V1B Cak
        // V3B: plate=V_N017, grid=V_N029, cathode=V_N035
        mna.stamp_capacitor_a(V_N029, V_N035, Triode::CGK); // V3B Cgk
        mna.stamp_capacitor_a(V_N017, V_N029, Triode::CAG); // V3B Cag
        mna.stamp_capacitor_a(V_N017, V_N035, Triode::CAK); // V3B Cak
        // V4A: plate=V_N025, grid=V_N030, cathode=V_N034
        mna.stamp_capacitor_a(V_N030, V_N034, Triode::CGK); // V4A Cgk
        mna.stamp_capacitor_a(V_N025, V_N030, Triode::CAG); // V4A Cag
        mna.stamp_capacitor_a(V_N025, V_N034, Triode::CAK); // V4A Cak
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaSolver<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_capacitor_b(V_N027, GND, self.cap_z_state[0]);
        mna.stamp_capacitor_b(V_N001, V_N009, self.cap_z_state[1]);
        mna.stamp_capacitor_b(V_N002, V_N001, self.cap_z_state[2]);
        mna.stamp_capacitor_b(V_N011, V_N001, self.cap_z_state[3]);
        mna.stamp_capacitor_b(V_N035, GND, self.cap_z_state[4]);
        mna.stamp_capacitor_b(V_N035, V_N029, self.cap_z_state[5]);
        mna.stamp_capacitor_b(V_N018, V_N017, self.cap_z_state[6]);
        mna.stamp_capacitor_b(V_N030, GND, self.cap_z_state[7]);
        mna.stamp_capacitor_b(V_N034, GND, self.cap_z_state[8]);
        mna.stamp_capacitor_b(V_N026, V_N025, self.cap_z_state[9]);
        mna.stamp_capacitor_b(V_N002, V_N026, self.cap_z_state[10]);
        mna.stamp_capacitor_b(V_N002, GND, self.cap_z_state[11]);
        mna.stamp_capacitor_b(V_N002, GND, self.cap_z_state[12]);

        // V1B parasitic history currents
        mna.stamp_capacitor_b(V_N020, V_N027, self.cap_z_state[13]); // V1B Cgk
        mna.stamp_capacitor_b(V_N009, V_N020, self.cap_z_state[14]); // V1B Cag
        mna.stamp_capacitor_b(V_N009, V_N027, self.cap_z_state[15]); // V1B Cak
        // V3B parasitic history currents
        mna.stamp_capacitor_b(V_N029, V_N035, self.cap_z_state[16]); // V3B Cgk
        mna.stamp_capacitor_b(V_N017, V_N029, self.cap_z_state[17]); // V3B Cag
        mna.stamp_capacitor_b(V_N017, V_N035, self.cap_z_state[18]); // V3B Cak
        // V4A parasitic history currents
        mna.stamp_capacitor_b(V_N030, V_N034, self.cap_z_state[19]); // V4A Cgk
        mna.stamp_capacitor_b(V_N025, V_N030, self.cap_z_state[20]); // V4A Cag
        mna.stamp_capacitor_b(V_N025, V_N034, self.cap_z_state[21]); // V4A Cak
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF64<M>, mna: &mut MnaSolver<NS, VS, M, LEN>, mode: StampMode) {
        // Calculate the state of each triode ONCE.
        let ts1b = Triode::calulate(x[V_N009] - x[V_N027], x[V_N020] - x[V_N027]);
        let ts3b = Triode::calulate(x[V_N017] - x[V_N035], x[V_N029] - x[V_N035]);
        let ts4a = Triode::calulate(x[V_N025] - x[V_N034], x[V_N030] - x[V_N034]);

        // --- Stamp V1B ---
        if matches!(mode, StampMode::AB) { // Only stamp A matrix when requested
            mna.stamp_conductance(V_N009, V_N027, ts1b.g_p);
            mna.a.add(V_N009, V_N020, ts1b.g_g); mna.a.sub(V_N009, V_N027, ts1b.g_g);
            mna.a.sub(V_N027, V_N020, ts1b.g_g); mna.a.add(V_N027, V_N027, ts1b.g_g);
            mna.stamp_conductance(V_N020, V_N027, ts1b.g_ig);
        }

        let i_p1b_lin = ts1b.ip
            - ts1b.g_p * (x[V_N009] - x[V_N027])
            - ts1b.g_g * (x[V_N020] - x[V_N027]);
        mna.stamp_current_source(V_N009, V_N027, i_p1b_lin);

        let i_g1b_lin = ts1b.ig - ts1b.g_ig * (x[V_N020] - x[V_N027]);
        mna.stamp_current_source(V_N020, V_N027, i_g1b_lin);

        // --- Stamp V3B ---
        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N017, V_N035, ts3b.g_p);
            mna.a.add(V_N017, V_N029, ts3b.g_g); mna.a.sub(V_N017, V_N035, ts3b.g_g);
            mna.a.sub(V_N035, V_N029, ts3b.g_g); mna.a.add(V_N035, V_N035, ts3b.g_g);
            mna.stamp_conductance(V_N029, V_N035, ts3b.g_ig);
        }

        let i_p3b_lin = ts3b.ip
            - ts3b.g_p * (x[V_N017] - x[V_N035])
            - ts3b.g_g * (x[V_N029] - x[V_N035]);
        mna.stamp_current_source(V_N017, V_N035, i_p3b_lin);

        let i_g3b_lin = ts3b.ig - ts3b.g_ig * (x[V_N029] - x[V_N035]);
        mna.stamp_current_source(V_N029, V_N035, i_g3b_lin);

        // --- Stamp V4A ---
        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N025, V_N034, ts4a.g_p);
            mna.a.add(V_N025, V_N030, ts4a.g_g); mna.a.sub(V_N025, V_N034, ts4a.g_g);
            mna.a.sub(V_N034, V_N030, ts4a.g_g); mna.a.add(V_N034, V_N034, ts4a.g_g);
            mna.stamp_conductance(V_N030, V_N034, ts4a.g_ig);
        }

        let i_p4a_lin = ts4a.ip
            - ts4a.g_p * (x[V_N025] - x[V_N034])
            - ts4a.g_g * (x[V_N030] - x[V_N034]);
        mna.stamp_current_source(V_N025, V_N034, i_p4a_lin);

        let i_g4a_lin = ts4a.ig - ts4a.g_ig * (x[V_N030] - x[V_N034]);
        mna.stamp_current_source(V_N030, V_N034, i_g4a_lin);
    }

    // #[inline(always)]
    // fn stamp_non_linear(&self, x: &VecF64<M>, mna: &mut MnaSolver<NS, VS, M, LEN>, mode: StampMode) {
    //     // Calculate the state of each triode ONCE.
    //     let ts1b = Triode::calulate(x[V_N009] - x[V_N027], x[V_N020] - x[V_N027]);
    //     let ts3b = Triode::calulate(x[V_N017] - x[V_N035], x[V_N029] - x[V_N035]);
    //     let ts4a = Triode::calulate(x[V_N025] - x[V_N034], x[V_N030] - x[V_N034]);

    //     // --- Stamp V1B ---
    //     if matches!(mode, StampMode::AB) { // Only stamp A matrix when requested
    //         mna.stamp_conductance(V_N009, V_N027, ts1b.g_p);
    //         let a = &mut mna.a;
    //         a[V_N009][V_N020] += ts1b.g_g; a[V_N009][V_N027] -= ts1b.g_g;
    //         a[V_N027][V_N020] -= ts1b.g_g; a[V_N027][V_N027] += ts1b.g_g;
    //         mna.stamp_conductance(V_N020, V_N027, ts1b.g_ig);
    //     }

    //     let i_p1b_lin = ts1b.ip
    //         - ts1b.g_p * (mna.x[V_N009] - mna.x[V_N027])
    //         - ts1b.g_g * (mna.x[V_N020] - mna.x[V_N027]);
    //     mna.stamp_current_source(V_N009, V_N027, i_p1b_lin);
    //     let i_g1b_lin = ts1b.ig - ts1b.g_ig * (mna.x[V_N020] - mna.x[V_N027]);
    //     mna.stamp_current_source(V_N020, V_N027, i_g1b_lin);

    //     // --- Stamp V3B ---
    //     if matches!(mode, StampMode::AB) {
    //         mna.stamp_conductance(V_N017, V_N035, ts3b.g_p);
    //         let a = &mut mna.a;
    //         a[V_N017][V_N029] += ts3b.g_g; a[V_N017][V_N035] -= ts3b.g_g;
    //         a[V_N035][V_N029] -= ts3b.g_g; a[V_N035][V_N035] += ts3b.g_g;
    //         mna.stamp_conductance(V_N029, V_N035, ts3b.g_ig);
    //     }

    //     let i_p3b_lin = ts3b.ip
    //         - ts3b.g_p * (mna.x[V_N017] - mna.x[V_N035])
    //         - ts3b.g_g * (mna.x[V_N029] - mna.x[V_N035]);
    //     mna.stamp_current_source(V_N017, V_N035, i_p3b_lin);
    //     let i_g3b_lin = ts3b.ig - ts3b.g_ig * (mna.x[V_N029] - mna.x[V_N035]);
    //     mna.stamp_current_source(V_N029, V_N035, i_g3b_lin);

    //     // --- Stamp V4A ---
    //     if matches!(mode, StampMode::AB) {
    //         mna.stamp_conductance(V_N025, V_N034, ts4a.g_p);
    //         let a = &mut mna.a;
    //         a[V_N025][V_N030] += ts4a.g_g; a[V_N025][V_N034] -= ts4a.g_g;
    //         a[V_N034][V_N030] -= ts4a.g_g; a[V_N034][V_N034] += ts4a.g_g;
    //         mna.stamp_conductance(V_N030, V_N034, ts4a.g_ig);
    //     }

    //     let i_p4a_lin = ts4a.ip
    //         - ts4a.g_p * (mna.x[V_N025] - mna.x[V_N034])
    //         - ts4a.g_g * (mna.x[V_N030] - mna.x[V_N034]);
    //     mna.stamp_current_source(V_N025, V_N034, i_p4a_lin);
    //     let i_g4a_lin = ts4a.ig - ts4a.g_ig * (mna.x[V_N030] - mna.x[V_N034]);
    //     mna.stamp_current_source(V_N030, V_N034, i_g4a_lin);
    // }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaSolver<NS, VS, M, LEN>, v_in: f64) -> f64 {
        self.solve(mna, v_in);

        mna.update_capacitor_state(mna.x[V_N027], 0.0,           self.c13, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N001], mna.x[V_N009], self.c7,  &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[V_N002], mna.x[V_N001], self.c10, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[V_N011], mna.x[V_N001], self.c21, &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[V_N035], 0.0,           self.c23, &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[V_N035], mna.x[V_N029], self.c22, &mut self.cap_z_state[5]);
        mna.update_capacitor_state(mna.x[V_N018], mna.x[V_N017], self.c25, &mut self.cap_z_state[6]);
        mna.update_capacitor_state(mna.x[V_N030], 0.0,           self.c24, &mut self.cap_z_state[7]);
        mna.update_capacitor_state(mna.x[V_N034], 0.0,           self.c29, &mut self.cap_z_state[8]);
        mna.update_capacitor_state(mna.x[V_N026], mna.x[V_N025], self.c30, &mut self.cap_z_state[9]);
        mna.update_capacitor_state(mna.x[V_N002], mna.x[V_N026], self.c31, &mut self.cap_z_state[10]);
        mna.update_capacitor_state(mna.x[V_N002], -1.0,          self.c11, &mut self.cap_z_state[11]);
        mna.update_capacitor_state(mna.x[V_N002], -1.0,          self.c32, &mut self.cap_z_state[12]);
        
        // V1B parasitic capacitance state updates
        mna.update_capacitor_state(mna.x[V_N020], mna.x[V_N027], Triode::CGK, &mut self.cap_z_state[13]); // V1B Cgk
        mna.update_capacitor_state(mna.x[V_N009], mna.x[V_N020], Triode::CAG, &mut self.cap_z_state[14]); // V1B Cag
        mna.update_capacitor_state(mna.x[V_N009], mna.x[V_N027], Triode::CAK, &mut self.cap_z_state[15]); // V1B Cak
        // V3B parasitic capacitance state updates
        mna.update_capacitor_state(mna.x[V_N029], mna.x[V_N035], Triode::CGK, &mut self.cap_z_state[16]); // V3B Cgk
        mna.update_capacitor_state(mna.x[V_N017], mna.x[V_N029], Triode::CAG, &mut self.cap_z_state[17]); // V3B Cag
        mna.update_capacitor_state(mna.x[V_N017], mna.x[V_N035], Triode::CAK, &mut self.cap_z_state[18]); // V3B Cak
        // V4A parasitic capacitance state updates
        mna.update_capacitor_state(mna.x[V_N030], mna.x[V_N034], Triode::CGK, &mut self.cap_z_state[19]); // V4A Cgk
        mna.update_capacitor_state(mna.x[V_N025], mna.x[V_N030], Triode::CAG, &mut self.cap_z_state[20]); // V4A Cag
        mna.update_capacitor_state(mna.x[V_N025], mna.x[V_N034], Triode::CAK, &mut self.cap_z_state[21]); // V4A Cak

        mna.x[V_N002]
    }
}
