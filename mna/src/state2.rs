use std::arch::aarch64::*;
use math::matrix::Matrix;
use math::lu::LUMatrix;
use math::woodbury::PartitionedWoodbury;
use math::vector::VecF;
use math::vecf;

#[cfg(feature = "stats")]
use crate::stats::Stats;

// ====================================================
// schur
// ====================================================
// 
// S = D - (CA⁻¹B)
// S⁻¹ = (D - CA⁻¹B)⁻¹
// 
// │ A B │.│x│ = │p│ 
// │ C D │ │y│   │q│
//
// Ax + By = p  =>  x = A⁻¹(p - By)
// Cx + Dy = q
// 
// --- step1: solve y ---
// 
// C(A⁻¹(p - By)) + Dy = q
// CA⁻¹p - CA⁻¹By + Dy = q
// 
// (D - CA⁻¹B)y = q - CA⁻¹p
// q' = q - CA⁻¹p
// 
// Sy = q'  =>  y = (D - CA⁻¹B)⁻¹(q - CA⁻¹p)
// 
// --- step2: solve x ---
// 
// x = A⁻¹(p - By)
// 
// ====================================================
// woodbury
// ====================================================
// 
// (A + UCV)⁻¹ = A⁻¹ - A⁻¹U(C⁻¹ + VA⁻¹U)⁻¹VA⁻¹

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
    const LEN_N_VAR: usize, const LEN_VAR: usize, const VAR: usize,
    const LEN_N_NL: usize, const LEN_NL: usize, const NL: usize,
    const LEN_VAR_NL: usize,
> {
    pub a: PartitionedWoodbury<LEN_A, NODES, LEN_N_VAR, LEN_VAR, VAR, LEN_N_NL, LEN_NL, NL, LEN_VAR_NL>,
    pub b: Matrix<LEN_BC, NODES, EXTRA>,
    pub c: Matrix<LEN_BC, EXTRA, NODES>,
    pub d: Matrix<LEN_D, EXTRA>,

    pub a_inv_b: Matrix<LEN_BC, NODES, EXTRA>,
    pub schur: LUMatrix<LEN_D, EXTRA>,

    pub x: VecF<NODES>,
    pub y: VecF<EXTRA>,
    pub p: VecF<NODES>,
    pub p_nl: VecF<NODES>,
    pub q: VecF<EXTRA>,

    #[cfg(feature = "stats")]
    pub stats: Stats
}

pub trait Model<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize, const VAR: usize,
    const LEN_N_NL: usize, const LEN_NL: usize, const NL: usize,
    const LEN_VAR_NL: usize,
> {
    fn new(sample_rate: f64, oversampling: f64) -> Self;
    fn set_sample_rate(&mut self, sample_rate: f64, oversampling: f64);
    fn build_linear_state(&self, mna: &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VAR, LEN_N_NL, LEN_NL, NL, LEN_VAR_NL>);
    fn stamp_dynamic(&self, mna: &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VAR, LEN_N_NL, LEN_NL, NL, LEN_VAR_NL>);
    fn stamp_non_linear(&self, x: &VecF<NODES>, mna: &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VAR, LEN_N_NL, LEN_NL, NL, LEN_VAR_NL>);
    fn process(&mut self, mna: &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VAR, LEN_N_NL, LEN_NL, NL, LEN_VAR_NL>, v_in: f64) -> f64;
}

// ================================================================
// State
// ================================================================

impl<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize, const VAR: usize,
    const LEN_N_NL: usize, const LEN_NL: usize, const NL: usize,
    const LEN_VAR_NL: usize,
> MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VAR, LEN_N_NL, LEN_NL, NL, LEN_VAR_NL> {
    pub const INIT: Self = Self {
        a: PartitionedWoodbury::INIT,
        b: Matrix::ZERO,
        c: Matrix::ZERO,
        d: Matrix::ZERO,
        a_inv_b: Matrix::ZERO,
        schur: LUMatrix::INIT,
        x: vecf!(),
        y: vecf!(),
        p: vecf!(),
        p_nl: vecf!(),
        q: vecf!(),

        #[cfg(feature = "stats")]
        stats: Stats::DEFAULT,
    };

    #[inline(always)]
    /// # Schur
    /// S⁻¹ = (D - CA⁻¹B)⁻¹
    /// make sure:
    /// - a is already factorized,
    /// - b, c, d are already initialized
    pub fn initialize_schur<const LEN_EXTRA_VAR: usize, const LEN_EXTRA_NL: usize>(&mut self) -> bool {
        self.a_inv_b = self.a.solve_mat::<LEN_EXTRA_VAR, LEN_EXTRA_NL, _, _>(&self.b);
        self.schur.matrix = self.d - self.c.matmul(&self.a_inv_b);
        self.schur.factorize()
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
    pub fn solve_y(&mut self) {
        let arg = self.q - self.c * self.a.solve_vec(&self.p_nl);
        self.y = self.schur.solve(&arg);
    }

    #[inline(always)]
    /// Ax + By = p -> x = A⁻¹(p - By)
    pub fn solve_x(&mut self) {
        let ap = self.a.solve_vec(&self.p_nl);
        let a_by = self.a_inv_b * self.y;
        self.x = ap - a_by
    }

    #[inline(always)]
    /// better, can reuse A⁻¹p
    pub fn solve_unknown(&mut self) {
        let a_inv_p = self.a.solve_vec(&self.p_nl);
        let arg = self.q - self.c * a_inv_p;
        self.y = self.schur.solve(&arg);
        self.x = a_inv_p - self.a_inv_b * self.y;
    }
}

// ================================================================
// Stamp lhs
// ================================================================

impl<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize, const VAR: usize,
    const LEN_N_NL: usize, const LEN_NL: usize, const NL: usize,
    const LEN_VAR_NL: usize,
> MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VAR, LEN_N_NL, LEN_NL, NL, LEN_VAR_NL> {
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
    const LEN_N_VAR: usize, const LEN_VAR: usize, const VAR: usize,
    const LEN_N_NL: usize, const LEN_NL: usize, const NL: usize,
    const LEN_VAR_NL: usize,
> MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VAR, LEN_N_NL, LEN_NL, NL, LEN_VAR_NL> {
    #[inline(always)]
    pub fn set_input(&mut self, idx: usize, v_in: f64) {
        let idx = idx + SWITCHES;
        self.q[idx] = v_in;
    }

    #[inline(always)]
    pub fn stamp_current_source(&mut self, n_1: usize, n_2: usize, i: f64) {
        self.p_nl[n_1] -= i;
        self.p_nl[n_2] += i;
    }

    #[inline(always)]
    pub fn stamp_current_source_grounded(&mut self, n_0: usize, i: f64) {
        self.p_nl[n_0] -= i;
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
        self.p = nx_t * z_state;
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

const MAX_ITER: usize = 10;

impl<
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize, const VAR: usize,
    const LEN_N_NL: usize, const LEN_NL: usize, const NL: usize,
    const LEN_VAR_NL: usize,
> MnaState2<
    LEN_A, NODES, LEN_BC, EXTRA,
    LEN_D, SWITCHES, LEN_N_VAR,
    LEN_VAR, VAR, LEN_N_NL,
    LEN_NL, NL, LEN_VAR_NL
> {
    /// Newton-raphson solver
    pub fn solve<T, const LEN_EXTRA_VAR: usize, const LEN_EXTRA_NL: usize>(&mut self, model: &T)
    where
        T: Model<
            LEN_A, NODES, LEN_BC, EXTRA,
            LEN_D, SWITCHES, LEN_N_VAR,
            LEN_VAR, VAR, LEN_N_NL,
            LEN_NL, NL, LEN_VAR_NL
            >
    {
        if self.a.is_dirty {
            if !self.a.factorize1() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }
            self.a.is_dirty = false;
        }

        model.stamp_dynamic(self);

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);

            let current_x = self.x;
            self.p_nl = self.p;
            model.stamp_non_linear(&current_x, self);

            if !self.a.factorize2() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }
            if !self.initialize_schur::<LEN_EXTRA_VAR, LEN_EXTRA_NL>() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed3();
                return;
            }

            let prev_y = self.y;

            self.solve_unknown();

            let y_converged = convergence_check(&self.y, &prev_y);
            let x_converged = convergence_check(&self.x, &current_x);

            if x_converged & y_converged {
                #[cfg(feature = "stats")] self.stats.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] self.stats.diverged();
    }
}

#[inline(always)]
#[cfg(target_feature = "neon")]
fn convergence_check<const EXTRA: usize>(new: &VecF<EXTRA>, prev: &VecF<EXTRA>) -> bool {
    const RELATIVE_TOLERANCE: f64 = 1e-4;
    const ABSOLUTE_TOLERANCE: f64 = 1e-6;

    let mut d_acc = unsafe { vdupq_n_f64(0.0) };
    let mut n_acc = unsafe { vdupq_n_f64(0.0) };

    let mut j = 0;
    while j + 2 <= EXTRA {
        unsafe {
            let sx_v = vld1q_f64(prev.data.as_ptr().add(j));
            let nx_v = vld1q_f64(new.data.as_ptr().add(j));
            let dx_v = vsubq_f64(nx_v, sx_v);

            d_acc = vfmaq_f64(d_acc, dx_v, dx_v);
            n_acc = vfmaq_f64(n_acc, nx_v, nx_v);
        }
        j += 2;
    }

    let mut delta_norm = unsafe { vaddvq_f64(d_acc) };
    let mut val_norm = unsafe { vaddvq_f64(n_acc) };

    if j < EXTRA {
        let nx = new[j];
        let d = nx - prev[j];
        delta_norm = d.mul_add(d, delta_norm);
        val_norm = nx.mul_add(nx, val_norm);
    }

    delta_norm < val_norm * RELATIVE_TOLERANCE || delta_norm < ABSOLUTE_TOLERANCE
}

#[inline(always)]
#[cfg(not(target_feature = "neon"))]
fn convergence_check<const EXTRA: usize>(new: &VecF<EXTRA>, prev: &VecF<EXTRA>) -> bool {
    const RELATIVE_TOLERANCE: f64 = 1e-4;
    const ABSOLUTE_TOLERANCE: f64 = 1e-6;

    let mut delta_norm = 0.0;
    let mut val_norm = 0.0;

    new.iter().zip(prev).for_each(|(n, p)| {
        let d = n - p;
        delta_norm += d * d;
        val_norm += n * n
    });

    delta_norm < val_norm * RELATIVE_TOLERANCE || delta_norm < ABSOLUTE_TOLERANCE
}

pub struct Circuit<
    T,
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize, const VAR: usize,
    const LEN_N_NL: usize, const LEN_NL: usize, const NL: usize,
    const LEN_VAR_NL: usize,
> {
    pub model: T,
    pub mna: MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VAR, LEN_N_NL, LEN_NL, NL, LEN_VAR_NL>
}

impl<
    T,
    const LEN_A: usize, const NODES: usize,
    const LEN_BC: usize, const EXTRA: usize,
    const LEN_D: usize, const SWITCHES: usize,
    const LEN_N_VAR: usize, const LEN_VAR: usize, const VAR: usize,
    const LEN_N_NL: usize, const LEN_NL: usize, const NL: usize,
    const LEN_VAR_NL: usize,
>Circuit<T, LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VAR, LEN_N_NL, LEN_NL, NL, LEN_VAR_NL>
where
    T: Model<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VAR, LEN_N_NL, LEN_NL, NL, LEN_VAR_NL>
{
    pub fn new(sample_rate: f64, oversampling: f64) -> Self {
        let mut mna = MnaState2::INIT;
        let model = T::new(sample_rate, oversampling);
        model.build_linear_state(&mut mna);

        Self {
            model,
            mna,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64, oversampling: f64) {
        self.model.set_sample_rate(sample_rate, oversampling);
        self.model.build_linear_state(&mut self.mna);
    }

    pub fn update_pot(&mut self, f: impl FnOnce(&mut T, &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VAR, LEN_N_NL, LEN_NL, NL, LEN_VAR_NL>, f64), scale: f64) {
        f(&mut self.model, &mut self.mna, scale)
    }

    pub fn toggle_switch(&mut self, f: impl FnOnce(&mut T, &mut MnaState2<LEN_A, NODES, LEN_BC, EXTRA, LEN_D, SWITCHES, LEN_N_VAR, LEN_VAR, VAR, LEN_N_NL, LEN_NL, NL, LEN_VAR_NL>, bool), active: bool) {
        f(&mut self.model, &mut self.mna, active)
    }

    pub fn process(&mut self, sample: f64) -> f64 {
        self.model.process(&mut self.mna, sample)
    }
}

#[macro_export]
macro_rules! define_state {
    (
        $state:ident, $circuit:ident, $inner:ident,
        $nodes:expr, $vs:expr, $switches:expr,
        $num_nl:expr, $num_pot:expr, $num_vari_resistor:expr
    ) => {
        const EXTRA: usize = $vs + $switches;
        const NUM_NL_2: usize = $num_nl * 2;
        const NUM_VAR: usize = $num_pot * 2 + $num_vari_resistor;

        const LEN_A: usize = $nodes * $nodes;
        const LEN_BC: usize = $nodes * EXTRA;
        const LEN_D: usize = EXTRA * EXTRA;
        const LEN_VAR: usize = NUM_VAR * NUM_VAR;
        const LEN_N_VAR: usize = $nodes * NUM_VAR;
        const LEN_NL: usize = NUM_NL_2 * NUM_NL_2;
        const LEN_N_NL: usize = $nodes * NUM_NL_2;
        const LEN_VAR_NL: usize = NUM_VAR * NUM_NL_2;

        type $state = MnaState2<
            LEN_A, $nodes,
            LEN_BC, EXTRA,
            LEN_D, $switches,
            LEN_N_VAR, LEN_VAR, NUM_VAR,
            LEN_N_NL, LEN_NL, NUM_NL_2,
            LEN_VAR_NL,
        >;

        pub type $circuit = Circuit<
            $inner,
            LEN_A, $nodes,
            LEN_BC, EXTRA,
            LEN_D, $switches,
            LEN_N_VAR, LEN_VAR, NUM_VAR,
            LEN_N_NL, LEN_NL, NUM_NL_2,
            LEN_VAR_NL,
        >;
    };
}
