use math::heap::matrix::HeapMatrix;
use math::heap::woodbury::HeapWoodbury;
use math::stack::matrix::Matrix;
use math::vector::VecF;

use crate::components::linear::{Potentiometer3, Potentiometer2};

#[cfg(feature = "stats")]
use crate::stats::Stats;

#[derive(Debug)]
pub struct NonLinearState2<
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> {
    pub constant_state: HeapMatrix<ELEM>,

    pub a: HeapWoodbury<ELEM, NUM_NL>,
    pub(crate) x: VecF<ELEM>,
    pub b: VecF<ELEM>,
    pub b_nl: VecF<ELEM>,

    pub(crate) prev_x: VecF<ELEM>,
    pub next_x: VecF<ELEM>,

    pub(crate) is_dirty: bool,
    pub(crate) nl_offset: usize,

    #[cfg(feature = "stats")]
    pub stats: Stats
}

// ================================================================
// State
// ================================================================

impl<
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL> {
    pub fn init() -> Self {
        Self {
            constant_state: HeapMatrix::zero(),
            a: HeapWoodbury::new(),
            x: VecF::zero(),
            b: VecF::zero(),
            b_nl: VecF::zero(),
            prev_x: VecF::zero(),
            next_x: VecF::zero(),
            is_dirty: true,
            nl_offset: 0,

            #[cfg(feature = "stats")]
            stats: Stats::DEFAULT,
        }
    }

    pub fn rhs(&mut self) -> &mut VecF<ELEM> {
        &mut self.b
    }

    pub(crate) fn reset(&mut self) {
        self.x.reset();
    }

    pub fn set_resistor_state<const LEN: usize>(&mut self, resistors: Matrix<LEN, ELEM>) {
        self.constant_state.copy_from_slice(resistors.as_slice());
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn clean_dirty_state_if_necessary<T>(&mut self, model: &T) -> bool
    where
        T: super::MnaCircuit<State = Self> {
        if self.is_dirty {
            self.a.a_inv.matrix.copy_data(&self.constant_state);
            model.stamp_potentiometers(self);
            model.update_switches(self);
            if !self.a.initialize() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed1();
                return false;
            }
            self.is_dirty = false;
        }
        true
    }

    #[inline]
    pub(crate) fn iter_start(&mut self) {
        self.b_nl = self.b;
        self.nl_offset = 0;
    }

    #[inline]
    pub fn interpolate_unknowns(&mut self) {
        self.x.scalar_mul_sub_into(2.0, &self.prev_x, &mut self.next_x);
        self.prev_x = self.x;
    }

    #[inline]
    pub fn get_voltage(&self, node: usize) -> f64 {
        self.x[node]
    }
}

// ================================================================
// Stamp lhs
// ================================================================

