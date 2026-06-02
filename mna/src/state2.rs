#[cfg(target_feature = "neon")]
use std::arch::aarch64::*;
use math::heap::heap_matrix::HeapMatrix;
use math::heap::heap_matrix::HeapVector;
use math::heap::heap_lu::HeapLU;
use math::heap::heap_woodbury::HeapWoodbury;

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
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> {
    a0: HeapMatrix<NODES>,
    a: HeapWoodbury<NODES, NUM_NL>,
    b: HeapMatrix<NODES, EXTRA>,
    c: HeapMatrix<EXTRA, NODES>,
    d: HeapMatrix<EXTRA>,

    a_inv_b: HeapMatrix<NODES, EXTRA>,
    schur: HeapLU<EXTRA>,

    x: HeapVector<NODES>,
    y: HeapVector<EXTRA>,
    p: HeapVector<NODES>,
    p_nl: HeapVector<NODES>,
    q: HeapVector<EXTRA>,

    prev_x: HeapVector<NODES>,
    prev_y: HeapVector<EXTRA>,

    z_identity: HeapVector<NUM_X>,
    nx: HeapMatrix<NUM_X, NODES>,
    nx_t: HeapMatrix<NODES, NUM_X>,
    gx: HeapMatrix<NUM_X>,
    z_state: HeapVector<NUM_X>,
    vx: HeapVector<NUM_X>,
    tmp_z_state: HeapVector<NUM_X>,
    tmp_nx_t_gx: HeapMatrix<NODES, NUM_X>,

    tmp_x1: HeapMatrix<NODES, EXTRA>,
    tmp_v_ab: HeapMatrix<NUM_NL, EXTRA>,
    tmp_m_v_ab: HeapMatrix<NUM_NL, EXTRA>,

    a_inv_p: HeapVector<NODES>,
    tmp_q_ca_inv_p: HeapVector<EXTRA>,

    base_sample_rate: f64,
    oversampled_sample_rate: f64,
    num_cap: usize,

    #[cfg(feature = "stats")]
    pub stats: Stats
}

