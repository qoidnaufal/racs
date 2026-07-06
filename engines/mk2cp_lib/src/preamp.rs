use math::matrix::Matrix;
use mna::circuit::*;
use mna::state::NonLinearState;
use mna::components::triode::*;
use mna::components::linear::*;

mna::build_nodes!(
    N003,
    N004,
    N005,
    N006,
    N007,
    N008,
    N009,
    N010, // ve
    N011,

    N016,
    N017,
    N018,
    N022,
    N026,
    N027, // vc
    N028,
    N029,

    N033,
    N034,
    N035,
    N036,
    N040,
    N043, // preamp output

    N000, // guitar signal in
    N001,
    N002,
    N013,
    N014, // output of stage 1
    N015,

    N019,
    N020,
    N021,
    N023,
    N024,
    N025,

    N030, // output of stage 2
    N031,
    N032,
    N037,
    N038,
    N039,
);

// mod nodes {
//     pub(super) const N003: usize = 0;
//     pub(super) const N004: usize = 1;
//     pub(super) const N005: usize = 2;
//     pub(super) const N006: usize = 3;
//     pub(super) const N007: usize = 4;
//     pub(super) const N008: usize = 5;
//     pub(super) const N009: usize = 6;
//     pub(super) const N010: usize = 7; // ve
//     pub(super) const N011: usize = 8;

//     pub(super) const N016: usize = 9;
//     pub(super) const N017: usize = 10;
//     pub(super) const N018: usize = 11;
//     pub(super) const N022: usize = 12;
//     pub(super) const N026: usize = 13;
//     pub(super) const N027: usize = 14; // vc
//     pub(super) const N028: usize = 15;
//     pub(super) const N029: usize = 16;

//     pub(super) const N033: usize = 17;
//     pub(super) const N034: usize = 18;
//     pub(super) const N035: usize = 19;
//     pub(super) const N036: usize = 20;
//     pub(super) const N040: usize = 21;
//     pub(super) const N043: usize = 22;

//     pub(super) const N000: usize = 23;
//     pub(super) const N001: usize = 24;
//     pub(super) const N002: usize = 25;
//     pub(super) const N013: usize = 26;
//     pub(super) const N014: usize = 27;
//     pub(super) const N015: usize = 28;

//     pub(super) const N019: usize = 29;
//     pub(super) const N020: usize = 30;
//     pub(super) const N021: usize = 31;
//     pub(super) const N023: usize = 32;
//     pub(super) const N024: usize = 33;
//     pub(super) const N025: usize = 34;

//     pub(super) const N030: usize = 35;
//     pub(super) const N031: usize = 36;
//     pub(super) const N032: usize = 37;
//     pub(super) const N037: usize = 38;
//     pub(super) const N038: usize = 39;
//     pub(super) const N039: usize = 40;
// }

// use nodes::*;

const SWITCHES: usize = 8;
const NODES: usize = 41 + SWITCHES;
const VS: usize = 3;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

pub struct Preamp {
    capacitors: Box<Capacitors>,

    pub vol: Potentiometer,
    pub treble: Potentiometer,
    pub bass: VariResistor,
    pub mid: VariResistor,
    pub lead_drive: Potentiometer,
    pub lead_master: VariResistor,
    pub master: VariResistor,

    pub bass_shift: bool,
    pub treble_shift: bool,
    pub bright: bool,
    pub lead: bool,
    pub bright_lead: bool,
    pub deep: bool,

    pub v1a: TriodeModel,
    pub v1b: TriodeModel,
    pub v3b: TriodeModel,
    pub v4a: TriodeModel,
    pub v2a: TriodeModel,
    pub v2b: TriodeModel,

    triode_params: TriodeParams<6>,
}

const R_VOL1: f64 = 1e6;
const R_BASS: f64 = 250e3;
const R_MIDDLE: f64 = 10e3;
const R_TREBLE: f64 = 250e3;
const R_GAIN: f64 = 1e6;
const R_MASTER: f64 = 100e3;
const R_LEAD_MASTER: f64 = 250e3;

