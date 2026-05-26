use math::matrix::Matrix;
use math::lu::LUMatrix;
use math::woodbury::WoodburyCache;
use math::vector::VecF;

/// # Mna Matrices
/// 
/// │ A B │.│x│ = │p│ 
/// │ C D │ │y│   │q│
/// 
/// # Partitions
/// 
/// A = Conductances (G)
/// B = Incident
/// C = Modified Incident: OP Amps (`1`, `-1`, & `1/a_ol`) & Switch states (`p` & `-p`)
/// D = OP Amp `r_out/a_ol` & Switch state `1-p`
/// 
/// # Matrix updates
/// Switches will be updated via schur
pub struct MnaState2<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize,
    const VARS: usize,
> {
    // pub a: LUMatrix<LEN_A, NODES>,
    pub a: WoodburyCache<LEN_A, NODES, LEN_N_VAR, VARS, LEN_VAR>,
    pub b: Matrix<LEN_BC, NODES, EXTRA>,
    pub c: Matrix<LEN_BC, EXTRA, NODES>,
    pub d: Matrix<LEN_D, EXTRA>,

    // =========================================
    // cache
    // =========================================

    pub ca_inv: Matrix<LEN_BC, EXTRA, NODES>,
    pub schur: LUMatrix<LEN_D, EXTRA>,

    pub x: VecF<NODES>,
    pub y: VecF<EXTRA>,
    pub p_linear: VecF<NODES>,
    pub p: VecF<NODES>,
    pub q: VecF<EXTRA>,

    pub is_dirty: bool,
}

pub trait Circuit2<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize,
    const VARS: usize,
> {
    fn update_linear_state(&self, mna: &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS>);
    fn stamp_dynamic(&self, mna: &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS>);
    fn stamp_non_linear(&self, x: &VecF<NODES>, mna: &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS>);
}

// ================================================================
// State
// ================================================================

impl<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize,
    const VARS: usize,
> MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS> {
    #[inline(always)]
    /// make sure:
    /// - a is already factorized,
    /// - b, c, d are already initialized
    pub fn initialize_schur(&mut self) -> bool {
        // if !self.a.factorize() { return false }

        self.ca_inv = self.a.a0.solve_mat_by_column(&self.c);
        self.schur.matrix = self.d - self.ca_inv.matmul::<LEN_D, _, _>(&self.b);
        self.schur.factorize()
    }

    #[inline(always)]
    /// Update switch state happens on c & d
    pub fn update_switch_state(&mut self, n_1: usize, n_2: usize, idx: usize, closed: bool) -> bool {
        let p = closed as u8 as f64;
        self.c[idx * NODES + n_1] = p;
        self.c[idx * NODES + n_2] = -p;
        self.d[idx * EXTRA + idx] = 1.0 - p;

        self.initialize_schur()
    }

    pub fn update_switch_state_grounded(&mut self, n_0: usize, idx: usize, closed: bool) -> bool {
        let p = closed as u8 as f64;
        self.c[idx * NODES + n_0] = p;
        self.d[idx * EXTRA + idx] = 1.0 - p;
        self.initialize_schur()
    }

    #[inline(always)]
    pub fn solve_y(&mut self) {
        let c_ai_p = self.ca_inv * self.p_linear;
        let arg = self.q - c_ai_p;
        self.y = self.schur.solve(&arg);
    }

    #[inline(always)]
    pub fn solve_x(&mut self) {
        let b_y = self.b * self.y;
        let arg = self.p - b_y;
        self.x = self.a.solve(&arg);
    }
}

// ================================================================
// Stamp lhs
// ================================================================

impl<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize,
    const VARS: usize,
> MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS> {
    #[inline(always)]
    pub fn stamp_switch_ideal(&mut self, n_1: usize, n_2: usize, idx: usize, closed: bool) {
        let p = closed as u8 as f64;

        self.c[idx * NODES + n_1] = p;
        self.c[idx * NODES + n_2] = -p;
        self.d[idx * EXTRA + idx] = 1.0 - p;

        self.b[n_1 * EXTRA + idx] = 1.0;
        self.b[n_2 * EXTRA + idx] = -1.0;
    }

    #[inline(always)]
    pub fn stamp_switch_ideal_grounded(&mut self, n_0: usize, idx: usize, closed: bool) {
        let p = closed as u8 as f64;

        self.c[idx * NODES + n_0] = p;
        self.d[idx * EXTRA + idx] = 1.0 - p;

        self.b[n_0 * EXTRA + idx] = 1.0;
    }

    #[inline(always)]
    pub fn stamp_op_amp(
        &mut self, 
        n_p: usize, 
        n_n: usize, 
        n_o: usize, 
        idx: usize, 
        a_ol: f64,
        r_out: f64
    ) {
        let idx = SWITCHES + idx;

        self.c[idx * NODES + n_p] += 1.0;
        self.c[idx * NODES + n_n] -= 1.0;
        self.c[idx * NODES + n_o] -= a_ol.recip();

        self.d[idx * EXTRA + idx] -= r_out / a_ol;
        self.b[n_o * EXTRA + idx] += 1.0;
    }
}

// ================================================================
// Stamp rhs
// ================================================================

impl<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize,
    const VARS: usize,
> MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS> {
    #[inline(always)]
    pub fn stamp_voltage_source(&mut self, idx: usize, v: f64) {
        self.q[idx] = v;
    }

    #[inline(always)]
    pub fn stamp_current_source(&mut self, n_1: usize, n_2: usize, i: f64) {
        self.p[n_1] -= i;
        self.p[n_2] += i;
    }

    #[inline(always)]
    pub fn stamp_current_source_grounded(&mut self, n_0: usize, i: f64) {
        self.p[n_0] -= i;
    }

    #[inline(always)]
    pub fn add_current_source<
        const LEN_NN: usize,
        const NUM_N: usize,
    >(
        &mut self,
        nn_t: &Matrix<LEN_NN, NODES, NUM_N>,
        i_n: &VecF<NUM_N>,
    ) {
        self.p += nn_t * i_n;
    }

    #[inline(always)]
    pub fn stamp_z_state<
        const LEN_XN: usize,
        const NUM_X: usize,
    >(
        &mut self,
        nx_t: &Matrix<LEN_XN, NODES, NUM_X>,
        z_state: &VecF<NUM_X>,
    ) {
        self.p_linear = nx_t * z_state;
    }

    #[inline(always)]
    /// z is diagonal of 1.0 for c, and -1.0 for l
    pub fn update_z_state<
        const LEN_X: usize,
        const NUM_X: usize,
        const LEN_XN: usize,
    >(
        &self,
        z: &Matrix<LEN_X, NUM_X>,
        gx: &Matrix<LEN_X, NUM_X>,
        nx: &Matrix<LEN_XN, NUM_X, NODES>,
        z_state: &mut VecF<NUM_X>,
    ) {
        // z_state =  2.0 * (2.0 * c * sample_rate) * v - z_state;
        // z_state = -2.0 / (2.0 * l * sample_rate) * v + z_state

        let v = nx * self.x;
        let new_z_state = gx.scalar_mul(2.0) * v - *z_state;
        *z_state = z * new_z_state;
    }
}

// ================================================================
// Solver
// ================================================================

impl<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize,
    const VARS: usize,
> MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS> {
    pub fn solve<T>(&mut self, circuit: &T, _input: f64)
    where
        T: Circuit2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS>
    {
        if self.is_dirty {
            circuit.update_linear_state(self);
            self.is_dirty = false;
        }

        circuit.stamp_dynamic(self);
        self.solve_y();

        todo!()
    }
}

#[cfg(test)]
mod state2_test {
    #![allow(unused)]
    use super::*;

    crate::build_reactive!(
        8, ReactiveState,
        c: 4 {
            c1: 1.0 => (0, 1),
            c2: 1.0 => (3, 5),
            c3: 1.0 => (1, 2),
            c4: 1.0 => (4, ),
        }
        l: 2 {
            l1: 1e-3 => (6, 7),
            l2: 1e-3 => (7, )
        }
    );

    #[test]
    fn reactive() {
        let mut z = math::vecf!();
        let x = math::vecf!(8 => 0.0, 1.0, 2.0, 0.5, 3.0, 1.0, 0.0, 4.0);
        let v = ReactiveState::NX * x;
        let gx2 = &ReactiveState::diagonal(48e3).scalar_mul(2.0);
        z = ReactiveState::Z * (gx2 * v - z);
        let stamp_z = ReactiveState::NX_T * z;
        println!("{v:?}");
        println!("{z:?}");
        println!("nx_t: {:?}", ReactiveState::NX_T);
        println!("{stamp_z:?}");
    }
}
