use math::{vecf, create_vec, vector::VecF};
use mna::{circuit::*, state::*, tonestack};
use components::triode::*;
use components::pentode::*;

// use crate::{VA, VB, VC3, VE3};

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
const N015: usize = 15;

const N016: usize = 16;
const N017: usize = 17;
const N018: usize = 18;
const N019: usize = 19;
const N020: usize = 20;
const N021: usize = 21;
const N022: usize = 22;
const N023: usize = 23;
const N024: usize = 24;
const N025: usize = 25;
const N026: usize = 26;
const N027: usize = 27;
const N028: usize = 28;
const N029: usize = 29;
const N030: usize = 30;
const N031: usize = 31;
const N032: usize = 32;

const NODES: usize = 33;
const VS: usize = 5;
const ELEM: usize = NODES + VS;
const LEN: usize = ELEM * ELEM;

create_vec!(CapZState => [f64; 8]);
create_vec!(TriodeZState => [f64; 6]);
create_vec!(PentodeZState => [f64; 12]);
tonestack!(PowerAmpStage, PowerAmp, NODES, VS);

pub struct PowerAmp {
    // --- triode sections ---

    pub r100: f64,
    pub r101: f64,
    pub r102: f64,
    pub r103: f64,
    pub r104: f64,
    pub r105: f64,
    pub r106: f64,
    pub r107: f64,
    pub r108: f64,
    pub r109: f64,
    pub r110: f64,
    pub r111: f64,
    pub r112: f64,
    pub r113: f64,

    pub c101: f64,
    pub c104: f64,
    pub c106: f64,
    pub c107: f64,
    pub c108: f64,
    pub c110: f64,
    pub c111: f64,

    pub cap_z_state: CapZState,
    pub triode_z_state: TriodeZState,

    // --- pressence control ---

    pub r_pressence: f64,
    pub c_pressence: f64,

    // --- pentode sections ---

    pub r114: f64,
    pub r115: f64,
    pub r116: f64,
    pub r117: f64,
    pub r118: f64,
    pub r119: f64,
    pub r120: f64,
    pub r121: f64,
    pub r122: f64,
    pub r123: f64,

    pub pentode_z_state: PentodeZState,

    pub r_out: f64,

    // --- tubes ---
    pub v5a: TriodeModel,
    pub v5b: TriodeModel,
    pub v6: PentodeModel,
    pub v7: PentodeModel,
    pub v8: PentodeModel,
    pub v9: PentodeModel,
}

impl PowerAmp {
    pub fn set_pressence(&mut self, val: f64) {
        self.r_pressence = R_PRESSENCE * val;
    }
}

const R_PRESSENCE: f64 = 250e3;

