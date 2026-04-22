use components::transistor::*;
use math::vector::VecF;
use math::vecf;
use mna::circuit::*;
use mna::state::*;

const N043: usize = 0;
const N044: usize = 1;
const N045: usize = 2;
const N046: usize = 3;
const N047: usize = 4;
const N048: usize = 5;
const N049: usize = 6;
const N050: usize = 7;
const N051: usize = 8;
const N052: usize = 9;
const N053: usize = 10;
const N054: usize = 11;
const N055: usize = 12;
const N056: usize = 13;
const N057: usize = 14;
const N058: usize = 15;
const N059: usize = 16;
const N060: usize = 17;
const N061: usize = 18;
const N062: usize = 19;
const N063: usize = 20;
const N064: usize = 21;
const N065: usize = 22;
const N066: usize = 23;
const N067: usize = 24;
const N068: usize = 25;

const NODES: usize = 26;
const VS: usize = 2;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

math::create_vec!(CapZState => [f64; 10]);
math::create_vec!(IndZState => [f64; 5]);
mna::tonestack!(PostEq, EqCircuit, NODES, VS);

pub struct EqCircuit {
    pub r228: f64,
    pub r229: f64,
    pub r235: f64,
    pub r236: f64,
    pub r237: f64,
    pub r238: f64,
    pub r263: f64,
    pub r392: f64,
    pub r373: f64,

    pub c51:  f64,
    pub c412: f64,
    pub c41:  f64,
    pub c42:  f64,
    pub c411: f64,

    pub rtop_80: f64, pub rbot_80: f64,
    pub r55: f64, pub l55: f64, pub c55: f64,

    pub rtop_240: f64, pub rbot_240: f64,
    pub r56: f64, pub l56: f64, pub c56: f64,

    pub rtop_750: f64, pub rbot_750: f64,
    pub r57: f64, pub l57: f64, pub c57: f64,

    pub rtop_2200: f64, pub rbot_2200: f64,
    pub r58: f64, pub l58: f64, pub c58: f64,

    pub rtop_6600: f64, pub rbot_6600: f64,
    pub r59: f64, pub l59: f64, pub c59: f64,

    pub cap_z_state: CapZState,
    pub ind_i_state: IndZState,

    pub active: bool,

    pub q1: Transistor,
    pub q2: Transistor,
    pub q3: Transistor,
    pub q4: Transistor,
}

const R_POT: f64 = 50e3;

#[inline(always)]
fn pot_split(val: f64) -> (f64, f64) {
    ((R_POT * (1.0 - val)).max(1e-3), (R_POT * val).max(1e-3))
}

impl EqCircuit {
    pub fn set_band(&mut self, band: usize, val: f64) {
        match band {
            0 => (self.rtop_80,   self.rbot_80)   = pot_split(val),
            1 => (self.rtop_240,  self.rbot_240)  = pot_split(val),
            2 => (self.rtop_750,  self.rbot_750)  = pot_split(val),
            3 => (self.rtop_2200, self.rbot_2200) = pot_split(val),
            4 => (self.rtop_6600, self.rbot_6600) = pot_split(val),
            _ => {}
        }
    }

    pub fn set_eq_bypass(&mut self, engaged: bool) {
        self.r373 = if engaged { 47e3 } else { 1e-3 };
    }
}

