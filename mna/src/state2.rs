use math::matrix::Matrix;
use math::lu::LUMatrix;
use math::woodbury::WoodburyCache;
use math::vector::VecF;
use math::vecf;

/// # Mna Matrices
/// 
/// │ A B │.│x│ = │p│ 
/// │ C D │ │y│   │q│
/// 
/// # Partitions
/// 
/// A = Conductances (G)
/// B = Incidents
/// C = Modified Incident: OP Amps (`1`, `-1`, & `1/a_ol`) & Switch states (`p` & `-p`)
/// D = OP Amp `r_out/a_ol` & Switch state `1-p`
/// 
/// # Matrix updates
/// Switches will be updated via schur, not Woodbury (a)
/// Potentiometers & non-linears will be updated via Woodbury
/// 
#[derive(Debug)]
pub struct MnaState2<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize,
    const VARS: usize,
> {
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

    pub total_iter: usize,
    pub converged: usize,
    pub diverged: usize,
    pub failed: usize,
}

pub trait Model<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize,
    const VARS: usize,
> {
    fn new(sample_rate: f64, oversampling: f64) -> Self;
    fn build_linear_state(&self, mna: &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS>);
    fn stamp_dynamic(&self, mna: &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS>);
    fn stamp_non_linear(&self, x: &VecF<NODES>, mna: &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS>);
    fn process(&mut self, mna: &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS>, v_in: f64);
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
    pub const INIT: Self = Self {
        a: WoodburyCache::INIT,
        b: Matrix::ZERO,
        c: Matrix::ZERO,
        d: Matrix::ZERO,
        ca_inv: Matrix::ZERO,
        schur: LUMatrix::INIT,
        x: vecf!(),
        y: vecf!(),
        p_linear: vecf!(),
        p: vecf!(),
        q: vecf!(),
        is_dirty: true,
        total_iter: 0,
        converged: 0,
        diverged: 0,
        failed: 0,
    };

    #[inline(always)]
    /// # Schur
    /// S⁻¹ = (D - CA⁻¹B)⁻¹
    /// make sure:
    /// - a is already factorized,
    /// - b, c, d are already initialized
    pub fn initialize_schur<const LEN_EXTRA_VARS: usize>(&mut self) -> bool {
        // self.ca_inv = self.a.a0.solve_mat_by_column(&self.c);
        let Some(ca_inv) = self.a.solve_mat_by_column::<LEN_EXTRA_VARS, _, _>(&self.c) else { return false };
        self.ca_inv = ca_inv;
        self.schur.matrix = self.d - self.ca_inv.matmul::<LEN_D, _, _>(&self.b);
        self.schur.factorize()
    }

    #[inline(always)]
    /// Update switch state happens on c & d
    pub fn update_switch_state(
        &mut self,
        n_1: usize,
        n_2: usize,
        idx: usize,
        closed: bool
    ) {
        let p = closed as u8 as f64;
        self.c[idx * NODES + n_1] = p;
        self.c[idx * NODES + n_2] = -p;
        self.d[idx * EXTRA + idx] = 1.0 - p;
        self.is_dirty = true;
    }

    #[inline(always)]
    pub fn update_switch_state_grounded(
        &mut self,
        n_0: usize,
        idx: usize,
        closed: bool
    ) {
        let p = closed as u8 as f64;
        self.c[idx * NODES + n_0] = p;
        self.d[idx * EXTRA + idx] = 1.0 - p;
        self.is_dirty = true;
    }

    #[inline(always)]
    fn reset(&mut self) {
        self.x = vecf!();
        self.y = vecf!();
    }

    #[inline(always)]
    /// Cx + Dy = q
    /// -> C(A⁻¹(p - By)) + Dy = q
    /// -> y = (D - CA⁻¹B)⁻¹(q - CA⁻¹p)
    /// -> y = S⁻¹(q - CA⁻¹p)
    pub fn solve_y_linear(&mut self) {
        let c_ai_p = self.ca_inv * self.p_linear;
        let arg = self.q - c_ai_p;
        self.y = self.schur.solve(&arg);
    }

    #[inline(always)]
    pub fn solve_y_nl(&mut self) {
        let c_ai_p = self.ca_inv * self.p;
        let arg = self.q - c_ai_p;
        self.y = self.schur.solve(&arg);
    }

    #[inline(always)]
    pub fn solve_residual(&mut self, residual: &VecF<NODES>) -> VecF<EXTRA> {
        let c_ai_res = self.ca_inv * residual;
        self.schur.solve(&c_ai_res)
    }

    #[inline(always)]
    /// Ax + By = p -> x = A⁻¹(p - By)
    pub fn solve_x(&mut self) -> bool {
        let b_y = self.b * self.y;
        let arg = self.p - b_y;
        let Some(x) = self.a.solve_vec(&arg) else { return false };
        self.x = x;
        true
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
    pub fn set_input(&mut self, idx: usize, v: f64) {
        let idx = idx + SWITCHES;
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
        nx: &Matrix<LEN_XN, NUM_X, NODES>,
        gx: &Matrix<LEN_X, NUM_X>,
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
// Newton-raphson solver
// ================================================================

const MAX_ITER: usize = 30;
const RELATIVE_TOLERANCE: f64 = 1e-4 * 1e-4;
const ABSOLUTE_TOLERANCE: f64 = 1e-6 * 1e-6;

impl<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize,
    const VARS: usize,
> MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS> {
    /// Newton-raphson solver
    pub fn solve<T, const LEN_EXTRA_VARS: usize>(&mut self, model: &T)
    where
        T: Model<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VARS>
    {
        if self.is_dirty {
            if !self.initialize_schur::<LEN_EXTRA_VARS>() {
                self.reset();
                self.failed += 1;
                return;
            }
            self.is_dirty = false
        }

        model.stamp_dynamic(self);
        self.solve_y_linear();

        for _iter in 0..MAX_ITER {
            self.total_iter += 1;
            let current_x = self.x;
            self.p = self.p_linear;
            model.stamp_non_linear(&current_x, self);
            self.solve_y_nl();

            if !self.solve_x() {
                self.reset();
                self.failed += 1;
                return;
            }

            let delta = self.x - current_x;
            let delta_norm = delta.iter().map(|d| d.abs()).sum::<f64>();
            let x_norm = self.x.iter().map(|x| x.abs()).sum::<f64>();

            if delta_norm < x_norm * RELATIVE_TOLERANCE
                || delta_norm < ABSOLUTE_TOLERANCE {
                // let residual = self.p - self.p_linear;
                // let residual_norm = residual.iter().map(|r| r.abs()).sum::<f64>();
                // println!("--- converged: {_iter}x ---");
                // println!("residual_norm: {residual_norm}");
                // println!("   delta_norm: {delta_norm}");
                // println!("       x_norm: {x_norm}");
                self.converged += 1;
                return;
            }
        }

        self.diverged += 1;
    }
}
