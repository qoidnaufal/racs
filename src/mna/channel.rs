use crate::triode::{Triode, TriodeModel};
use crate::vector::VecF;
use crate::vecf;

use super::state::{MnaState, StampMode, GND};
use super::tonestack::*;

const V_N020: usize = 0;
const V_N009: usize = 1;
const V_N027: usize = 2;
const V_N003: usize = 3;
const V_N001: usize = 4;
const V_N024: usize = 5;
const V_N029: usize = 6;
const V_N017: usize = 7;
const V_N035: usize = 8;
const V_N010: usize = 9;
const V_N018: usize = 10;
const V_N030: usize = 11;
const V_N025: usize = 12;
const V_N034: usize = 13;
const V_N026: usize = 14;
const V_N002: usize = 15;
const V_N011: usize = 16;

const NS: usize = 17;
const VS: usize = 3;
const M: usize = NS + VS;
const LEN: usize = M * M;

const R_VOLUME: f64 = 1e6;
const VE: f64 = 405.0;
const VC: f64 = 410.0;

crate::sub_circuit!(ChannelStage, LeadChannel, 17, 3);
crate::create_vec!(Vec21 => [f64; 21]);

pub struct LeadChannel {
    // --- Resistors ---
    pub r7 : f64, pub r8 : f64, pub r9 : f64,
    pub r10: f64, pub r11: f64, pub r21: f64,
    pub r22: f64, pub r23: f64, pub r24: f64,
    pub r25: f64, pub r26: f64, pub r27: f64,
    pub r30: f64, pub r31: f64, pub r32: f64,
    pub r29: f64,

    // --- missing:
    // r29: 6.8e3, // pull bright
    // channel_select

    // --- Capacitors ---
    pub c7 : f64, pub c10: f64, pub c11: f64,
    pub c13: f64, pub c22: f64, pub c23: f64,
    pub c24: f64, pub c25: f64, pub c29: f64,
    pub c30: f64, pub c31: f64, pub c32: f64,

    pub ra_lead_drive: f64,
    pub rc_lead_drive: f64,

    /// State variables for capacitors (z-domain history)
    /// [[0]]  c13   V1B cathode bypass
    /// [[1]]  c7    V1B plate coupling
    /// [[2]]  c10   mixer path
    /// [[3]]  c23   V3B cathode bypass
    /// [[4]]  c22   V3B cathode-grid
    /// [[5]]  c25   V3B->V4A coupling
    /// [[6]]  c24   V4A grid shunt
    /// [[7]]  c29   V4A cathode bypass
    /// [[8]]  c30   V4A plate coupling
    /// [[9]]  c31   V4A->mixer coupling
    /// [[10]] c11   mixer shunt
    /// [[11]] c32   mixer shunt
    /// [[12]] V1B Cgk  grid(V_N020)  - cathode(V_N027)
    /// [[13]] V1B Cag  plate(V_N009) - grid(V_N020)
    /// [[14]] V1B Cak  plate(V_N009) - cathode(V_N027)
    /// [[15]] V3B Cgk  grid(V_N029)  - cathode(V_N035)
    /// [[16]] V3B Cag  plate(V_N017) - grid(V_N029)
    /// [[17]] V3B Cak  plate(V_N017) - cathode(V_N035)
    /// [[18]] V4A Cgk  grid(V_N030)  - cathode(V_N034)
    /// [[19]] V4A Cag  plate(V_N025) - grid(V_N030)
    /// [[20]] V4A Cak  plate(V_N025) - cathode(V_N034)
    pub cap_z_state: Vec21,

    pub lead: bool,
    pub bright_lead: bool,
    pub triode_model: TriodeModel,
}

impl LeadChannel {
    #[inline(always)]
    pub fn set_gain(&mut self, val: f64) {
        self.ra_lead_drive = R_VOLUME * (1.0 - val);
        self.rc_lead_drive = R_VOLUME * val;

        if self.ra_lead_drive < 1.0 { self.ra_lead_drive = 1.0 }
        if self.rc_lead_drive < 1.0 { self.rc_lead_drive = 1.0 }
    }
}

