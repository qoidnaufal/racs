use math::vector::VecF;
use math::vecf;
use mna::block::*;
use mna::state::*;

const V_N001: usize = 0;
const V_N002: usize = 1;

const NS: usize = 2;
const VS: usize = 1;
const M: usize = NS + VS;
const LEN: usize = M * M;

math::create_vec!(VecF2 => [f64; 2]);
mna::sub_circuit!(RhythmChannel, Rhythm, 2, 1);

pub struct Rhythm {
    pub r10: f64,
    pub r11: f64,
    pub c10: f64,
    pub c11: f64,

    pub cap_z_state: VecF2,
}

impl Block<NS, VS, M, LEN> for Rhythm {
    const NEED_OVERSAMPLING: bool = false;

    const INIT: Self = Self {
        r10: 3.3e6,
        r11: 680e3,
        c10: 10e-12,
        c11: 47e-12,
        cap_z_state: vecf!(),
    };

    #[inline(always)]
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>) {
        mna.stamp_voltage_source_a(V_N001, GND, 0);

        mna.stamp_resistor_linear(V_N001, V_N002, self.r10);
        mna.stamp_resistor_linear(V_N002, GND, self.r11);

        mna.stamp_capacitor_a(V_N001, V_N002, self.c10);
        mna.stamp_capacitor_a(V_N002, GND, self.c11);
    }

    #[inline(always)]
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) {
        mna.stamp_voltage_source_b(0, v_in);

        mna.stamp_capacitor_b(V_N001, V_N002, self.cap_z_state[0]);
        mna.stamp_capacitor_b(V_N002, GND,    self.cap_z_state[1]);
    }

    #[inline(always)]
    fn stamp_non_linear(&self, _x: &VecF<M>, _mna: &mut MnaState<NS, VS, M, LEN>, _mode: StampMode) {}

    #[inline(always)]
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64 {
        mna.solve_linear(self, v_in);
        mna.update_capacitor_state(mna.x[V_N001], mna.x[V_N002], self.c10, &mut self.cap_z_state[0]);
        mna.update_capacitor_state(mna.x[V_N002], 0.0,           self.c10, &mut self.cap_z_state[1]);
        mna.x[V_N002]
    }
}