impl Circuit<NODES, ELEM, LEN> for EqCircuit {
    const INIT: Self = Self {
        r228: 22e3,   r229: 22.1e3,
        r235: 3.32e3, r236: 3.32e3,
        r237: 3.32e3, r238: 3.32e3,
        r263: 470e3,  r392: 1e6,
        r373: 47e3,

        c51: 0.1e-6, c412: 10e-6,
        c41: 10e-12, c42: 10e-12,
        c411: 0.1e-6,

        rtop_80:   R_POT*0.5, rbot_80:   R_POT*0.5, r55: 470.0, l55: 1.0,   c55: 3.3e-6,
        rtop_240:  R_POT*0.5, rbot_240:  R_POT*0.5, r56: 470.0, l56: 0.39,  c56: 0.47e-6,
        rtop_750:  R_POT*0.5, rbot_750:  R_POT*0.5, r57: 470.0, l57: 0.22,  c57: 0.22e-6,
        rtop_2200: R_POT*0.5, rbot_2200: R_POT*0.5, r58: 1e3,   l58: 0.068, c58: 0.15e-6,
        rtop_6600: R_POT*0.5, rbot_6600: R_POT*0.5, r59: 1e3,   l59: 0.033, c59: 0.033e-6,

        cap_z_state: vecf!(),
        ind_i_state: vecf!(),

        active: true,

        q1: Transistor::PNP,
        q2: Transistor::PNP,
        q3: Transistor::PNP,
        q4: Transistor::NPN,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a(N043, GND, 0);
        mna.stamp_voltage_source_a(N050, GND, 1);

        mna.stamp_switch(N068, GND, self.active);

        mna.stamp_resistor(N050, N051, self.r228);
        mna.stamp_resistor(N051, N044, self.r263);
        mna.stamp_resistor(N044, GND,  self.r392);
        mna.stamp_resistor(N045, N046, self.r235);
        mna.stamp_resistor(N045, GND,  self.r236);
        mna.stamp_resistor(N047, GND,  self.r229);
        mna.stamp_resistor(N048, N052, self.r238);
        mna.stamp_resistor(N052, GND,  self.r237);
        mna.stamp_resistor(N068, GND,  self.r373);

        mna.stamp_capacitor(N043, N044, self.c51);
        mna.stamp_capacitor(N051, GND,  self.c412);
        mna.stamp_capacitor(N049, N052, self.c41);
        mna.stamp_capacitor(N048, N052, self.c42);
        mna.stamp_capacitor(N052, GND,  self.c411);

        // 80 Hz
        mna.stamp_resistor(N046, N053, self.rtop_80);
        mna.stamp_resistor(N053, N068, self.rbot_80);
        mna.stamp_resistor(N053, N054, self.r55);
        mna.stamp_inductor(N054, N055, self.l55);
        mna.stamp_capacitor(N055, N068, self.c55);
        // 240 Hz
        mna.stamp_resistor(N046, N056, self.rtop_240);
        mna.stamp_resistor(N056, N068, self.rbot_240);
        mna.stamp_resistor(N056, N057, self.r56);
        mna.stamp_inductor(N057, N058, self.l56);
        mna.stamp_capacitor(N058, N068, self.c56);
        // 750 Hz
        mna.stamp_resistor(N046, N059, self.rtop_750);
        mna.stamp_resistor(N059, N068, self.rbot_750);
        mna.stamp_resistor(N059, N060, self.r57);
        mna.stamp_inductor(N060, N061, self.l57);
        mna.stamp_capacitor(N061, N068, self.c57);
        // 2200 Hz
        mna.stamp_resistor(N046, N062, self.rtop_2200);
        mna.stamp_resistor(N062, N068, self.rbot_2200);
        mna.stamp_resistor(N062, N063, self.r58);
        mna.stamp_inductor(N063, N064, self.l58);
        mna.stamp_capacitor(N064, N068, self.c58);
        // 6600 Hz
        mna.stamp_resistor(N046, N065, self.rtop_6600);
        mna.stamp_resistor(N065, N068, self.rbot_6600);
        mna.stamp_resistor(N065, N066, self.r59);
        mna.stamp_inductor(N066, N067, self.l59);
        mna.stamp_capacitor(N067, N068, self.c59);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);
        mna.stamp_voltage_source_b(1, 24.0);

        mna.stamp_capacitor_z_state(N043, N044, self.cap_z_state[0]);
        mna.stamp_capacitor_z_state(N051, GND,  self.cap_z_state[1]);
        mna.stamp_capacitor_z_state(N049, N052, self.cap_z_state[2]);
        mna.stamp_capacitor_z_state(N048, N052, self.cap_z_state[3]);
        mna.stamp_capacitor_z_state(N052, GND,  self.cap_z_state[4]);
        mna.stamp_capacitor_z_state(N055, N068, self.cap_z_state[5]);
        mna.stamp_capacitor_z_state(N058, N068, self.cap_z_state[6]);
        mna.stamp_capacitor_z_state(N061, N068, self.cap_z_state[7]);
        mna.stamp_capacitor_z_state(N064, N068, self.cap_z_state[8]);
        mna.stamp_capacitor_z_state(N067, N068, self.cap_z_state[9]);