impl Preamp {
    fn init(sample_rate: f64) -> Self {
        Self {
            capacitors: Box::new(Capacitors::new(sample_rate)),
            vol: Potentiometer::new(R_VOL1, 0.65),
            bass: VariResistor::new(R_BASS, 0.201),
            mid: VariResistor::new(R_MIDDLE, 0.33),
            treble: Potentiometer::new(R_TREBLE, 0.76),
            lead_drive: Potentiometer::new(R_GAIN, 0.56),
            lead_master: VariResistor::new(R_LEAD_MASTER, 0.5),
            master: VariResistor::new(R_MASTER, 0.8),
            bass_shift: false,
            treble_shift: true,
            bright: true,
            lead: true,
            bright_lead: true,
            deep: true,
            v1a: TriodeModel::Rsd1,
            v1b: TriodeModel::Rsd1,
            v3b: TriodeModel::Rsd1,
            v4a: TriodeModel::Rsd1,
            v2a: TriodeModel::Rsd1,
            v2b: TriodeModel::Rsd1,
            triode_params: TriodeParams::new_x6(
                TriodeModel::Rsd1,
                TriodeModel::Rsd1,
                TriodeModel::Rsd1,
                TriodeModel::Rsd1,
                TriodeModel::Rsd1,
                TriodeModel::Rsd1,
            ),
        }
    }

    /// val between 0-1
    pub fn set_volume1(&mut self, scale: f64) {
        self.vol.update(R_VOL1, scale);
    }

    /// val between 0-1
    pub fn set_treble(&mut self, scale: f64) {
        self.treble.update(R_TREBLE, scale);
    }

    /// val between 0-1
    pub fn set_bass(&mut self, scale: f64) {
        self.bass.update(R_BASS, scale);
    }

    /// val between 0-1
    pub fn set_middle(&mut self, scale: f64) {
        self.mid.update(R_MIDDLE, scale);
    }

    pub fn set_lead_drive(&mut self, val: f64) {
        self.lead_drive.update(R_GAIN, val);
    }

    pub fn set_master(&mut self, val: f64) {
        self.master.update(R_MASTER, val);
    }

    pub fn set_lead_master(&mut self, val: f64) {
        self.lead_master.update(R_LEAD_MASTER, val);
    }

    pub fn bass_shift(&mut self, active: bool) {
        self.bass_shift = active
    }

    pub fn treble_shift(&mut self, active: bool) {
        self.treble_shift = active
    }

    pub fn rhythm_bright(&mut self, active: bool) {
        self.bright = active
    }

    pub fn lead_channel(&mut self, active: bool) {
        self.lead = active;
    }

    pub fn lead_bright(&mut self, active: bool) {
        self.bright_lead = active;
    }

    pub fn deep(&mut self, active: bool) {
        self.deep = active
    }

    pub fn set_v1a(&mut self, model: TriodeModel) {
        self.v1a = model;
        self.triode_params.update(model, 0);
    }

    pub fn set_v1b(&mut self, model: TriodeModel) {
        self.v1b = model;
        self.triode_params.update(model, 1);
    }

    pub fn set_v3b(&mut self, model: TriodeModel) {
        self.v3b = model;
        self.triode_params.update(model, 2);
    }

    pub fn set_v4a(&mut self, model: TriodeModel) {
        self.v4a = model;
        self.triode_params.update(model, 3);
    }

    pub fn set_v2a(&mut self, model: TriodeModel) {
        self.v2a = model;
        self.triode_params.update(model, 4);
    }