pub trait Model<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> {
    fn new() -> Self;
    fn build_constant_state(&self, builder: &mut ConstantStateBuilder<'_, NODES, EXTRA, SWITCHES, NUM_NL>);
    fn build_reactive_state(&self, builder: &mut ReactiveBuilder<'_, NODES, EXTRA, SWITCHES, NUM_NL, NUM_X>);
    fn build_variables(&self, builder: &mut VariablesBuilder<'_, NODES, EXTRA, SWITCHES, NUM_NL>);
    fn stamp_non_linear(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_NL, NUM_X>);
    fn process(&mut self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_NL, NUM_X>, v_in: f64) -> f64;
}

// ================================================================
// State
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_NL, NUM_X> {
    pub fn init(sample_rate: f64, oversampling: f64) -> Self {
        Self {
            a0: HeapMatrix::zero(),
            a: HeapWoodbury::new(),
            b: HeapMatrix::zero(),
            c: HeapMatrix::zero(),
            d: HeapMatrix::zero(),

            a_inv_b: HeapMatrix::zero(),
            schur: HeapLU::new(),

            x: HeapVector::zero(),
            y: HeapVector::zero(),
            p: HeapVector::zero(),
            p_nl: HeapVector::zero(),
            q: HeapVector::zero(),

            prev_x: HeapVector::zero(),
            prev_y: HeapVector::zero(),

            z_identity: HeapVector::zero(),
            nx: HeapMatrix::zero(),
            nx_t: HeapMatrix::zero(),
            gx: HeapMatrix::zero(),
            z_state: HeapVector::zero(),
            vx: HeapVector::zero(),
            tmp_z_state: HeapVector::zero(),
            tmp_nx_t_gx: HeapMatrix::zero(),

            tmp_x1: HeapMatrix::zero(),
            tmp_v_ab: HeapMatrix::zero(),
            tmp_m_v_ab: HeapMatrix::zero(),

            a_inv_p: HeapVector::zero(),
            tmp_q_ca_inv_p: HeapVector::zero(),

            base_sample_rate: sample_rate,
            oversampled_sample_rate: sample_rate * oversampling,
            num_cap: 0,

            #[cfg(feature = "stats")]
            stats: Stats::DEFAULT,
        }
    }

    /// # Schur
    /// S⁻¹ = (D - CA⁻¹B)⁻¹
    /// make sure:
    /// - a is already factorized,
    /// - b, c, d are already initialized
    fn compute_schur(&mut self) -> bool {
        self.a.solve_mat_into(
            &self.b,
            &mut self.a_inv_b,
            &mut self.tmp_x1,
            &mut self.tmp_v_ab,
            &mut self.tmp_m_v_ab,
        );
        self.c.sub_mat_mul_into(&self.a_inv_b, &self.d, &mut self.schur.matrix);
        self.schur.factorize()
    }

    fn reset(&mut self) {
        self.x.reset();
        self.y.reset();
    }

    pub fn solve_unknown(&mut self) {
        self.a.solve_vec_into(&self.p_nl, &mut self.a_inv_p);
        self.c.sub_mat_vec_mul_into(&self.a_inv_p, &self.q, &mut self.tmp_q_ca_inv_p);
        self.schur.solve_vec(&self.tmp_q_ca_inv_p, &mut self.y);
        self.a_inv_b.sub_mat_vec_mul_into(&self.y, &self.a_inv_p, &mut self.x);
    }

    pub fn get_voltage(&self, node: usize) -> f64 {
        self.x[node]
    }

    fn set_sample_rate(&mut self, sample_rate: f64, oversampling: f64) {
        // c = 2.0 * c * sample_rate -> * new/old
        // l = 1.0 / (2.0 * l * sample_rate) * old/new

        let old_fs = self.oversampled_sample_rate;
        self.base_sample_rate = sample_rate;
        self.oversampled_sample_rate = sample_rate * oversampling;

        let c_fs = self.oversampled_sample_rate / old_fs;
        for i in 0..self.num_cap {
            self.gx[i * NUM_X + i] *= c_fs;
        }

        let l_fs = old_fs / self.oversampled_sample_rate;
        for i in self.num_cap..NUM_X {
            self.gx[i * NUM_X + i] *= l_fs;
        }

        self.nx_t.mat_mul_into(&self.gx, &mut self.tmp_nx_t_gx);
        self.tmp_nx_t_gx.mat_mul_into(&self.nx, &mut self.a.a_inv.matrix);
        self.a.a_inv.matrix.add_from_slice(self.a0.as_slice());
    }
}

// ================================================================
// Stamp_linear_state
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_NL, NUM_X> {
    pub fn stamp_resistor(&mut self, n1: usize, n2: usize, r: f64) {
        let g = r.recip();
        self.a[n1 * NODES + n1] += g;
        self.a[n1 * NODES + n2] -= g;
        self.a[n2 * NODES + n1] -= g;
        self.a[n2 * NODES + n2] += g;
    }

    pub fn stamp_resistor_grounded(&mut self, node: usize, r: f64) {
        let g = r.recip();
        self.a[node * NODES + node] += g;
    }

    pub fn set_resistor_state(&mut self, src: &[f64]) {
        self.a0.data.copy_from_slice(src);
        self.a.a_inv.matrix.add_from_slice(src);
    }

    pub fn stamp_voltage_source_incident(&mut self, node: usize, idx: usize) {
        let idx = idx + SWITCHES;
        self.b[node * EXTRA + idx] = 1.0;
        self.c[idx * NODES + node] = 1.0;
    }
}

// ================================================================
// Builders
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_NL, NUM_X> {
    fn constant_state_builder(&mut self)
    -> ConstantStateBuilder<'_, NODES, EXTRA, SWITCHES, NUM_NL> {
        ConstantStateBuilder {
            a: &mut self.a0,
            b: &mut self.b,
            c: &mut self.c,
            q: &mut self.q,
            v_nl: &mut self.a.v,
            u_nl: &mut self.a.u,
            num_nl: 0,
        }
    }

    fn reactive_builder(&mut self)
    -> ReactiveBuilder<'_, NODES, EXTRA, SWITCHES, NUM_NL, NUM_X> {
        ReactiveBuilder {
            a: &mut self.a,
            z_identity: &mut self.z_identity,
            nx: &mut self.nx,
            nx_t: &mut self.nx_t,
            gx: &mut self.gx,
            oversampled_sample_rate: self.oversampled_sample_rate,
            num_c: 0,
            num_l: NUM_X,
        }
    }

    fn variables_builder(&mut self)
    -> VariablesBuilder<'_, NODES, EXTRA, SWITCHES, NUM_NL> {
        VariablesBuilder {
            a: &mut self.a,
            b: &mut self.b,
            c: &mut self.c,
            d: &mut self.d,
            num_switch: 0,
        }
    }
}