        mna.stamp_inductor_z_state(N054, N055, self.ind_i_state[0]);
        mna.stamp_inductor_z_state(N057, N058, self.ind_i_state[1]);
        mna.stamp_inductor_z_state(N060, N061, self.ind_i_state[2]);
        mna.stamp_inductor_z_state(N063, N064, self.ind_i_state[3]);
        mna.stamp_inductor_z_state(N066, N067, self.ind_i_state[4]);
    }

    #[inline(always)]
    fn stamp_non_linear(
        &self,
        x:    &VecF<ELEM>,
        mna:  &mut MnaState<NODES, ELEM, LEN>,
        mode: StampMode,
    ) {
        {
            let vbe = x[N044] - x[N045];
            let vce = x[N051] - x[N045];
            let ts  = self.q1.calc(vbe, vce);
            mna.stamp_current_source(N051, N045, ts.ic - ts.g_m * vbe - ts.g_o * vce);
            mna.stamp_current_source(N044, N045, ts.ib - ts.g_pi * vbe);
            if matches!(mode, StampMode::AB) {
                mna.stamp_conductance(N051, N045, ts.g_o);
                mna.stamp_conductance(N044, N045, ts.g_pi);
                mna.stamp_transconductance(N051, N044, N045, ts.g_m);
            }
        }
        {
            let vbe = x[N046] - x[N047];
            let vce = x[N051] - x[N047];
            let ts  = self.q2.calc(vbe, vce);
            mna.stamp_current_source(N051, N047, ts.ic - ts.g_m * vbe - ts.g_o * vce);
            mna.stamp_current_source(N046, N047, ts.ib - ts.g_pi * vbe);
            if matches!(mode, StampMode::AB) {
                mna.stamp_conductance(N051, N047, ts.g_o);
                mna.stamp_conductance(N046, N047, ts.g_pi);
                mna.stamp_transconductance(N051, N046, N047, ts.g_m);
            }
        }
        {
            let vbe = x[N047] - x[N048];
            let vce = x[N049] - x[N048];
            let ts  = self.q3.calc(vbe, vce);
            mna.stamp_current_source(N049, N048, ts.ic - ts.g_m * vbe - ts.g_o * vce);
            mna.stamp_current_source(N047, N048, ts.ib - ts.g_pi * vbe);
            if matches!(mode, StampMode::AB) {
                mna.stamp_conductance(N049, N048, ts.g_o);
                mna.stamp_conductance(N047, N048, ts.g_pi);
                mna.stamp_transconductance(N049, N047, N048, ts.g_m);
            }
        }
        {
            let veb = x[N050] - x[N049];
            let vec = x[N050] - x[N052];
            let ts  = self.q4.calc(veb, vec);
            mna.stamp_current_source(N050, N052, ts.ic - ts.g_m * veb - ts.g_o * vec);
            mna.stamp_current_source(N050, N049, ts.ib - ts.g_pi * veb);
            if matches!(mode, StampMode::AB) {
                mna.stamp_conductance(N050, N052, ts.g_o);
                mna.stamp_conductance(N050, N049, ts.g_pi);
                mna.stamp_transconductance(N050, N050, N049, ts.g_m);
            }
        }
    }

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NODES, ELEM, LEN>, v_in: f64) -> f64 {
        mna.solve(self, v_in);

        mna.update_capacitor_z_state(mna.x[N043], mna.x[N044], self.c51,  &mut self.cap_z_state[0]);
        mna.update_capacitor_z_state(mna.x[N051], 0.0,         self.c412, &mut self.cap_z_state[1]);
        mna.update_capacitor_z_state(mna.x[N049], mna.x[N052], self.c41,  &mut self.cap_z_state[2]);
        mna.update_capacitor_z_state(mna.x[N048], mna.x[N052], self.c42,  &mut self.cap_z_state[3]);
        mna.update_capacitor_z_state(mna.x[N052], 0.0,         self.c411, &mut self.cap_z_state[4]);
        mna.update_capacitor_z_state(mna.x[N055], mna.x[N068], self.c55,  &mut self.cap_z_state[5]);
        mna.update_capacitor_z_state(mna.x[N058], mna.x[N068], self.c56,  &mut self.cap_z_state[6]);
        mna.update_capacitor_z_state(mna.x[N061], mna.x[N068], self.c57,  &mut self.cap_z_state[7]);
        mna.update_capacitor_z_state(mna.x[N064], mna.x[N068], self.c58,  &mut self.cap_z_state[8]);
        mna.update_capacitor_z_state(mna.x[N067], mna.x[N068], self.c59,  &mut self.cap_z_state[9]);

        mna.update_inductor_z_state(mna.x[N054], mna.x[N055], self.l55, &mut self.ind_i_state[0]);
        mna.update_inductor_z_state(mna.x[N057], mna.x[N058], self.l56, &mut self.ind_i_state[1]);
        mna.update_inductor_z_state(mna.x[N060], mna.x[N061], self.l57, &mut self.ind_i_state[2]);
        mna.update_inductor_z_state(mna.x[N063], mna.x[N064], self.l58, &mut self.ind_i_state[3]);
        mna.update_inductor_z_state(mna.x[N066], mna.x[N067], self.l59, &mut self.ind_i_state[4]);

        mna.x[N052]
    }
}