impl<
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL> {
    pub fn set_voltage_source(&mut self, node: usize, v_idx: usize) {
        let idx = NODES + SWITCHES + v_idx;
        self.a[node * ELEM + idx] += 1.0;
        self.a[idx * ELEM + node] += 1.0;
    }

    pub fn update_switch(
        &mut self,
        n_1: usize,
        n_2: usize,
        idx: usize,
        closed: bool
    ) {
        let p = closed as u8 as f64;
        let idx = NODES + idx;
        let row = idx * ELEM;

        self.a[n_1 * ELEM + idx] = 1.0;
        self.a[n_2 * ELEM + idx] = -1.0;

        self.a[row + n_1] = p;
        self.a[row + n_2] = -p;
        self.a[row + idx] = 1.0 - p;
    }

    pub fn update_switch_gnd(
        &mut self,
        n_s: usize,
        idx: usize,
        closed: bool
    ) {
        let p = closed as u8 as f64;
        let idx = NODES + idx;
        let row = idx * ELEM;

        self.a[n_s * ELEM + idx] = 1.0;
        self.a[row + n_s] = p;
        self.a[row + idx] = 1.0 - p;
    }

    pub fn update_switch_sp2t(
        &mut self,
        n_1: usize,
        n_2: usize,
        n_3: usize,
        idx: usize,
        closed2: bool,
    ) {
        let idx = NODES + idx;
        let row = idx * ELEM;

        let p2 = closed2 as u8 as f64;
        let p3 = 1.0 - p2;

        self.a[n_1 * ELEM + idx] = 1.0;
        self.a[n_2 * ELEM + idx] = -p2;
        self.a[n_3 * ELEM + idx] = -p3;

        self.a[row + n_1] = 1.0;
        self.a[row + n_2] = -p2;
        self.a[row + n_3] = -p3;
    }

    pub fn update_switch_sp3t(
        &mut self,
        n_1: usize,
        n_2: usize,
        n_3: usize,
        n_4: usize,
        idx: usize,
        closed2: bool,
        closed3: bool,
    ) {
        debug_assert!(!(closed2 & closed3), "Pole 2 & pole 3 can't be connected at the same time");
        let idx = NODES + idx;
        let row = idx * ELEM;

        let p2 = closed2 as u8 as f64;
        let p3 = closed3 as u8 as f64;
        let p4 = 1.0 - (closed2 | closed3) as u8 as f64;

        self.a[n_1 * ELEM + idx] = 1.0;
        self.a[n_2 * ELEM + idx] = -p2;
        self.a[n_3 * ELEM + idx] = -p3;
        self.a[n_4 * ELEM + idx] = -p4;

        self.a[row + n_1] = 1.0;
        self.a[row + n_2] = -p2;
        self.a[row + n_3] = -p3;
        self.a[row + n_4] = -p4;
    }

    pub fn stamp_potentiometer3(
        &mut self,
        n_top: usize,
        n_mid: usize,
        n_bot: usize,
        pot: &Potentiometer3,
    ) {
        let n_top_offset = n_top * ELEM;
        let n_mid_offset = n_mid * ELEM;
        let n_bot_offset = n_bot * ELEM;

        self.a[n_top_offset + n_top] += pot.g_top;
        self.a[n_top_offset + n_mid] -= pot.g_top;
        self.a[n_mid_offset + n_top] -= pot.g_top;
        self.a[n_mid_offset + n_mid] += pot.g_top;

        self.a[n_mid_offset + n_mid] += pot.g_bot;
        self.a[n_mid_offset + n_bot] -= pot.g_bot;
        self.a[n_bot_offset + n_mid] -= pot.g_bot;
        self.a[n_bot_offset + n_bot] += pot.g_bot;
    }

    pub fn stamp_potentiometer3_gnd(
        &mut self,
        n_top: usize,
        n_mid: usize,
        pot: &Potentiometer3,
    ) {
        let n_top_offset = n_top * ELEM;
        let n_mid_offset = n_mid * ELEM;

        self.a[n_top_offset + n_top] += pot.g_top;
        self.a[n_top_offset + n_mid] -= pot.g_top;
        self.a[n_mid_offset + n_top] -= pot.g_top;
        self.a[n_mid_offset + n_mid] += pot.g_top;

        self.a[n_mid_offset + n_mid] += pot.g_bot;
    }

    pub fn stamp_potentiometer2(&mut self, n1: usize, n2: usize, vr: &Potentiometer2) {
        self.a[n1 * ELEM + n1] += vr.g;
        self.a[n1 * ELEM + n2] -= vr.g;
        self.a[n2 * ELEM + n1] -= vr.g;
        self.a[n2 * ELEM + n2] += vr.g;
    }

    pub fn stamp_potentiometer2_gnd(&mut self, node: usize, vr: &Potentiometer2) {
        self.a[node * ELEM + node] += vr.g;
    }
}

// ================================================================
// Stamp NL-jacobian
// ================================================================