    pub fn set_v2b(&mut self, model: TriodeModel) {
        self.v2b = model;
        self.triode_params.update(model, 5);
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn stamp_nl_neon(&self, state: &mut <Self as Mna>::State) {
        let TriodeSimdOutput {
            ig_eq,
            ip_eq,
            g_grid,
            g_plate,
            g_m,
        } = TriodeSimdOutput::calc_simd_6(
            &self.triode_params,
            [state.next_x[N000 as usize], state.next_x[N013 as usize], state.next_x[N019 as usize], state.next_x[N023 as usize], state.next_x[N030 as usize], state.next_x[N037 as usize]],
            [state.next_x[N001 as usize], state.next_x[N014 as usize], state.next_x[N020 as usize], state.next_x[N024 as usize], state.next_x[N031 as usize], state.next_x[N038 as usize]],
            [state.next_x[N002 as usize], state.next_x[N015 as usize], state.next_x[N021 as usize], state.next_x[N025 as usize], state.next_x[N032 as usize], state.next_x[N039 as usize]],
        );
        let nodes = [
            N000, N001, N002,
            N013, N014, N015,
            N019, N020, N021,
            N023, N024, N025,
            N030, N031, N032,
            N037, N038, N039,
        ];
        for i in 0..6 {
            let offset = i * 3;
            let ng = nodes[offset];
            let np = nodes[offset + 1];
            let nk = nodes[offset + 2];
            state.stamp_current_source(ng as usize, nk as usize, ig_eq[i]);
            state.stamp_current_source(np as usize, nk as usize, ip_eq[i]);
            state.stamp_triode_conductance(ng as usize, np as usize, nk as usize, g_grid[i], g_plate[i], g_m[i]);
        }
    }

    #[inline(always)]
    pub fn stamp_nl(&self, state: &mut <Self as Mna>::State) {
        let nodes = [
            N000, N001, N002,
            N013, N014, N015,
            N019, N020, N021,
            N023, N024, N025,
            N030, N031, N032,
            N037, N038, N039,
        ];
        let devices = [&self.v1a, &self.v1b, &self.v3b, &self.v4a, &self.v2a, &self.v2b];
        for i in 0..6 {
            let offset = i * 3;
            let ng = nodes[offset];
            let np = nodes[offset + 1];
            let nk = nodes[offset + 2];

            let output = devices[i].calc(
                state.next_x[ng as usize] - state.next_x[nk as usize],
                state.next_x[np as usize] - state.next_x[nk as usize],
            );

            state.stamp_current_source(ng as usize, nk as usize, output.ig_eq);
            state.stamp_current_source(np as usize, nk as usize, output.ip_eq);
            state.stamp_triode_conductance(ng as usize, np as usize, nk as usize, output.g_grid, output.g_plate, output.g_m);
        }
    }
}

mna::build_capacitors!(
    Capacitors, NonLinearState, NODES, ELEM, LEN, {
        c2: 0.47e-6       => (N002,),
        c3: 15e-6         => (N002, N003), // 15µ or 22µ
        c4: 0.047e-6      => (N004, N009),
        c5: 0.1e-6        => (N004, N008),
        c6: 250e-12       => (N001, N006),
        c7: 750e-12       => (N001, N005),
        c9: 15e-6         => (N015,),      // 15µ or 22µ
        c_bright: 180e-12 => (N011, N013),

        v1a_cag: CAG      => (N001, N000),
        v1a_cak: CAK      => (N001, N002),
        v1a_cgk: CGK      => (N000, N002),

        v1b_cag: CAG      => (N014, N013),
        v1b_cak: CAK      => (N014, N015),
        v1b_cgk: CGK      => (N013, N015),

        c10: 0.047e-6     => (N014, N016),
        c11: 20e-12       => (N016, N030),
        c12: 47e-12       => (N030,),

        c14: 120e-12      => (N021, N019),
        c15: 2.2e-6       => (N021,),
        c17: 0.022e-6     => (N020, N022),
        c18: 1000e-12     => (N023,),
        c19: 1000e-12     => (N027, N024),
        c20: 0.22e-6      => (N025, N026), // lead bright cap
        c21: 0.047e-6     => (N024, N028),
        c22: 250e-12      => (N028, N029),
        c23: 500e-12      => (N029,),

        v3b_cag: CAG      => (N020, N019),
        v3b_cak: CAK      => (N020, N021),
        v3b_cgk: CGK      => (N019, N021),

        v4a_cag: CAG      => (N024, N023),
        v4a_cak: CAK      => (N024, N025),
        v4a_cgk: CGK      => (N023, N025),

        c26: 0.047e-6     => (N031, N033),
        c31: 15e-6        => (N039, N040), // 22e-6 or 15e-6
        c32: 0.47e-6      => (N039,),
        c33: 0.047e-6     => (N038, N043),

        v2a_cag: CAG      => (N031, N030),
        v2a_cak: CAK      => (N031, N032),
        v2a_cgk: CGK      => (N030, N032),

        v2b_cag: CAG      => (N038, N037),
        v2b_cak: CAK      => (N038, N039),
        v2b_cgk: CGK      => (N037, N039),
    }
);

impl Mna for Preamp {
    type State = NonLinearState<NODES, ELEM, LEN>;