// ================================================================
// Stamp NL-jacobian
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_NL, NUM_X> {
    pub fn stamp_nl_conductance(&mut self, g_grid: f64, g_plate: f64, g_m: f64, idx: usize) {
        let offset0 = idx * 2;
        let offset1 = offset0 + 1;

        self.a.c_inv[offset0 * NUM_NL + offset0] = 1.0/g_grid;
        self.a.c_inv[offset1 * NUM_NL + offset0] = -g_m/(g_grid * g_plate);
        self.a.c_inv[offset1 * NUM_NL + offset1] = 1.0/g_plate;
    }
}

// ================================================================
// Stamp lhs
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_NL, NUM_X> {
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
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_NL, NUM_X> {
    pub fn set_input(&mut self, idx: usize, v_in: f64) {
        let idx = idx + SWITCHES;
        self.q[idx] = v_in;
    }

    pub fn stamp_current_source(&mut self, n_1: usize, n_2: usize, i: f64) {
        self.p_nl[n_1] -= i;
        self.p_nl[n_2] += i;
    }

    pub fn stamp_current_source_grounded(&mut self, n_0: usize, i: f64) {
        self.p_nl[n_0] -= i;
    }

    fn stamp_z_state(&mut self) {
        self.nx_t.mat_vec_mul_into(&self.z_state, &mut self.p);
    }

    /// z is diagonal of 1.0 for c, and -1.0 for l
    /// z_state =  2.0 * (2.0 * c * sample_rate) * v - z_state;
    /// z_state = -2.0 / (2.0 * l * sample_rate) * v + z_state
    fn update_z_state(&mut self) {
        // v = nx * x
        // new = 2.0 * gx * v - z_state
        // z_state = z * (2 * gx * v - z_state)
        self.nx.mat_vec_mul_scalar_into(&self.x, 2.0, &mut self.vx);
        self.gx.mat_vec_mul_sub_into(&self.vx, &self.z_state, &mut self.tmp_z_state);
        self.z_identity.vec_s_mul(&self.tmp_z_state, &mut self.z_state);
    }
}

// ================================================================
// Newton-raphson solver
// ================================================================

const MAX_ITER: usize = 10;

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_NL, NUM_X> {
    /// Newton-raphson solver
    pub fn solve<T>(&mut self, model: &T)
    where
        T: Model<NODES, EXTRA, SWITCHES, NUM_NL, NUM_X>
    {
        if self.a.is_dirty {
            if !self.a.factorize() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }
            if !self.compute_schur() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed3();
                return;
            }
            self.a.is_dirty = false;
        }

        self.stamp_z_state();

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);

            self.prev_x.copy_all(&self.x);
            self.p_nl.copy_all(&self.p);
            model.stamp_non_linear(self);

            if !self.a.factorize() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }
            // if !self.compute_schur() {
            //     self.reset();
            //     #[cfg(feature = "stats")] self.stats.failed3();
            //     return;
            // }

            self.prev_y.copy_all(&self.y);
            self.solve_unknown();

            let y_converged = convergence_check(&self.y, &self.prev_y);
            let x_converged = convergence_check(&self.x, &self.prev_x);

            if x_converged & y_converged {
                #[cfg(feature = "stats")] self.stats.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] self.stats.diverged();
    }
}