impl Block<NS, VS, M, LEN> for LeadChannel {
    const INIT: Self = Self {
        r7 : 1.5e3, r8 : 100e3, r9 : 100e3,
        r10: 3.3e6, r11: 680e3, r21: 680e3,
        r22: 475e3, r23: 1.5e3, r24: 68e3,
        r25: 270e3, r26: 82e3,  r27: 270e3,
        r30: 3.3e3, r31: 220e3, r32: 100e3,
        r29: 15e3,

        c7 : 0.047e-6, c10: 10e-12,   c11: 47e-12,
        c13: 15e-6,    c22: 120e-12,  c23: 2.2e-6,
        c24: 1000e-12, c25: 0.022e-6, c29: 0.22e-6,
        c30: 0.047e-6, c31: 250e-12,  c32: 500e-12,

        ra_lead_drive: R_VOLUME * (1.0 - 0.6),
        rc_lead_drive: R_VOLUME * 0.6,

        cap_z_state: vecf!(),
        lead: true,
        bright_lead: true,
        triode_model: TriodeModel::Rsd1,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        // --- Sources Topology ---

        mna.stamp_voltage_source_a(V_N020, GND, 0); // input from previous stage (v1a)
        mna.stamp_voltage_source_a(V_N003, GND, 1);
        mna.stamp_voltage_source_a(V_N010, GND, 2);

        mna.b_linear[NS + 1] = VE;
        mna.b_linear[NS + 2] = VC;

        // --- V1B Stage ---

        mna.stamp_resistor_linear(V_N009, V_N003, self.r8);
        mna.stamp_resistor_linear(V_N027, GND, self.r7);
        mna.stamp_capacitor_a(V_N027, GND, self.c13);

        // --- V1B Output Coupling ---

        // C7 AC-couples the plate N009 to the junction node N001. This blocks DC.
        mna.stamp_capacitor_a(V_N001, V_N009, self.c7);

        // R9 provides the DC path to ground for N001 and everything connected to it.
        // This forces the DC voltage at N001 (and thus the lead grid) to be 0V.
        mna.stamp_resistor_linear(V_N001, GND, self.r9);

        // --- Mixer (Rhythm Path from N001) ---

        mna.stamp_resistor_linear(V_N002, V_N001, self.r10);
        mna.stamp_capacitor_a(V_N002, V_N001, self.c10);

        // --- Lead Path (Input from N001) ---

        mna.stamp_resistor_linear(V_N001, V_N024, self.r21);
        mna.stamp_resistor_linear(V_N024, V_N029, self.ra_lead_drive);
        mna.stamp_resistor_linear(V_N029, GND, self.rc_lead_drive);
        mna.stamp_resistor_linear(V_N029, GND, self.r22);

        // --- V3B Stage ---

        mna.stamp_resistor_linear(V_N017, V_N010, self.r26);
        mna.stamp_resistor_linear(V_N035, GND, self.r23);
        mna.stamp_capacitor_a(V_N035, GND, self.c23);
        mna.stamp_capacitor_a(V_N035, V_N029, self.c22);

        // --- V3B -> V4A Coupling ---

        mna.stamp_capacitor_a(V_N018, V_N017, self.c25);
        mna.stamp_resistor_linear(V_N030, V_N018, self.r25);
        mna.stamp_resistor_linear(V_N030, GND, self.r24);
        mna.stamp_capacitor_a(V_N030, GND, self.c24);

        // --- V4A Stage ---

        mna.stamp_resistor_linear(V_N025, V_N010, self.r27);
        mna.stamp_resistor_linear(V_N034, GND, self.r30);

        if self.bright_lead {
            mna.stamp_resistor_linear(V_N011, GND, self.r29);
            mna.stamp_capacitor_a(V_N034, V_N011, self.c29);
        } else {
            mna.stamp_capacitor_a(V_N034, GND, self.c29);
        }

        // --- V4A -> Mixer Coupling ---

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
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        // mna.stamp_voltage_source_b(1, VE);
        // mna.stamp_voltage_source_b(2, VC);

        mna.stamp_capacitor_b(V_N027, GND,    self.cap_z_state[0]); // c13
        mna.stamp_capacitor_b(V_N001, V_N009, self.cap_z_state[1]); // c7
        mna.stamp_capacitor_b(V_N002, V_N001, self.cap_z_state[2]); // c10
        mna.stamp_capacitor_b(V_N035, GND,    self.cap_z_state[3]); // c23
        mna.stamp_capacitor_b(V_N035, V_N029, self.cap_z_state[4]); // c22
        mna.stamp_capacitor_b(V_N018, V_N017, self.cap_z_state[5]); // c25
        mna.stamp_capacitor_b(V_N030, GND,    self.cap_z_state[6]); // c24

        if self.bright_lead {
            mna.stamp_capacitor_b(V_N034, V_N011, self.cap_z_state[7]); // c29
        } else {
            mna.stamp_capacitor_b(V_N034, GND,    self.cap_z_state[7]); // c29
        }

        mna.stamp_capacitor_b(V_N026, V_N025, self.cap_z_state[8]);  // c30
        mna.stamp_capacitor_b(V_N002, V_N026, self.cap_z_state[9]);  // c31
        mna.stamp_capacitor_b(V_N002, GND,    self.cap_z_state[10]); // c11
        mna.stamp_capacitor_b(V_N002, GND,    self.cap_z_state[11]); // c32

        // V1B parasitic history currents
        mna.stamp_capacitor_b(V_N020, V_N027, self.cap_z_state[12]); // Cgk
        mna.stamp_capacitor_b(V_N009, V_N020, self.cap_z_state[13]); // Cag
        mna.stamp_capacitor_b(V_N009, V_N027, self.cap_z_state[14]); // Cak

        // V3B parasitic history currents
        mna.stamp_capacitor_b(V_N029, V_N035, self.cap_z_state[15]); // Cgk
        mna.stamp_capacitor_b(V_N017, V_N029, self.cap_z_state[16]); // Cag
        mna.stamp_capacitor_b(V_N017, V_N035, self.cap_z_state[17]); // Cak

        // V4A parasitic history currents
        mna.stamp_capacitor_b(V_N030, V_N034, self.cap_z_state[18]); // Cgk
        mna.stamp_capacitor_b(V_N025, V_N030, self.cap_z_state[19]); // Cag
        mna.stamp_capacitor_b(V_N025, V_N034, self.cap_z_state[20]); // Cak
    }