    fn new(sample_rate: f64) -> Self {
        Self::init(sample_rate)
    }

    fn stamp_resistors(&self, state: &mut Self::State) {
        state.set_resistors(
            mna::build_resistor!(
                ELEM, NODES, {
                    r1: 1e6   => (N000,),
                    r2: 1.5e3 => (N002,),
                    r3: 15e3  => (N003,),
                    r4: 150e3 => (N010, N001),
                    r5: 100e3 => (N001, N004),
                    r6: 10e6  => (N005, N006),
                    r8: 100e3 => (N010, N014),
                    r9: 1.5e3 => (N015,),

                    r10: 100e3 => (N016,),
                    r11: 3.3e6 => (N016, N030),
                    r12: 680e3 => (N030,),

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

                    r24: 1.5e3 => (N032,),
                    r25: 100e3 => (N027, N031),
                    r26: 47e3  => (N033, N034),
                    r27: 150e3 => (N034, N036),
                    r28: 3.3e3 => (N036, N037), // 2.2k or 3.3k
                    r29: 4.7e3 => (N036,),
                    r30: 47e3  => (N037,),
                    r31: 15e3  => (N040,),      // r_deep -> 68k or 15k
                    r32: 1.5e3 => (N039,),      // v2b cathode -> 1k or 1.5k
                    r33: 120e3 => (N027, N038),
                }
            )
        );
    }

    fn update_sample_rate(&mut self, new: f64, old: f64) {
        self.capacitors.update_sample_rate(new, old);
    }

    #[inline]
    fn stamp_linear(&self, state: &mut Self::State) {
        state.stamp_voltage_source_a_gnd(N000 as usize, 0);
        state.stamp_voltage_source_a_gnd(N010 as usize, 1);
        state.stamp_voltage_source_a_gnd(N027 as usize, 2);

        state.stamp_switch_ideal(N007 as usize, N011 as usize, SWITCHES, 0, self.bright);
        state.stamp_switch_ideal_gnd(N003 as usize, SWITCHES, 1, self.bass_shift);
        state.stamp_switch_ideal(N005 as usize, N006 as usize, SWITCHES, 2, self.treble_shift);
        state.stamp_switch_ideal(N016 as usize, N017 as usize, SWITCHES, 3, self.lead);
        state.stamp_switch_ideal(N029 as usize, N030 as usize, SWITCHES, 4, self.lead);
        state.stamp_switch_ideal_gnd(N035 as usize, SWITCHES, 5, self.lead);
        state.stamp_switch_ideal_gnd(N026 as usize, SWITCHES, 6, self.bright_lead);
        state.stamp_switch_ideal_gnd(N040 as usize, SWITCHES, 7, self.deep);

        state.stamp_potentiometer(N006 as usize, N007 as usize, N008 as usize, &self.treble);
        state.stamp_vari_resistor(N008 as usize, N009 as usize, &self.bass);
        state.stamp_vari_resistor_gnd(N009 as usize, &self.mid);
        state.stamp_potentiometer_gnd(N007 as usize, N013 as usize, &self.vol);
        state.stamp_potentiometer_gnd(N018 as usize, N019 as usize, &self.lead_drive);
        state.stamp_vari_resistor(N034 as usize, N035 as usize, &self.lead_master);
        state.stamp_vari_resistor_gnd(N043 as usize, &self.master);

        self.capacitors.stamp(state);
    }

    #[inline]
    fn stamp_reactive_state(&self, state: &mut Self::State) {
        self.capacitors.stamp_z_state(state);
    }

    fn set_input(&self, state: &mut Self::State, input: f64) {
        state.set_input(0, input);
        state.set_input(1, crate::VE);
        state.set_input(2, crate::VC);
    }