#[inline]
#[cfg(target_feature = "neon")]
fn convergence_check<const EXTRA: usize>(new: &HeapVector<EXTRA>, prev: &HeapVector<EXTRA>) -> bool {
    const RELATIVE_TOLERANCE: f64 = 1e-2;
    const ABSOLUTE_TOLERANCE: f64 = 1e-4;

    let mut d_acc0 = unsafe { vdupq_n_f64(-1.0) };
    let mut d_acc1 = unsafe { vdupq_n_f64(-1.0) };
    let mut n_acc0 = unsafe { vdupq_n_f64(-1.0) };
    let mut n_acc1 = unsafe { vdupq_n_f64(-1.0) };

    let mut j = 0;
    while j + 4 <= EXTRA {
        unsafe {
            let sx_v = vld1q_f64_x2(prev.data.as_ptr().add(j));
            let nx_v = vld1q_f64_x2(new.data.as_ptr().add(j));
            let dx_v = float64x2x2_t(
                vabsq_f64(vsubq_f64(nx_v.0, sx_v.0)),
                vabsq_f64(vsubq_f64(nx_v.1, sx_v.1)),
            );

            d_acc0 = vmaxnmq_f64(dx_v.0, dx_v.0);
            d_acc1 = vmaxnmq_f64(dx_v.1, dx_v.1);
            n_acc0 = vmaxnmq_f64(nx_v.0, nx_v.0);
            n_acc1 = vmaxnmq_f64(nx_v.1, nx_v.1);
        }
        j += 4;
    }

    let mut d_acc = unsafe { vmaxnmq_f64(d_acc0, d_acc1) };
    let mut n_acc = unsafe { vmaxnmq_f64(n_acc0, n_acc1) };

    while j + 2 <= EXTRA {
        unsafe {
            let sx_v = vld1q_f64(prev.data.as_ptr().add(j));
            let nx_v = vld1q_f64(new.data.as_ptr().add(j));
            let dx_v = vabsq_f64(vsubq_f64(nx_v, sx_v));

            d_acc = vmaxnmq_f64(dx_v, dx_v);
            n_acc = vmaxnmq_f64(nx_v, nx_v);
        }
        j += 2;
    }

    let mut delta_max = unsafe { vmaxvq_f64(d_acc) };
    let mut val_max = unsafe { vmaxvq_f64(n_acc) };

    if j < EXTRA {
        let nx = new[j];
        let d = nx - prev[j];
        delta_max = delta_max.max(d);
        val_max = val_max.max(nx);
    }

    delta_max < val_max * RELATIVE_TOLERANCE || delta_max < ABSOLUTE_TOLERANCE
}

#[inline]
#[cfg(not(target_feature = "neon"))]
fn convergence_check<const EXTRA: usize>(new: &HeapVector<EXTRA>, prev: &HeapVector<EXTRA>) -> bool {
    const RELATIVE_TOLERANCE: f64 = 1e-4;
    const ABSOLUTE_TOLERANCE: f64 = 1e-6;

    let mut delta_max = -1.0;
    let mut val_max = -1.0;

    new.iter().zip(prev.iter()).for_each(|(n, p)| {
        let d = n - p;
        delta_max = d.max(delta_max);
        val_max = n.max(val_max)
    });

    delta_max < val_max * RELATIVE_TOLERANCE || delta_max < ABSOLUTE_TOLERANCE
}

// ================================================================
// Constant State Builder
// ================================================================