impl<
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL> {
    #[inline]
    pub fn stamp_diode_conductance(&mut self, g: f64) {
        self.a.c_inv[(self.nl_offset, 0)] = g.recip();
        self.nl_offset += 1;
    }

    #[inline]
    pub fn stamp_triode_conductance(
        &mut self,
        g_grid: f64,
        g_m: f64,
        g_plate: f64,
        det_inv: f64,
    ) {
        // jacobian:
        //       gk      pk
        //  gk │ g_grid  0       │
        //  pk │ g_m     g_plate │

        let idx_0 = self.nl_offset;
        let idx_1 = self.nl_offset + 1;

        self.a.c_inv[(idx_0, 0)] =  g_plate * det_inv;
        self.a.c_inv[(idx_1, 0)] = -g_m * det_inv;
        self.a.c_inv[(idx_1, 1)] =  g_grid * det_inv;

        self.nl_offset += 2;
    }

    #[inline]
    pub fn stamp_bjt_em_conductance(
        &mut self,
        dib_dvbe: f64,
        dib_dvbc: f64,
        dic_dvbe: f64,
        dic_dvbc: f64,
        det_inv: f64,
    ) {
        // jacobian:
        //       be        bc
        //  be │ dib_dvbe  dib_dvbc │
        //  ce │ dic_dvbe  dic_dvbc │
        // 
        // jacobian inverse:
        //  det_inv * │ dic_dvbc -dib_dvbc │
        //            │-dic_dvbe  dib_dvbe │

        let idx_0 = self.nl_offset;
        let idx_1 = self.nl_offset + 1;

        self.a.c_inv[(idx_0, 0)] =  dic_dvbc * det_inv;
        self.a.c_inv[(idx_0, 1)] = -dib_dvbc * det_inv;
        self.a.c_inv[(idx_1, 0)] = -dic_dvbe * det_inv;
        self.a.c_inv[(idx_1, 1)] =  dib_dvbe * det_inv;

        self.nl_offset += 2;
    }

    #[inline]
    pub fn stamp_bjt_gp_conductance(
        &mut self,
        gpi: f64,
        gmu: f64,
        go: f64,
        gm: f64,
    ) {
        // g_matrix:
        //        nb           nc          ne
        //  nb │  gpi + gmu   -gmu        -gpi           │
        //  nc │ -gmu + gm     go + gmu   -go - gm       │
        //  ne │ -gpi - gm    -go          gpi + go + gm │

        // jacobian:
        //       be     ce    bc
        //  be │ gpi    0     0   │
        //  ce │ gm     go    0   │
        //  bc │ 0      0     gmu │

        let idx_0 = self.nl_offset;
        let idx_1 = self.nl_offset + 1;
        let idx_2 = self.nl_offset + 2;

        // det =  gpi * go * gmu
        // 
        // c00 =  go * gmu  / (gpi * go * gmu)
        // c10 = -gm * gmu  / (gpi * go * gmu)
        // c11 =  gpi * gmu / (gpi * go * gmu)
        // c22 =  gpi * go  / (gpi * go * gmu)

        let gpi_inv = 1.0 / gpi;
        let go_inv = 1.0 / go;
        let gmu_inv = 1.0 / gmu;

        self.a.c_inv[(idx_0, 0)] =  gpi_inv;
        self.a.c_inv[(idx_1, 0)] = -gm * gpi_inv * go_inv;
        self.a.c_inv[(idx_1, 1)] =  go_inv;
        self.a.c_inv[(idx_2, 0)] =  gmu_inv;

        self.nl_offset += 3;
    }

    #[inline]
    pub fn stamp_pentode_conductance(
        &mut self,
        g_grid: f64,
        g_screen: f64,
        g_sg: f64,
        g_plate: f64,
        g_m1: f64,
        g_m2: f64,
    ) {
        // jacobian:
        //       gk       sk         pk
        //  gk │ g_grid   0          0       │
        //  s  │ g_sg     g_screen   0       │
        //  pk │ g_m1     g_m2       g_plate │
        //
        // det = g_grid * g_screen * g_plate

        let g_grid_inv = 1.0 / g_grid;
        let g_screen_inv = 1.0 / g_screen;
        let g_plate_inv = 1.0 / g_plate;

        let g10 = -g_sg * g_grid_inv * g_screen_inv;

        let idx_0 = self.nl_offset;
        let idx_1 = self.nl_offset + 1;
        let idx_2 = self.nl_offset + 2;

        self.a.c_inv[(idx_0, 0)] =  g_grid_inv;
        self.a.c_inv[(idx_1, 0)] =  g10;
        self.a.c_inv[(idx_1, 1)] =  g_screen_inv;
        self.a.c_inv[(idx_2, 0)] =  g_plate_inv * (-g_m1 * g_grid_inv - g_m2 * g10);
        self.a.c_inv[(idx_2, 1)] = -g_m2 * g_screen_inv * g_plate_inv;
        self.a.c_inv[(idx_2, 2)] =  g_plate_inv;

        self.nl_offset += 3;
    }
}

// ================================================================
// Stamp rhs
// ================================================================