    #[inline]
    fn stamp_non_linear(&self, state: &mut Self::State) {
        #[cfg(target_feature = "neon")]
        self.stamp_nl_neon(state);

        #[cfg(not(target_feature = "neon"))]
        self.stamp_nl(state)
    }

    #[inline]
    fn process(&mut self, state: &mut Self::State) -> f64 {
        state.solve(self, N000 as usize);
        self.capacitors.update_z_state(state);

        state.x[N043 as usize]
    }
}

// pub mod version2 {
//     use math::matrix::Matrix;
//     use mna::state2::*;
//     use mna::components::triode::*;
//     use mna::components::linear::{Potentiometer, VariResistor};

//     use super::nodes::*;

//     pub struct Preamp {
//         capacitors: Box<Capacitors>,

//         pub vol: Potentiometer,
//         pub treble: Potentiometer,
//         pub bass: VariResistor,
//         pub mid: VariResistor,
//         pub lead_drive: Potentiometer,
//         pub lead_master: VariResistor,
//         pub master: VariResistor,

//         pub bass_shift: bool,
//         pub treble_shift: bool,
//         pub bright: bool,
//         pub lead: bool,
//         pub bright_lead: bool,
//         pub deep: bool,

//         pub v1a: TriodeModel,
//         pub v1b: TriodeModel,
//         pub v3b: TriodeModel,
//         pub v4a: TriodeModel,
//         pub v2a: TriodeModel,
//         pub v2b: TriodeModel,

//         triode_params: TriodeParams<6>,
//     }

//     const NUM_NL: usize = 6 * 2;
//     const NODES: usize = 41;
//     const SWITCHES: usize = super::SWITCHES;
//     const EXTRA: usize = SWITCHES + super::VS;

//     mna::build_capacitors2!(
//         Capacitors, NonLinearState2, NODES, EXTRA, SWITCHES, NUM_NL, {
//             c2: 0.47e-6       => (N002,),
//             c3: 15e-6         => (N002, N003), // 15µ or 22µ
//             c4: 0.047e-6      => (N004, N009),
//             c5: 0.1e-6        => (N004, N008),
//             c6: 250e-12       => (N001, N006),
//             c7: 750e-12       => (N001, N005),
//             c9: 15e-6         => (N015,),      // 15µ or 22µ
//             c_bright: 180e-12 => (N011, N013),

//             v1a_cag: CAG      => (N001, N000),
//             v1a_cak: CAK      => (N001, N002),
//             v1a_cgk: CGK      => (N000, N002),

//             v1b_cag: CAG      => (N014, N013),
//             v1b_cak: CAK      => (N014, N015),
//             v1b_cgk: CGK      => (N013, N015),

//             c10: 0.047e-6     => (N014, N016),
//             c11: 20e-12       => (N016, N030),
//             c12: 47e-12       => (N030,),

//             c14: 120e-12      => (N021, N019),
//             c15: 2.2e-6       => (N021,),
//             c17: 0.022e-6     => (N020, N022),
//             c18: 1000e-12     => (N023,),
//             c19: 1000e-12     => (N027, N024),
//             c20: 0.22e-6      => (N025, N026), // lead bright cap
//             c21: 0.047e-6     => (N024, N028),
//             c22: 250e-12      => (N028, N029),
//             c23: 500e-12      => (N029,),

//             v3b_cag: CAG      => (N020, N019),
//             v3b_cak: CAK      => (N020, N021),
//             v3b_cgk: CGK      => (N019, N021),

//             v4a_cag: CAG      => (N024, N023),
//             v4a_cak: CAK      => (N024, N025),
//             v4a_cgk: CGK      => (N023, N025),

//             c26: 0.047e-6     => (N031, N033),
//             c31: 15e-6        => (N039, N040), // 22e-6 or 15e-6
//             c32: 0.47e-6      => (N039,),
//             c33: 0.047e-6     => (N038, N043),

//             v2a_cag: CAG      => (N031, N030),
//             v2a_cak: CAK      => (N031, N032),
//             v2a_cgk: CGK      => (N030, N032),

//             v2b_cag: CAG      => (N038, N037),
//             v2b_cak: CAK      => (N038, N039),
//             v2b_cgk: CGK      => (N037, N039),
//         }
//     );

//     impl Mna2 for Preamp {
//         type State = NonLinearState2<NODES, EXTRA, SWITCHES, NUM_NL>;

//         fn new(sample_rate: f64) -> Self {
//             Self {
//                 capacitors: Box::new(Capacitors::new(sample_rate)),
//                 vol: Potentiometer::new(super::R_VOL1, 0.65),
//                 bass: VariResistor::new(super::R_BASS, 0.201),
//                 mid: VariResistor::new(super::R_MIDDLE, 0.33),
//                 treble: Potentiometer::new(super::R_TREBLE, 0.76),
//                 lead_drive: Potentiometer::new(super::R_GAIN, 0.56),
//                 lead_master: VariResistor::new(super::R_LEAD_MASTER, 0.5),
//                 master: VariResistor::new(super::R_MASTER, 0.8),
//                 bass_shift: false,
//                 treble_shift: true,
//                 bright: true,
//                 lead: true,
//                 bright_lead: true,
//                 deep: true,
//                 v1a: TriodeModel::Rsd1,
//                 v1b: TriodeModel::Rsd1,
//                 v3b: TriodeModel::Rsd1,
//                 v4a: TriodeModel::Rsd1,
//                 v2a: TriodeModel::Rsd1,
//                 v2b: TriodeModel::Rsd1,
//                 triode_params: TriodeParams::new_x6(
//                     TriodeModel::Rsd1,
//                     TriodeModel::Rsd1,
//                     TriodeModel::Rsd1,
//                     TriodeModel::Rsd1,
//                     TriodeModel::Rsd1,
//                     TriodeModel::Rsd1,
//                 ),
//             }
//         }

//         fn update_sample_rate(&mut self, new: f64, old: f64) {
//             self.capacitors.update_sample_rate(new, old);
//         }

//         fn stamp_resistors(&self, state: &mut Self::State) {
//             state.set_resistor_state(
//                 mna::build_resistor!(
//                     NODES, NODES, {
//                         r1: 1e6   => (N000,),
//                         r2: 1.5e3 => (N002,),
//                         r3: 15e3  => (N003,),
//                         r4: 150e3 => (N010, N001),
//                         r5: 100e3 => (N001, N004),
//                         r6: 10e6  => (N005, N006),
//                         r8: 100e3 => (N010, N014),
//                         r9: 1.5e3 => (N015,),

//                         r10: 100e3 => (N016,),
//                         r11: 3.3e6 => (N016, N030),
//                         r12: 680e3 => (N030,),

//                         r13: 680e3 => (N017, N018),
//                         r14: 470e3 => (N019,),
//                         r15: 1.5e3 => (N021,),
//                         r16: 82e3  => (N027, N020),
//                         r17: 270e3 => (N022, N023),
//                         r18: 68e3  => (N023,),
//                         r19: 274e3 => (N027, N024),
//                         r20: 15e3  => (N026,),       // 15e3 / 6.8e3 / (22e3) mark iv
//                         r21: 3.3e3 => (N025,),
//                         r22: 220e3 => (N028, N029),
//                         r23: 100e3 => (N029,),

//                         r24: 1.5e3 => (N032,),
//                         r25: 100e3 => (N027, N031),
//                         r26: 47e3  => (N033, N034),
//                         r27: 150e3 => (N034, N036),
//                         r28: 3.3e3 => (N036, N037), // 2.2k or 3.3k
//                         r29: 4.7e3 => (N036,),
//                         r30: 47e3  => (N037,),
//                         r31: 15e3  => (N040,),      // r_deep -> 68k or 15k
//                         r32: 1.5e3 => (N039,),      // v2b cathode -> 1k or 1.5k
//                         r33: 120e3 => (N027, N038),
//                     }
//                 )
//             );
//         }

//         fn stamp_constant_state(&self, state: &mut Self::State) {
//             state.constant_state_builder()
//                 .stamp_voltage_source_incident(N000, 0)
//                 .stamp_voltage_source_incident(N010, 1)
//                 .stamp_voltage_source_incident(N027, 2)
//                 .set_power_supply(1, crate::VE)
//                 .set_power_supply(2, crate::VC)
//                 .stamp_switch_incident(N007, N011, 0)
//                 .stamp_switch_incident_gnd(N003, 1)
//                 .stamp_switch_incident(N005, N006, 2)
//                 .stamp_switch_incident(N016, N017, 3)
//                 .stamp_switch_incident(N029, N030, 4)
//                 .stamp_switch_incident_gnd(N035, 5)
//                 .stamp_switch_incident_gnd(N026, 6)
//                 .stamp_switch_incident_gnd(N040, 7)
//                 .stamp_non_linear_incident(N000, N001, N002)
//                 .stamp_non_linear_incident(N013, N014, N015)
//                 .stamp_non_linear_incident(N019, N020, N021)
//                 .stamp_non_linear_incident(N023, N024, N025)
//                 .stamp_non_linear_incident(N030, N031, N032)
//                 .stamp_non_linear_incident(N037, N038, N039)
//                 .finish();
//         }

//         fn stamp_linear_state(&self, state: &mut Self::State) {
//             self.capacitors.stamp(state);

//             state.stamp_potentiometer(N006, N007, N008, &self.treble);
//             state.stamp_vari_resistor(N008, N009, &self.bass);
//             state.stamp_vari_resistor_gnd(N009, &self.mid);
//             state.stamp_potentiometer_gnd(N007, N013, &self.vol);
//             state.stamp_potentiometer_gnd(N018, N019, &self.lead_drive);
//             state.stamp_vari_resistor(N034, N035, &self.lead_master);
//             state.stamp_vari_resistor_gnd(N043, &self.master);
//         }

//         fn update_switch_state(&self, state: &mut Self::State) {
//             state.update_switch_state(N007, N011, 0, self.bright);
//             state.update_switch_state_grounded(N003, 1, self.bass_shift);
//             state.update_switch_state(N005, N006, 2, self.treble_shift);
//             state.update_switch_state(N016, N017, 3, self.lead);
//             state.update_switch_state(N029, N030, 4, self.lead);
//             state.update_switch_state_grounded(N035, 5, self.lead);
//             state.update_switch_state_grounded(N026, 6, self.bright_lead);
//             state.update_switch_state_grounded(N040, 7, self.deep);
//         }

//         fn stamp_reactive_state(&self, state: &mut Self::State) {
//             self.capacitors.stamp_z_state(state);
//         }

//         fn stamp_non_linear(&self, state: &mut Self::State) {
//             let TriodeSimdOutput {
//                 ig_eq,
//                 ip_eq,
//                 g_grid,
//                 g_plate,
//                 g_m,
//             } = TriodeSimdOutput::calc_simd_6(
//                 &self.triode_params,
//                 [state.next_x[N000], state.next_x[N013], state.next_x[N019], state.next_x[N023], state.next_x[N030], state.next_x[N037]],
//                 [state.next_x[N001], state.next_x[N014], state.next_x[N020], state.next_x[N024], state.next_x[N031], state.next_x[N038]],
//                 [state.next_x[N002], state.next_x[N015], state.next_x[N021], state.next_x[N025], state.next_x[N032], state.next_x[N039]],
//             );
//             let nodes = [
//                 N000, N001, N002,
//                 N013, N014, N015,
//                 N019, N020, N021,
//                 N023, N024, N025,
//                 N030, N031, N032,
//                 N037, N038, N039,
//             ];
//             for i in 0..6 {
//                 let offset = i * 3;
//                 let ng = nodes[offset];
//                 let np = nodes[offset + 1];
//                 let nk = nodes[offset + 2];
//                 state.stamp_current_source(ng, nk, ig_eq[i]);
//                 state.stamp_current_source(np, nk, ip_eq[i]);
//                 state.stamp_triode_conductance(g_grid[i], g_plate[i], g_m[i], i);
//             }
//         }

//         fn set_input(&self, state: &mut Self::State, input: f64) {
//             state.set_input(0, input);
//         }

//         fn process(&mut self, state: &mut Self::State) -> f64 {
//             state.solve(self);
//             self.capacitors.update_z_state(state);
//             state.get_voltage(N043)
//         }
//     }
// }