pub struct ConstantStateBuilder<
    'a,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> {
    a: &'a mut HeapMatrix<NODES>,
    b: &'a mut HeapMatrix<NODES, EXTRA>,
    c: &'a mut HeapMatrix<EXTRA, NODES>,
    q: &'a mut HeapVector<EXTRA>,
    v_nl: &'a mut HeapMatrix<NUM_NL, NODES>,
    u_nl: &'a mut HeapMatrix<NODES, NUM_NL>,

    num_nl: usize,
}

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> ConstantStateBuilder<'_, NODES, EXTRA, SWITCHES, NUM_NL> {
    pub fn stamp_voltage_source_incident(&mut self, node: usize, idx: usize) -> &mut Self {
        let idx = idx + SWITCHES;
        self.b[node * EXTRA + idx] = 1.0;
        self.c[idx * NODES + node] = 1.0;
        self
    }

    pub fn set_power_supply(&mut self, idx: usize, v: f64) -> &mut Self {
        self.q[idx + SWITCHES] = v;
        self
    }

    /// Use this to add the resistors one-by-one,
    /// or you can use [`set_resistor_state`](Self::set_resistor_state),
    /// to add them in one go
    pub fn stamp_resistor(&mut self, n1: usize, n2: usize, r: f64) -> &mut Self {
        let g = r.recip();
        self.a[n1 * NODES + n1] += g;
        self.a[n1 * NODES + n2] -= g;
        self.a[n2 * NODES + n1] -= g;
        self.a[n2 * NODES + n2] += g;
        self
    }

    /// Use this to add the resistors one-by-one,
    /// or you can use [`set_resistor_state`](Self::set_resistor_state),
    /// to add them in one go
    pub fn stamp_resistor_grounded(&mut self, node: usize, r: f64) -> &mut Self {
        let g = r.recip();
        self.a[node * NODES + node] += g;
        self
    }

    /// Use this to automatically add all the resistors in one go,
    /// or you can use [`stamp_resistor`](Self::stamp_resistor) and [`stamp_resistor_grounded`](Self::stamp_resistor_grounded),
    /// to add them one-by-one
    pub fn set_resistor_state(&mut self, src: &[f64]) -> &mut Self {
        self.a.data.copy_from_slice(src);
        self
    }

    pub fn stamp_non_linear_incident(&mut self, n_g: usize, n_p: usize, n_k: usize) -> &mut Self {
        let offset_0 = self.num_nl * NODES;
        let offset_1 = (self.num_nl + 1) * NODES;

        self.v_nl[offset_0 + n_g] = 1.0;
        self.v_nl[offset_0 + n_k] = -1.0;
        self.v_nl[offset_1 + n_p] = 1.0;
        self.v_nl[offset_1 + n_k] = -1.0;

        let idx_0 = self.num_nl;
        let idx_1 = self.num_nl + 1;

        self.u_nl[n_g * NUM_NL + idx_0] = 1.0;
        self.u_nl[n_k * NUM_NL + idx_0] = -1.0;
        self.u_nl[n_p * NUM_NL + idx_1] = 1.0;
        self.u_nl[n_k * NUM_NL + idx_1] = -1.0;

        self.num_nl += 2;
        self
    }

    pub fn stamp_non_linear_incident_grounded(&mut self, n_g: usize, n_p: usize) -> &mut Self {
        let offset_0 = self.num_nl * NODES;
        let offset_1 = (self.num_nl + 1) * NODES;

        self.v_nl[offset_0 + n_g] = 1.0;
        self.v_nl[offset_1 + n_p] = 1.0;

        let idx_0 = self.num_nl;
        let idx_1 = self.num_nl + 1;

        self.u_nl[n_g * NUM_NL + idx_0] = 1.0;
        self.u_nl[n_p * NUM_NL + idx_1] = 1.0;

        self.num_nl += 2;
        self
    }

    pub fn finish(&mut self) {}
}

// ================================================================
// Reactive Builder
// ================================================================