impl<
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL> {
    #[inline]
    pub fn stamp_current_source(&mut self, n_1: usize, n_2: usize, i: f64) {
        self.b_nl[n_1] -= i;
        self.b_nl[n_2] += i;
    }

    #[inline]
    pub fn stamp_current_source_gnd(&mut self, node: usize, i: f64) {
        self.b_nl[node] -= i;
    }
}

// ================================================================
// Constant State Builder
// ================================================================

impl<
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL> {
    pub fn constant_state_builder(&mut self) -> ConstantStateBuilder<'_, ELEM, NUM_NL> {
        ConstantStateBuilder {
            a: &mut self.a,
            b: &mut self.b,
            constant_state: &mut self.constant_state,
            c_inv_builder: math::sparse::csr::CSRBuilder::new(),
            num_nl: 0,
            input_offset: NODES + SWITCHES,
            num_vs: NODES + SWITCHES + 1,
        }
    }
}

pub struct ConstantStateBuilder<
    'a,
    const ELEM: usize,
    const NUM_NL: usize,
> {
    a: &'a mut HeapWoodbury<ELEM, NUM_NL>,
    b: &'a mut VecF<ELEM>,
    constant_state: &'a mut HeapMatrix<ELEM>,
    c_inv_builder: math::sparse::csr::CSRBuilder<NUM_NL>,
    num_nl: usize,
    input_offset: usize,
    num_vs: usize,
}

impl<
    const ELEM: usize,
    const NUM_NL: usize,
