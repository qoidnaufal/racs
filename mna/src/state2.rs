use math::matrix::Matrix;
use math::lu::LUMatrix;
use math::vector::VecF;

/// │ A B │.│x│ = │p│ 
/// │ C D │ │y│   │q│
/// 
/// S⁻¹ = (D - CA⁻¹B)⁻¹
pub struct MnaState2<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
> {
    pub a: LUMatrix<LEN_A, NODES>,
    pub b: Matrix<LEN_BC, NODES, EXTRA>,
    pub c: Matrix<LEN_BC, EXTRA, NODES>,
    pub d: Matrix<LEN_D, EXTRA>,

    pub ca_inv: Matrix<LEN_BC, EXTRA, NODES>,
    pub schur: LUMatrix<LEN_D, EXTRA>,

    pub x: VecF<NODES>,
    pub y: VecF<EXTRA>,
    pub p: VecF<NODES>,
    pub q: VecF<EXTRA>,

    pub is_dirty: bool,
}

pub trait Circuit2<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
> {
    fn update_linear_state(&self, mna: &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES>);
    fn stamp_dynamic(&self, mna: &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES>);
    fn stamp_non_linear(&self, x: &VecF<NODES>, mna: &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES>);
}

// ================================================================
// Schur
// ================================================================

impl<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
> MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES> {
    pub fn initialize_schur(&mut self) -> bool {
        if !self.a.factorize() { return false }
        self.ca_inv = self.a.solve_mat_by_column(&self.c);
        self.schur.matrix = self.d - self.ca_inv.matmul::<LEN_D, _, _>(&self.b);
        self.schur.factorize()
    }

    pub fn solve_y(&mut self) {
        let c_ai_p = self.ca_inv * self.p;
        let q_c_ai_p = self.q - c_ai_p;
        self.y = self.schur.solve(&q_c_ai_p);
    }

    pub fn solve_x(&mut self) {
        let b_y = self.b * self.y;
        let p_b_y = self.p - b_y;
        self.x = self.a.solve(&p_b_y);
    }
}

// ================================================================
// Stamp lhs
// ================================================================

impl<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
> MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES> {
    pub fn stamp_switch_ideal(&mut self, n_1: usize, n_2: usize, idx: usize, closed: bool) {
        let p = closed as u8 as f64;
        let idx = NODES - SWITCHES + idx;

        self.a[idx * NODES + n_1] = p;
        self.a[idx * NODES + n_2] = -p;
        self.a[idx * NODES + idx] = 1.0 - p;

        self.a[n_1 * NODES + idx] = 1.0;
        self.a[n_2 * NODES + idx] = -1.0;
    }

    pub fn stamp_switch_ideal_gnd(&mut self, n_0: usize, idx: usize, closed: bool) {
        let p = closed as u8 as f64;
        let idx = NODES - SWITCHES + idx;

        self.a[idx * NODES + n_0] = p;
        self.a[idx * NODES + idx] = 1.0 - p;

        self.a[n_0 * NODES + idx] = 1.0;
    }

    pub fn stamp_op_amp(
        &mut self, 
        n_p: usize, 
        n_n: usize, 
        n_o: usize, 
        idx: usize, 
        a_ol: f64,
        r_out: f64
    ) {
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
> MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES> {
    pub fn stamp_voltage_source(&mut self, idx: usize, v: f64) {
        self.q[idx] = v;
    }

    pub fn stamp_current_source(&mut self, n_1: usize, n_2: usize, i: f64) {
        self.p[n_1] -= i;
        self.p[n_2] += i;
    }

    pub fn stamp_current_source_grounded(&mut self, n_0: usize, i: f64) {
        self.p[n_0] -= i;
    }

    pub fn stamp_z_state<
        const LEN_XN: usize,
        const NUM_X: usize,
    >(
        &mut self,
        nx_t: &Matrix<LEN_XN, NODES, NUM_X>,
        z_state: &VecF<NUM_X>,
    ) {
        self.p = nx_t * z_state;
    }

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
        let z2gx = z.scalar_mul(2.0).matmul::<LEN_X, _, _>(gx);
        *z_state = z2gx * v - (z * *z_state);
    }
}

// ================================================================
// Solver
// ================================================================

impl<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
> MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES> {
    pub fn solve<T>(&mut self, circuit: &T, _input: f64)
    where
        T: Circuit2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES>
    {
        if self.is_dirty {
            circuit.update_linear_state(self);
            self.is_dirty = false;
        }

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
            l1: 0.1 => (6, 7),
            l2: 0.1 => (7, )
        }
    );

    #[test]
    fn reactive() {
        let mut z = math::vecf!();
        let x = math::vecf!(8 => 0.0, 1.0, 2.0, 0.5, 3.0, 1.0, 0.0, 4.0);
        let v = ReactiveState::NX * x;
        let z2gx = ReactiveState::Z.scalar_mul(2.0).matmul::<36, _, _>(&ReactiveState::diagonal(48e3));
        z = z2gx * v - ReactiveState::Z * z;
        let stamp_z = ReactiveState::NX_T * z;
        println!("{v:?}");
        println!("gx: {z2gx:?}");
        println!("{z:?}");
        println!("nx_t: {:?}", ReactiveState::NX_T);
        println!("{stamp_z:?}");
    }
}