pub struct ReactiveBuilder<
    'a,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> {
    a: &'a mut HeapWoodbury<NODES, NUM_NL>,
    z_identity: &'a mut HeapVector<NUM_X>,
    nx: &'a mut HeapMatrix<NUM_X, NODES>,
    nx_t: &'a mut HeapMatrix<NODES, NUM_X>,
    gx: &'a mut HeapMatrix<NUM_X>,

    oversampled_sample_rate: f64,
    num_c: usize,
    num_l: usize,
}

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> ReactiveBuilder<'_, NODES, EXTRA, SWITCHES, NUM_NL, NUM_X> {
    pub fn stamp_capacitor(&mut self, n1: usize, n2: usize, c: f64) -> &mut Self {
        let g = 2.0 * self.oversampled_sample_rate * c;
        self.a[n1 * NODES + n1] += g;
        self.a[n1 * NODES + n2] -= g;
        self.a[n2 * NODES + n1] -= g;
        self.a[n2 * NODES + n2] += g;

        self.z_identity[self.num_c] = 1.0;
        self.gx[self.num_c * NUM_X + self.num_c] = g;

        let offset = self.num_c * NODES;

        self.nx[offset + n1] = 1.0;
        self.nx[offset + n2] = -1.0;

        self.nx_t[n1 * NUM_X + self.num_c] = 1.0;
        self.nx_t[n2 * NUM_X + self.num_c] = -1.0;

        self.num_c += 1;
        self
    }

    pub fn stamp_capacitor_grounded(&mut self, node: usize, c: f64) -> &mut Self {
        let g = 2.0 * self.oversampled_sample_rate * c;
        self.a[node * NODES + node] += g;

        self.z_identity[self.num_c] = 1.0;
        self.gx[self.num_c * NUM_X + self.num_c] = g;

        self.nx[self.num_c * NODES + node] = 1.0;
        self.nx_t[node * NUM_X + self.num_c] = 1.0;

        self.num_c += 1;
        self
    }

    pub fn stamp_inductor(&mut self, n1: usize, n2: usize, l: f64) -> &mut Self {
        let g = 1.0 / (2.0 * self.oversampled_sample_rate * l);
        self.a[n1 * NODES + n1] += g;
        self.a[n1 * NODES + n2] -= g;
        self.a[n2 * NODES + n1] -= g;
        self.a[n2 * NODES + n2] += g;

        self.num_l -= 1;
        self.z_identity[self.num_l] = -1.0;
        self.gx[self.num_l * NUM_X + self.num_l] = g;

        let offset = self.num_l * NODES;

        self.nx[offset + n1] = 1.0;
        self.nx[offset + n2] = -1.0;

        self.nx_t[n1 * NUM_X + self.num_l] = 1.0;
        self.nx_t[n2 * NUM_X + self.num_l] = -1.0;

        self
    }

    pub fn stamp_inductor_grounded(&mut self, node: usize, l: f64) -> &mut Self {
        let g = 1.0 / (2.0 * self.oversampled_sample_rate * l);
        self.a[node * NODES + node] += g;

        self.num_l -= 1;
        self.z_identity[self.num_l] = -1.0;
        self.gx[self.num_l * NUM_X + self.num_l] = g;

        self.nx[self.num_l * NODES + node] = 1.0;
        self.nx_t[node * NUM_X + self.num_l] = 1.0;

        self
    }

    pub fn finish(&mut self) {}
}

// ===================================================================
// Variables Builder (Switches, Pots, VariResistors, Input Incidents)
// ===================================================================