> ConstantStateBuilder<'_, ELEM, NUM_NL> {
    pub fn set_input_signal(&mut self, node: usize) -> &mut Self {
        self.constant_state[node * ELEM + self.input_offset] = 1.0;
        self.constant_state[self.input_offset * ELEM + node] = 1.0;
        self
    }

    pub fn set_power_supply(&mut self, node: usize, volt: f64) -> &mut Self {
        self.constant_state[node * ELEM + self.num_vs] = 1.0;
        self.constant_state[self.num_vs * ELEM + node] = 1.0;
        self.b[self.num_vs] = volt;
        self.num_vs += 1;
        self
    }

    pub fn stamp_ideal_transformer2_gnd(
        &mut self,
        n1: usize,
        n2: usize,
        n3: usize,
        t: f64,
    ) -> &mut Self {
        self.constant_state[n1 * ELEM + self.num_vs] = -1.0;
        self.constant_state[n2 * ELEM + self.num_vs] =  1.0;
        self.constant_state[n3 * ELEM + self.num_vs] =  t;

        self.constant_state[self.num_vs * ELEM + n1] =  1.0;
        self.constant_state[self.num_vs * ELEM + n2] = -1.0;
        self.constant_state[self.num_vs * ELEM + n3] = -t;

        self.num_vs += 1;
        self
    }

    pub fn stamp_ideal_transformer3_gnd(
        &mut self,
        n1: usize,
        n2: usize,
        nc: usize,
        n3: usize,
        t1: f64,
        t2: f64,
    ) -> &mut Self {
        let vs1 = self.num_vs;
        let vs2 = self.num_vs + 1;

        self.constant_state[n1 * ELEM + vs1] = -1.0;
        self.constant_state[nc * ELEM + vs1] =  1.0;
        self.constant_state[n3 * ELEM + vs1] =  t1;

        self.constant_state[vs1 * ELEM + n1] =  1.0;
        self.constant_state[vs1 * ELEM + nc] = -1.0;
        self.constant_state[vs1 * ELEM + n3] = -t1;

        self.constant_state[nc * ELEM + vs2] = -1.0;
        self.constant_state[n2 * ELEM + vs2] =  1.0;
        self.constant_state[n3 * ELEM + vs2] =  t2;

        self.constant_state[vs2 * ELEM + nc] =  1.0;
        self.constant_state[vs2 * ELEM + n2] = -1.0;
        self.constant_state[vs2 * ELEM + n3] = -t2;

        self.num_vs += 2;
        self
    }

    pub fn stamp_diode_incident(&mut self, n_a: usize, n_c: usize) -> &mut Self {
        let offset = self.num_nl * ELEM;

        self.a.v[offset + n_a] =  1.0;
        self.a.v[offset + n_c] = -1.0;

        self.a.u[n_a * NUM_NL + self.num_nl] =  1.0;
        self.a.u[n_c * NUM_NL + self.num_nl] = -1.0;

        self.c_inv_builder.create_entry(self.num_nl, self.num_nl);
        self.num_nl += 1;

        self
    }

    pub fn stamp_triode_incident(&mut self, n_g: usize, n_p: usize, n_k: usize) -> &mut Self {
        let idx_0 = self.num_nl;
        let idx_1 = self.num_nl + 1;
        let offset_0 = idx_0 * ELEM;
        let offset_1 = idx_1 * ELEM;

        self.a.v[offset_0 + n_g] =  1.0;
        self.a.v[offset_0 + n_k] = -1.0;
        self.a.v[offset_1 + n_p] =  1.0;
        self.a.v[offset_1 + n_k] = -1.0;

        self.a.u[n_g * NUM_NL + idx_0] =  1.0;
        self.a.u[n_k * NUM_NL + idx_0] = -1.0;
        self.a.u[n_p * NUM_NL + idx_1] =  1.0;
        self.a.u[n_k * NUM_NL + idx_1] = -1.0;

        self.c_inv_builder.create_entry(idx_0, idx_0);
        self.c_inv_builder.create_entry(idx_1, idx_0);
        self.c_inv_builder.create_entry(idx_1, idx_1);

        self.num_nl += 2;
        self
    }

    pub fn stamp_triode_incident_gnd(&mut self, n_g: usize, n_p: usize) -> &mut Self {
        let idx_0 = self.num_nl;
        let idx_1 = self.num_nl + 1;
        let offset_0 = idx_0 * ELEM;
        let offset_1 = idx_1 * ELEM;

        self.a.v[offset_0 + n_g] = 1.0;
        self.a.v[offset_1 + n_p] = 1.0;

        self.a.u[n_g * NUM_NL + idx_0] = 1.0;
        self.a.u[n_p * NUM_NL + idx_1] = 1.0;

        self.c_inv_builder.create_entry(idx_0, idx_0);
        self.c_inv_builder.create_entry(idx_1, idx_0);
        self.c_inv_builder.create_entry(idx_1, idx_1);

        self.num_nl += 2;
        self
    }

    pub fn stamp_bjt_em_incident(&mut self, n_b: usize, n_c: usize, n_e: usize) -> &mut Self {
        let idx_0 = self.num_nl;
        let idx_1 = self.num_nl + 1;
        let offset_0 = idx_0 * ELEM;
        let offset_1 = idx_1 * ELEM;

        self.a.v[offset_0 + n_b] =  1.0;
        self.a.v[offset_0 + n_e] = -1.0;
        self.a.v[offset_1 + n_b] =  1.0;
        self.a.v[offset_1 + n_c] = -1.0;

        self.a.u[n_b * NUM_NL + idx_0] =  1.0;
        self.a.u[n_e * NUM_NL + idx_0] = -1.0;
        self.a.u[n_c * NUM_NL + idx_1] =  1.0;
        self.a.u[n_e * NUM_NL + idx_1] = -1.0;

        self.c_inv_builder.create_entry(idx_0, idx_0);
        self.c_inv_builder.create_entry(idx_0, idx_1);
        self.c_inv_builder.create_entry(idx_1, idx_0);
        self.c_inv_builder.create_entry(idx_1, idx_1);

        self.num_nl += 2;
        self
    }

    pub fn stamp_bjt_gp_incident(&mut self, n_b: usize, n_c: usize, n_e: usize) -> &mut Self {
        let idx_0 = self.num_nl;
        let idx_1 = self.num_nl + 1;
        let idx_2 = self.num_nl + 2;
        let offset_0 = idx_0 * ELEM;
        let offset_1 = idx_1 * ELEM;
        let offset_2 = idx_2 * ELEM;

        self.a.v[offset_0 + n_b] =  1.0;
        self.a.v[offset_0 + n_e] = -1.0;
        self.a.v[offset_1 + n_c] =  1.0;
        self.a.v[offset_1 + n_e] = -1.0;
        self.a.v[offset_2 + n_b] =  1.0;
        self.a.v[offset_2 + n_c] = -1.0;

        self.a.u[n_b * NUM_NL + idx_0] =  1.0;
        self.a.u[n_e * NUM_NL + idx_0] = -1.0;
        self.a.u[n_c * NUM_NL + idx_1] =  1.0;
        self.a.u[n_e * NUM_NL + idx_1] = -1.0;
        self.a.u[n_b * NUM_NL + idx_2] =  1.0;
        self.a.u[n_c * NUM_NL + idx_2] = -1.0;

        self.c_inv_builder.create_entry(idx_0, idx_0);
        self.c_inv_builder.create_entry(idx_1, idx_0);
        self.c_inv_builder.create_entry(idx_1, idx_1);
        self.c_inv_builder.create_entry(idx_2, idx_2);

        self.num_nl += 3;
        self
    }

    pub fn stamp_pentode_incident(
        &mut self, 
        n_g: usize, 
        n_s: usize, 
        n_p: usize, 
        n_k: usize
    ) -> &mut Self {
        let offset_0 = self.num_nl * ELEM;
        let offset_1 = (self.num_nl + 1) * ELEM;
        let offset_2 = (self.num_nl + 2) * ELEM;

        self.a.v[offset_0 + n_g] =  1.0;
        self.a.v[offset_0 + n_k] = -1.0;
        self.a.v[offset_1 + n_s] =  1.0;
        self.a.v[offset_1 + n_k] = -1.0;
        self.a.v[offset_2 + n_p] =  1.0;
        self.a.v[offset_2 + n_k] = -1.0;

        let idx_0 = self.num_nl;
        let idx_1 = self.num_nl + 1;
        let idx_2 = self.num_nl + 2;

        self.a.u[n_g * NUM_NL + idx_0] =  1.0;
        self.a.u[n_k * NUM_NL + idx_0] = -1.0;
        self.a.u[n_s * NUM_NL + idx_1] =  1.0;
        self.a.u[n_k * NUM_NL + idx_1] = -1.0;
        self.a.u[n_p * NUM_NL + idx_2] =  1.0;
        self.a.u[n_k * NUM_NL + idx_2] = -1.0;

        self.c_inv_builder.create_entry(self.num_nl, self.num_nl);
        self.c_inv_builder.create_entry(self.num_nl + 1, self.num_nl);
        self.c_inv_builder.create_entry(self.num_nl + 1, self.num_nl + 1);
        self.c_inv_builder.create_entry(self.num_nl + 2, self.num_nl);
        self.c_inv_builder.create_entry(self.num_nl + 2, self.num_nl + 1);
        self.c_inv_builder.create_entry(self.num_nl + 2, self.num_nl + 2);

        self.num_nl += 3;
        self
    }

    /// grounded cathode
    pub fn stamp_pentode_incident_gnd(
        &mut self, 
        n_g: usize, 
        n_s: usize, 
        n_p: usize
    ) -> &mut Self {
        let offset_0 = self.num_nl * ELEM;
        let offset_1 = (self.num_nl + 1) * ELEM;
        let offset_2 = (self.num_nl + 2) * ELEM;

        self.a.v[offset_0 + n_g] = 1.0;
        self.a.v[offset_1 + n_s] = 1.0;
        self.a.v[offset_2 + n_p] = 1.0;

        let idx_0 = self.num_nl;
        let idx_1 = self.num_nl + 1;
        let idx_2 = self.num_nl + 2;

        self.a.u[n_g * NUM_NL + idx_0] = 1.0;
        self.a.u[n_s * NUM_NL + idx_1] = 1.0;
        self.a.u[n_p * NUM_NL + idx_2] = 1.0;

        self.c_inv_builder.create_entry(self.num_nl, self.num_nl);
        self.c_inv_builder.create_entry(self.num_nl + 1, self.num_nl);
        self.c_inv_builder.create_entry(self.num_nl + 1, self.num_nl + 1);
        self.c_inv_builder.create_entry(self.num_nl + 2, self.num_nl);
        self.c_inv_builder.create_entry(self.num_nl + 2, self.num_nl + 1);
        self.c_inv_builder.create_entry(self.num_nl + 2, self.num_nl + 2);

        self.num_nl += 3;
        self
    }

    pub fn finish(self) {
        assert_eq!(self.num_nl, NUM_NL);
        let csr = self.c_inv_builder.build().unwrap();
        self.a.c_inv = csr;
    }
}
