use math::heap::matrix::HeapMatrix;
use math::heap::lu::HeapLU;
use math::stack::matrix::Matrix;
use math::vector::VecF;

use crate::components::linear::{Potentiometer, VariResistor};
use crate::components::opamp::OpAmpKind;

#[cfg(feature = "stats")]
use crate::stats::Stats;

pub struct LinearState2<const NODES: usize, const EXTRA: usize, const SWITCHES: usize> {
    pub a: HeapLU<NODES>,
    pub b: HeapMatrix<NODES, EXTRA>,
    pub c: HeapMatrix<EXTRA, NODES>,
    pub d: HeapMatrix<EXTRA>,

    pub s: HeapLU<EXTRA>,
    a_inv_b: HeapMatrix<NODES, EXTRA>,
    a_inv_p: VecF<NODES>,
    q_ca_inv_p: VecF<EXTRA>,

    pub x: VecF<NODES>,
    pub y: VecF<EXTRA>,

    pub p: VecF<NODES>,
    pub q: VecF<EXTRA>,

    pub constant_state: HeapMatrix<NODES>,

    pub(crate) is_dirty: bool,
    pub switch_is_toggled: bool,

    #[cfg(feature = "stats")]
    pub stats: Stats
}

impl<const NODES: usize, const EXTRA: usize, const SWITCHES: usize>
LinearState2<NODES, EXTRA, SWITCHES> {
    pub fn init() -> Self {
        Self {
            a: HeapLU::new(),
            b: HeapMatrix::zero(),
            c: HeapMatrix::zero(),
            d: HeapMatrix::zero(),
            s: HeapLU::new(),
            a_inv_b: HeapMatrix::zero(),
            a_inv_p: math::vecf!(),
            q_ca_inv_p: math::vecf!(),
            x: math::vecf!(),
            y: math::vecf!(),
            p: math::vecf!(),
            q: math::vecf!(),
            constant_state: HeapMatrix::zero(),
            is_dirty: true,
            switch_is_toggled: true,

            #[cfg(feature = "stats")]
            stats: Stats::DEFAULT,
        }
    }

    pub(crate) fn reset(&mut self) {
        self.x.reset();
        self.y.reset();
    }

    pub fn rhs(&mut self) -> &mut VecF<NODES> {
        &mut self.p
    }

    #[inline]
    pub fn get_voltage(&self, node: usize) -> f64 {
        self.x[node]
    }

    pub fn set_resistor_state<const LEN: usize>(&mut self, resistors: Matrix<LEN, NODES>) {
        self.constant_state.mat_add_assign(&resistors);
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn clear_dirty_state_if_necessary<T>(&mut self, model: &T) -> bool
    where
        T: super::MnaCircuit<State = Self>
    {
        if self.is_dirty {
            self.a.matrix.copy_data(&self.constant_state);
            model.stamp_potentiometers(self);
            if !self.a.factorize() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed1();
                return false;
            }
            self.is_dirty = false;
            if !self.recompute_schur_matrix() { return false }
        }
        true
    }

    fn recompute_schur_matrix(&mut self) -> bool {
        self.a.solve_mat_into(&self.b, &mut self.a_inv_b);
        self.d.sub_mat_mul_into(&self.c, &self.a_inv_b, &mut self.s.matrix);
        if !self.s.factorize() {
            self.reset();
            #[cfg(feature = "stats")] self.stats.failed2();
            return false;
        }
        true
    }

    #[cold]
    #[inline(never)]
    pub(crate) fn clear_switch_state_if_necessary<T>(&mut self, model: &T) -> bool
    where
        T: super::MnaCircuit<State = Self>
    {
        if self.switch_is_toggled {
            model.update_switches(self);
            if !self.recompute_schur_matrix() { return false }
            // self.d.sub_mat_mul_into(&self.c, &self.a_inv_b, &mut self.s.matrix);
            // if !self.s.factorize() {
            //     self.reset();
            //     #[cfg(feature = "stats")] self.stats.failed2();
            //     return false;
            // }
            self.switch_is_toggled = false;
        }
        true
    }

    #[inline]
    pub fn solve_unknowns(&mut self) {
        self.a.solve_vec_into(&self.p, &mut self.a_inv_p);
        self.q.sub_mat_vec_mul_into(&self.c, &self.a_inv_p, &mut self.q_ca_inv_p);
        self.s.solve_vec_into(&self.q_ca_inv_p, &mut self.y);
        self.a_inv_p.sub_mat_vec_mul_into(&self.a_inv_b, &self.y, &mut self.x);
    }

    pub fn stamp_vari_resistor(&mut self, n1: usize, n2: usize, pot: &VariResistor) {
        self.a[n1 * NODES + n1] += pot.g;
        self.a[n1 * NODES + n2] -= pot.g;
        self.a[n2 * NODES + n1] -= pot.g;
        self.a[n2 * NODES + n2] += pot.g;
    }

    pub fn stamp_vari_resistor_gnd(&mut self, node: usize, pot: &VariResistor) {
        self.a[node * NODES + node] += pot.g;
    }

    pub fn stamp_potentiometer(
        &mut self,
        n_top: usize,
        n_mid: usize,
        n_bot: usize,
        pot: &Potentiometer
    ) {
        let n_top_offset = n_top * NODES;
        let n_mid_offset = n_mid * NODES;
        let n_bot_offset = n_bot * NODES;

        self.a[n_top_offset + n_top] += pot.g_top;
        self.a[n_top_offset + n_mid] -= pot.g_top;
        self.a[n_mid_offset + n_top] -= pot.g_top;
        self.a[n_mid_offset + n_mid] += pot.g_top;

        self.a[n_mid_offset + n_mid] += pot.g_bot;
        self.a[n_mid_offset + n_bot] -= pot.g_bot;
        self.a[n_bot_offset + n_mid] -= pot.g_bot;
        self.a[n_bot_offset + n_bot] += pot.g_bot;
    }

    pub fn stamp_potentiometer_gnd(&mut self, n_top: usize, n_mid: usize, pot: &Potentiometer) {
        let n_top_offset = n_top * NODES;
        let n_mid_offset = n_mid * NODES;

        self.a[n_top_offset + n_top] += pot.g_top;
        self.a[n_top_offset + n_mid] -= pot.g_top;
        self.a[n_mid_offset + n_top] -= pot.g_top;
        self.a[n_mid_offset + n_mid] += pot.g_top;

        self.a[n_mid_offset + n_mid] += pot.g_bot;
    }

    pub fn update_switch(
        &mut self,
        n_1: usize,
        n_2: usize,
        idx: usize,
        closed: bool,
    ) {
        debug_assert!(idx < SWITCHES);
        let p = closed as u8 as f64;

        self.b[n_1 * EXTRA + idx] = 1.0;
        self.b[n_2 * EXTRA + idx] = -1.0;

        let offset = idx * NODES;
        self.c[offset + n_1] = p;
        self.c[offset + n_2] = -p;
        self.d[idx * EXTRA + idx] = 1.0 - p;
    }

    pub fn update_switch_gnd(
        &mut self,
        node: usize,
        idx: usize,
        closed: bool,
    ) {
        debug_assert!(idx < SWITCHES);
        let p = closed as u8 as f64;
        self.b[node * EXTRA + idx] = 1.0;
        self.c[idx * NODES + node] = p;
        self.d[idx * EXTRA + idx] = 1.0 - p;
    }

    pub fn update_switch_sp2t(
        &mut self,
        n_1: usize,
        n_2: usize,
        n_3: usize,
        idx: usize,
        closed_2: bool,
    ) {
        debug_assert!(idx < SWITCHES);

        let p2 = closed_2 as u8 as f64;
        let p3 = 1.0 - p2;

        self.b[n_1 * EXTRA + idx] = 1.0;
        self.b[n_2 * EXTRA + idx] = -p2;
        self.b[n_3 * EXTRA + idx] = -p3;

        let offset = idx * NODES;
        self.c[offset + n_1] = 1.0;
        self.c[offset + n_2] = -p2;
        self.c[offset + n_3] = -p3;
    }

    pub fn update_switch_sp3t(
        &mut self,
        n_1: usize,
        n_2: usize,
        n_3: usize,
        n_4: usize,
        idx: usize,
        closed_2: bool,
        closed_3: bool,
    ) {
        debug_assert!(idx < SWITCHES);

        let p2 = closed_2 as u8 as f64;
        let p3 = closed_3 as u8 as f64;
        let p4 = 1.0 - (closed_2 | closed_3) as u8 as f64;

        self.b[n_1 * EXTRA + idx] = 1.0;
        self.b[n_2 * EXTRA + idx] = -p2;
        self.b[n_3 * EXTRA + idx] = -p3;
        self.b[n_4 * EXTRA + idx] = -p4;

        let offset = idx * NODES;
        self.c[offset + n_1] = 1.0;
        self.c[offset + n_2] = -p2;
        self.c[offset + n_3] = -p3;
        self.c[offset + n_4] = -p4;
    }
}