impl Circuit<NODES, ELEM, LEN> for PowerAmp {
    const INIT: Self = Self {
        r100: 100e3,
        r101: 22e3,
        r102: 100e3,
        r103: 470.0,
        r104: 150e3,
        r105: 22e3,
        r106: 3.3e3,
        r107: 56e3,
        r108: 3.3e3,
        r109: 1.5e3,
        r110: 82e3,
        r111: 91e3,
        r112: 220e3,
        r113: 220e3,
        c101: 0.1e-6,
        c104: 0.1e-6,
        c106: 500e-12,
        c107: 0.0047e-6,
        c108: 0.047e-6,
        c110: 0.1e-6,
        c111: 0.1e-6,
        cap_z_state: vecf!(),
        triode_z_state: vecf!(),
        r_pressence: R_PRESSENCE * 0.5,
        c_pressence: 0.1e-6,
        r114: 220e3,
        r115: 2.2e6,
        r116: 2.7e3,
        r117: 2.2e3,
        r118: 2.2e3,
        r119: 470.0,
        r120: 470.0,
        r121: 2.2e6,
        r122: 220e3,
        r123: 2.7e3,
        pentode_z_state: vecf!(),
        r_out: 8.0,
        v5a: TriodeModel::Rsd1,
        v5b: TriodeModel::Rsd1,
        v6: PentodeModel::GC6L6,
        v7: PentodeModel::GC6L6,
        v8: PentodeModel::EL34,
        v9: PentodeModel::EL34,
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NODES, ELEM, LEN>) {
        mna.stamp_voltage_source_a_gnd(N000, 0);
        mna.stamp_voltage_source_a_gnd(N002, 1);
        mna.stamp_voltage_source_a_gnd(N003, 2);
        mna.stamp_voltage_source_a_gnd(N012, 3);
        mna.stamp_voltage_source_a_gnd(N013, 4);

        mna.stamp_resistor_gnd(N000, self.r100);
        mna.stamp_resistor(N001, N017, self.r101);
        mna.stamp_resistor(N017, N006, self.r102);
        mna.stamp_resistor(N006, N020, self.r103);
        mna.stamp_resistor(N006, N019, self.r104);
        mna.stamp_resistor(N006, N007, self.r105);
        mna.stamp_resistor(N010, N008, self.r106);
        mna.stamp_resistor(N008, N007, self.r107);
        mna.stamp_resistor(N007, N009, self.r108);
        mna.stamp_resistor_gnd(N009, self.r109);
        mna.stamp_resistor(N002, N016, self.r110);
        mna.stamp_resistor(N002, N018, self.r111);
        mna.stamp_resistor(N003, N004, self.r112);
        mna.stamp_resistor(N003, N005, self.r113);

        mna.stamp_capacitor(N001, N017, self.c101);
        mna.stamp_capacitor(N019, N007, self.c104);
        mna.stamp_capacitor(N010, N008, self.c106);
        mna.stamp_capacitor(N008, N007, self.c107);
        mna.stamp_capacitor(N007, N009, self.c108);
        mna.stamp_capacitor(N016, N004, self.c110);
        mna.stamp_capacitor(N018, N005, self.c111);

        mna.stamp_resistor(N014, N015, self.r_out);
        mna.stamp_resistor(N010, N011, self.r_pressence);
        mna.stamp_capacitor(N011, N014, self.c_pressence);

        mna.stamp_resistor(N004, N027, self.r114);
        mna.stamp_resistor(N027, N029, self.r115);
        mna.stamp_resistor(N028, N021, self.r116);

        mna.stamp_resistor(N004, N022, self.r117);
        mna.stamp_resistor(N005, N025, self.r118);
        mna.stamp_resistor(N012, N023, self.r119);
        mna.stamp_resistor(N012, N026, self.r120);

        mna.stamp_resistor(N030, N032, self.r121);
        mna.stamp_resistor(N005, N030, self.r122);
        mna.stamp_resistor(N031, N024, self.r123);

        mna.stamp_capacitor(N016, N017, CAG);
        mna.stamp_capacitor(N016, N020, CAK);
        mna.stamp_capacitor(N017, N020, CGK);

        mna.stamp_capacitor(N018, N019, CAG);
        mna.stamp_capacitor(N018, N020, CAK);
        mna.stamp_capacitor(N019, N020, CGK);

        mna.stamp_capacitor(N021, N027, CAG_PENTODE);
        mna.stamp_capacitor(N021, N023, CAG_PENTODE);
        mna.stamp_capacitor_gnd(N021, CAK_PENTODE);
        mna.stamp_capacitor_gnd(N022, CGK_PENTODE);
        mna.stamp_capacitor_gnd(N023, CGK_PENTODE);

        mna.stamp_capacitor(N024, N025, CAG_PENTODE);
        mna.stamp_capacitor(N024, N026, CAG_PENTODE);
        mna.stamp_capacitor_gnd(N024, CAK_PENTODE);
        mna.stamp_capacitor_gnd(N025, CGK_PENTODE);
        mna.stamp_capacitor_gnd(N026, CGK_PENTODE);

        mna.stamp_capacitor(N021, N027, CAG_PENTODE);
        mna.stamp_capacitor(N021, N028, CAG_PENTODE);
        mna.stamp_capacitor(N021, N029, CAK_PENTODE);
        mna.stamp_capacitor(N027, N029, CGK_PENTODE);
        mna.stamp_capacitor(N028, N029, CGK_PENTODE);

        mna.stamp_capacitor(N024, N030, CAG_PENTODE);
        mna.stamp_capacitor(N024, N031, CAG_PENTODE);
        mna.stamp_capacitor(N024, N032, CAK_PENTODE);
        mna.stamp_capacitor(N030, N032, CGK_PENTODE);
        mna.stamp_capacitor(N031, N032, CGK_PENTODE);
    }

    fn stamp_dynamic(&self, _mna: &mut MnaState<NODES, ELEM, LEN>, _v_in: f64) {
        todo!()
    }

    fn stamp_non_linear_b(&self, _x: &VecF<ELEM>, _mna: &mut MnaState<NODES, ELEM, LEN>) {
        todo!()
    }

    fn stamp_non_linear_ab(&self, _x: &VecF<ELEM>, _mna: &mut MnaState<NODES, ELEM, LEN>) {
        todo!()
    }

    fn stamp_non_linear_with_lu(&self, _x: &VecF<ELEM>, _mna: &mut MnaState<NODES, ELEM, LEN>) {
        todo!()
    }

    fn process(&mut self, _mna: &mut MnaState<NODES, ELEM, LEN>, _v_in: f64) -> f64 {
        todo!()
    }
}