    #[inline(always)]
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode) {
        // Calculate the state of each triode ONCE.
        let vp_v1b = x[V_N009];
        let vg_v1b = x[V_N020];
        let vk_v1b = x[V_N027];
        let ts1b = Triode::calculate(vp_v1b - vk_v1b, vg_v1b - vk_v1b, self.triode_model);

        let vp_v3b = x[V_N017];
        let vg_v3b = x[V_N029];
        let vk_v3b = x[V_N035];
        let ts3b = Triode::calculate(vp_v3b - vk_v3b, vg_v3b - vk_v3b, self.triode_model);

        let vp_v4a = x[V_N025];
        let vg_v4a = x[V_N030];
        let vk_v4a = x[V_N034];
        let ts4a = Triode::calculate(vp_v4a - vk_v4a, vg_v4a - vk_v4a, self.triode_model);

        // --- Stamp V1B ---
        if matches!(mode, StampMode::AB) { // Only stamp A matrix when requested
            mna.stamp_conductance(V_N009, V_N027, ts1b.g_p);
            mna.a.add(V_N009, V_N020, ts1b.g_g); mna.a.sub(V_N009, V_N027, ts1b.g_g);
            mna.a.sub(V_N027, V_N020, ts1b.g_g); mna.a.add(V_N027, V_N027, ts1b.g_g);
            mna.stamp_conductance(V_N020, V_N027, ts1b.g_ig);
        }

        let i_p1b_lin = ts1b.ip
            - ts1b.g_p * (vp_v1b - vk_v1b)
            - ts1b.g_g * (vg_v1b - vk_v1b);
        mna.stamp_current_source(V_N009, V_N027, i_p1b_lin);

        let i_g1b_lin = ts1b.ig - ts1b.g_ig * (vg_v1b - vk_v1b);
        mna.stamp_current_source(V_N020, V_N027, i_g1b_lin);

        // --- Stamp V3B ---
        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N017, V_N035, ts3b.g_p);
            mna.a.add(V_N017, V_N029, ts3b.g_g); mna.a.sub(V_N017, V_N035, ts3b.g_g);
            mna.a.sub(V_N035, V_N029, ts3b.g_g); mna.a.add(V_N035, V_N035, ts3b.g_g);
            mna.stamp_conductance(V_N029, V_N035, ts3b.g_ig);
        }

        let i_p3b_lin = ts3b.ip
            - ts3b.g_p * (vp_v3b - vk_v3b)
            - ts3b.g_g * (vg_v3b - vk_v3b);
        mna.stamp_current_source(V_N017, V_N035, i_p3b_lin);

        let i_g3b_lin = ts3b.ig - ts3b.g_ig * (vg_v3b - vk_v3b);
        mna.stamp_current_source(V_N029, V_N035, i_g3b_lin);

        // --- Stamp V4A ---
        if matches!(mode, StampMode::AB) {
            mna.stamp_conductance(V_N025, V_N034, ts4a.g_p);
            mna.a.add(V_N025, V_N030, ts4a.g_g); mna.a.sub(V_N025, V_N034, ts4a.g_g);
            mna.a.sub(V_N034, V_N030, ts4a.g_g); mna.a.add(V_N034, V_N034, ts4a.g_g);
            mna.stamp_conductance(V_N030, V_N034, ts4a.g_ig);
        }

        let i_p4a_lin = ts4a.ip
            - ts4a.g_p * (vp_v4a - vk_v4a)
            - ts4a.g_g * (vg_v4a - vk_v4a);
        mna.stamp_current_source(V_N025, V_N034, i_p4a_lin);

        let i_g4a_lin = ts4a.ig - ts4a.g_ig * (vg_v4a - vk_v4a);
        mna.stamp_current_source(V_N030, V_N034, i_g4a_lin);
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        mna.update_capacitor_state(mna.x[V_N027], 0.0,           self.c13, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N001], mna.x[V_N009], self.c7,  &mut self.cap_z_state[1]);
        mna.update_capacitor_state(mna.x[V_N002], mna.x[V_N001], self.c10, &mut self.cap_z_state[2]);
        mna.update_capacitor_state(mna.x[V_N035], 0.0,           self.c23, &mut self.cap_z_state[3]);
        mna.update_capacitor_state(mna.x[V_N035], mna.x[V_N029], self.c22, &mut self.cap_z_state[4]);
        mna.update_capacitor_state(mna.x[V_N018], mna.x[V_N017], self.c25, &mut self.cap_z_state[5]);
        mna.update_capacitor_state(mna.x[V_N030], 0.0,           self.c24, &mut self.cap_z_state[6]);
        if self.bright_lead {
            mna.update_capacitor_state(mna.x[V_N034], mna.x[V_N011], self.c29, &mut self.cap_z_state[7]);
        } else {
            mna.update_capacitor_state(mna.x[V_N034], 0.0,           self.c29, &mut self.cap_z_state[7]);
        }
        mna.update_capacitor_state(mna.x[V_N026], mna.x[V_N025], self.c30, &mut self.cap_z_state[8]);
        mna.update_capacitor_state(mna.x[V_N002], mna.x[V_N026], self.c31, &mut self.cap_z_state[9]);
        mna.update_capacitor_state(mna.x[V_N002], 0.0,           self.c11, &mut self.cap_z_state[10]);
        mna.update_capacitor_state(mna.x[V_N002], 0.0,           self.c32, &mut self.cap_z_state[11]);
        
        // V1B parasitic capacitance state updates
        mna.update_capacitor_state(mna.x[V_N020], mna.x[V_N027], Triode::CGK, &mut self.cap_z_state[12]);
        mna.update_capacitor_state(mna.x[V_N009], mna.x[V_N020], Triode::CAG, &mut self.cap_z_state[13]);
        mna.update_capacitor_state(mna.x[V_N009], mna.x[V_N027], Triode::CAK, &mut self.cap_z_state[14]);
        // V3B parasitic capacitance state updates
        mna.update_capacitor_state(mna.x[V_N029], mna.x[V_N035], Triode::CGK, &mut self.cap_z_state[15]);
        mna.update_capacitor_state(mna.x[V_N017], mna.x[V_N029], Triode::CAG, &mut self.cap_z_state[16]);
        mna.update_capacitor_state(mna.x[V_N017], mna.x[V_N035], Triode::CAK, &mut self.cap_z_state[17]);
        // V4A parasitic capacitance state updates
        mna.update_capacitor_state(mna.x[V_N030], mna.x[V_N034], Triode::CGK, &mut self.cap_z_state[18]);
        mna.update_capacitor_state(mna.x[V_N025], mna.x[V_N030], Triode::CAG, &mut self.cap_z_state[19]);
        mna.update_capacitor_state(mna.x[V_N025], mna.x[V_N034], Triode::CAK, &mut self.cap_z_state[20]);

        mna.x[V_N002]
    }
}