pub struct VariablesBuilder<
    'a,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> {
    a: &'a mut HeapWoodbury<NODES, NUM_NL>,
    b: &'a mut HeapMatrix<NODES, EXTRA>,
    c: &'a mut HeapMatrix<EXTRA, NODES>,
    d: &'a mut HeapMatrix<EXTRA>,
    num_switch: usize,
}

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> VariablesBuilder<'_, NODES, EXTRA, SWITCHES, NUM_NL> {
    pub fn stamp_switch_ideal(&mut self, n_1: usize, n_2: usize, closed: bool) -> &mut Self {
        let p = closed as u8 as f64;

        let idx = self.num_switch;
        let offset = idx * NODES;

        self.c[offset + n_1] = p;
        self.c[offset + n_2] = -p;
        self.d[idx * EXTRA + idx] = 1.0 - p;

        self.b[n_1 * EXTRA + idx] = 1.0;
        self.b[n_2 * EXTRA + idx] = -1.0;

        self.num_switch += 1;
        self
    }

    pub fn stamp_switch_ideal_grounded(&mut self, n_0: usize, closed: bool) -> &mut Self {
        let p = closed as u8 as f64;
        let idx = self.num_switch;

        self.c[idx * NODES + n_0] = p;
        self.d[idx * EXTRA + idx] = 1.0 - p;

        self.b[n_0 * EXTRA + idx] = 1.0;

        self.num_switch += 1;
        self
    }

    pub fn stamp_potentiometer(
        &mut self,
        n_top: usize,
        n_mid: usize,
        n_bot: usize,
        g_top: f64,
        g_bot: f64,
    ) -> &mut Self {
        self.a[n_top * NODES + n_top] += g_top;
        self.a[n_top * NODES + n_mid] -= g_top;
        self.a[n_mid * NODES + n_top] -= g_top;
        self.a[n_mid * NODES + n_mid] += g_top;

        self.a[n_mid * NODES + n_mid] += g_bot;
        self.a[n_mid * NODES + n_bot] -= g_bot;
        self.a[n_bot * NODES + n_mid] -= g_bot;
        self.a[n_bot * NODES + n_bot] += g_bot;

        self
    }

    pub fn stamp_potentiometer_grounded(
        &mut self,
        n_top: usize,
        n_mid: usize,
        g_top: f64,
        g_bot: f64
    ) -> &mut Self {
        self.a[n_top * NODES + n_top] += g_top;
        self.a[n_top * NODES + n_mid] -= g_top;
        self.a[n_mid * NODES + n_top] -= g_top;
        self.a[n_mid * NODES + n_mid] += g_top;

        self.a[n_mid * NODES + n_mid] += g_bot;
        self
    }

    pub fn stamp_var_resistor(&mut self, n1: usize, n2: usize, g: f64) -> &mut Self {
        self.a[n1 * NODES + n1] += g;
        self.a[n1 * NODES + n2] -= g;
        self.a[n2 * NODES + n1] -= g;
        self.a[n2 * NODES + n2] += g;
        self
    }

    pub fn stamp_var_resistor_grounded(&mut self, node: usize, g: f64) -> &mut Self {
        self.a[node * NODES + node] += g;
        self
    }

    pub fn finish(&mut self) {}
}

// ================================================================
// Circuit Wrapper
// ================================================================

pub struct Circuit<
    T,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> {
    pub model: T,
    pub mna: MnaState2<NODES, EXTRA, SWITCHES, NUM_NL, NUM_X>
}

impl<
    T,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
>Circuit<T, NODES, EXTRA, SWITCHES, NUM_NL, NUM_X>
where
    T: Model<NODES, EXTRA, SWITCHES, NUM_NL, NUM_X>
{
    pub fn new(sample_rate: f64, oversampling: f64) -> Self {
        let mut mna = MnaState2::init(sample_rate, oversampling);
        let model = T::new();

        let mut constant_state_builder = mna.constant_state_builder();
        model.build_constant_state(&mut constant_state_builder);
        mna.a.a_inv.matrix.copy_all(&mna.a0);

        let mut reactive_builder = mna.reactive_builder();
        model.build_reactive_state(&mut reactive_builder);
        mna.num_cap = reactive_builder.num_c;

        let mut variables_builder = mna.variables_builder();
        model.build_variables(&mut variables_builder);

        if !mna.a.finish_preparation() {
            panic!("Linear State is singular")
        }

        Self {
            model,
            mna,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64, oversampling: f64) {
        self.mna.set_sample_rate(sample_rate, oversampling);

        if !self.mna.a.finish_preparation() {
            panic!("Linear State is singular")
        }
    }

    pub fn update_pot(&mut self, f: impl FnOnce(&mut T, f64), scale: f64) {
        f(&mut self.model, scale);
    }

    pub fn toggle_switch(&mut self, f: impl FnOnce(&mut T, &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_NL, NUM_X>, bool), active: bool) {
        f(&mut self.model, &mut self.mna, active)
    }

    pub fn process(&mut self, sample: f64) -> f64 {
        let output = self.model.process(&mut self.mna, sample);
        self.mna.update_z_state();
        output
    }
}

// ================================================================
// Macro helper
// ================================================================

#[macro_export]
macro_rules! define_state {
    (
        $circuit:ident, $inner:ident,
        $nodes:expr, $vs:expr, $switches:expr,
        $num_nl:expr, $num_x:expr
    ) => {
        const EXTRA: usize = $vs + $switches;
        const NUM_NL: usize = $num_nl * 2;
        pub type $circuit = Circuit<$inner, $nodes, EXTRA, $switches, NUM_NL, $num_x>;
    };
}