impl<const NODES: usize, const EXTRA: usize, const SWITCHES: usize>
LinearState2<NODES, EXTRA, SWITCHES> {
    pub fn constant_state_builder(&mut self, vs_count: usize) -> ConstantStateBuilder<'_, NODES, EXTRA> {
        ConstantStateBuilder {
            constant_state: &mut self.constant_state,
            b: &mut self.b,
            c: &mut self.c,
            q: &mut self.q,
            // num_switch: 0,
            input_offset: SWITCHES,
            vs_offset: SWITCHES + 1,
            op_amp_offset: SWITCHES + 1 + vs_count,
        }
    }
}

pub struct ConstantStateBuilder<'a, const NODES: usize, const EXTRA: usize> {
    constant_state: &'a mut HeapMatrix<NODES>,
    b: &'a mut HeapMatrix<NODES, EXTRA>,
    c: &'a mut HeapMatrix<EXTRA, NODES>,
    q: &'a mut VecF<EXTRA>,
    // num_switch: usize,
    input_offset: usize,
    vs_offset: usize,
    op_amp_offset: usize,
}

impl<const NODES: usize, const EXTRA: usize> ConstantStateBuilder<'_, NODES, EXTRA> {
    pub fn set_input_signal(&mut self, node: usize) -> &mut Self {
        self.b[node * EXTRA + self.input_offset] = 1.0;
        self.c[self.input_offset * NODES + node] = 1.0;
        self
    }

    pub fn stamp_op_amp_vcvs(&mut self, n_p: usize, n_n: usize, n_o: usize) -> &mut Self {
        self.b[n_o * EXTRA + self.op_amp_offset] = 1.0;
        self.c[self.op_amp_offset * NODES + n_p] = 1.0;
        self.c[self.op_amp_offset * NODES + n_n] = -1.0;
        self.op_amp_offset += 1;
        self
    }

    pub fn stamp_op_amp_inv_vcvs(&mut self, n_n: usize, n_o: usize) -> &mut Self {
        self.b[n_o * EXTRA + self.op_amp_offset] = 1.0;
        self.c[self.op_amp_offset * NODES + n_n] = -1.0;
        self.op_amp_offset += 1;
        self
    }

    pub fn stamp_op_amp_vccs(
        &mut self,
        n_p: usize,
        n_n: usize,
        n_o: usize,
        op_amp: OpAmpKind
    ) -> &mut Self {
        let params = op_amp.params();
        let g_out = params.r_out.recip();
        let gm = params.a_ol * g_out;
        let g_in = params.r_in.recip();

        let n_o_offset = n_o * NODES;
        self.constant_state[n_o_offset + n_p] += gm;
        self.constant_state[n_o_offset + n_n] -= gm;
        self.constant_state[n_o_offset + n_o] += g_out;

        let n_p_offset = n_p * NODES;
        let n_n_offset = n_n * NODES;
        self.constant_state[n_p_offset + n_p] += g_in;
        self.constant_state[n_p_offset + n_n] -= g_in;
        self.constant_state[n_n_offset + n_p] -= g_in;
        self.constant_state[n_n_offset + n_n] += g_in;

        self
    }

    pub fn stamp_op_amp_inv_vccs(
        &mut self,
        n_n: usize,
        n_o: usize,
        op_amp: OpAmpKind
    ) -> &mut Self {
        let params = op_amp.params();
        let g_out = params.r_out.recip();
        let gm = params.a_ol * g_out;
        let g_in = params.r_in.recip();

        let n_o_offset = n_o * NODES;
        self.constant_state[n_o_offset + n_n] -= gm;
        self.constant_state[n_o_offset + n_o] += g_out;

        self.constant_state[n_n * NODES + n_n] += g_in;

        self
    }

    pub fn set_power_supply(&mut self, node: usize, volt: f64) -> &mut Self {
        self.b[node * EXTRA + self.vs_offset] = 1.0;
        self.c[self.vs_offset * NODES + node] = 1.0;
        self.q[self.vs_offset] = volt;
        self.vs_offset += 1;
        self
    }

    // pub fn stamp_switch_incident(&mut self, n1: usize, n2: usize) -> &mut Self {
    //     self.b[n1 * EXTRA + self.num_switch] = 1.0;
    //     self.b[n2 * EXTRA + self.num_switch] = -1.0;
    //     self.num_switch += 1;
    //     self
    // }

    // pub fn stamp_switch_incident_gnd(&mut self, node: usize) -> &mut Self {
    //     self.b[node * EXTRA + self.num_switch] = 1.0;
    //     self.num_switch += 1;
    //     self
    // }

    pub fn finish(self) {}
}
