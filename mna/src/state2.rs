#[cfg(target_feature = "neon")]
use std::arch::aarch64::*;
use math::heap::heap_matrix::HeapMatrix;
use math::heap::heap_matrix::HeapVector;
use math::heap::heap_lu::HeapLU;
use math::heap::heap_woodbury::HeapWoodburyPartitioned;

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
    const NUM_VAR: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> {
    a: HeapWoodburyPartitioned<NODES, NUM_VAR, NUM_NL>,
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

    z_identity: HeapMatrix<NUM_X>,
    nx: HeapMatrix<NUM_X, NODES>,
    nx_t: HeapMatrix<NODES, NUM_X>,
    gx2: HeapMatrix<NUM_X>,
    z_state: HeapVector<NUM_X>,
    vx: HeapVector<NUM_X>,
    tmp_z_state: HeapVector<NUM_X>,
    tmp_nx_t_gx2: HeapMatrix<NODES, NUM_X>,

    tmp_x0_1: HeapMatrix<NODES, EXTRA>,
    tmp_x0_2: HeapMatrix<NODES, EXTRA>,
    tmp_x1: HeapMatrix<NUM_VAR, EXTRA>,
    tmp_x2: HeapMatrix<NUM_NL, EXTRA>,
    tmp_b1: HeapMatrix<NUM_VAR, EXTRA>,
    tmp_b2: HeapMatrix<NUM_NL, EXTRA>,
    tmp_w: HeapMatrix<NUM_VAR, EXTRA>,

    a_inv_p: HeapVector<NODES>,
    tmp_extra: HeapVector<EXTRA>,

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
    const NUM_VAR: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> {
    fn new() -> Self;
    fn set_constant_input_state(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>);
    fn build_resistor_state(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>);
    fn build_reactive_state(&self, builder: &mut ReactiveBuilder<'_, NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>);
    fn build_variables(&self, builder: &mut VariablesBuilder<'_, NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL>);
    fn stamp_non_linear(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>);
    fn process(&mut self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, v_in: f64) -> f64;
}

// ================================================================
// State
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_VAR: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X> {
    pub fn init(sample_rate: f64, oversampling: f64) -> Self {
        Self {
            a: HeapWoodburyPartitioned::new(),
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

            z_identity: HeapMatrix::identity(),
            nx: HeapMatrix::zero(),
            nx_t: HeapMatrix::zero(),
            gx2: HeapMatrix::zero(),
            z_state: HeapVector::zero(),
            vx: HeapVector::zero(),
            tmp_z_state: HeapVector::zero(),
            tmp_nx_t_gx2: HeapMatrix::zero(),

            tmp_x0_1: HeapMatrix::zero(),
            tmp_x0_2: HeapMatrix::zero(),
            tmp_x1: HeapMatrix::zero(),
            tmp_x2: HeapMatrix::zero(),
            tmp_b1: HeapMatrix::zero(),
            tmp_b2: HeapMatrix::zero(),
            tmp_w: HeapMatrix::zero(),

            a_inv_p: HeapVector::zero(),
            tmp_extra: HeapVector::zero(),

            base_sample_rate: sample_rate,
            oversampled_sample_rate: sample_rate * oversampling,
            num_cap: 0,

            #[cfg(feature = "stats")]
            stats: Stats::DEFAULT,
        }
    }

    pub fn update_variable_state(&mut self, val: f64, offset: usize) {
        self.a.update_c1_inv(val, offset);
    }

    /// # Schur
    /// S⁻¹ = (D - CA⁻¹B)⁻¹
    /// make sure:
    /// - a is already factorized,
    /// - b, c, d are already initialized
    fn initialize_schur(&mut self) -> bool {
        self.a.solve_mat_into(
            &self.b,
            &mut self.tmp_x0_1,
            &mut self.tmp_x0_2,
            &mut self.tmp_x1,
            &mut self.tmp_x2,
            &mut self.tmp_b1,
            &mut self.tmp_b2,
            &mut self.tmp_w,
            &mut self.a_inv_b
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
        self.c.sub_mat_vec_mul_into(&self.a_inv_p, &self.q, &mut self.tmp_extra);
        self.schur.solve_vec(&self.tmp_extra, &mut self.y);
        self.a_inv_b.sub_mat_vec_mul_into(&self.y, &self.a_inv_p, &mut self.x);
    }

    pub fn get_voltage(&self, node: usize) -> f64 {
        self.x[node]
    }

    fn set_sample_rate(&mut self, sample_rate: f64, oversampling: f64) {
        let old_fs = self.oversampled_sample_rate;
        self.base_sample_rate = sample_rate;
        self.oversampled_sample_rate = sample_rate * oversampling;

        let c_fs = self.oversampled_sample_rate / old_fs / 2.0;
        for i in 0..self.num_cap {
            self.gx2[i * NUM_X + i] *= c_fs;
        }

        let l_fs = old_fs / self.oversampled_sample_rate / 2.0;
        for i in self.num_cap..NUM_X {
            self.gx2[i * NUM_X + i] *= l_fs;
        }

        self.nx_t.mat_mul_into(&self.gx2, &mut self.tmp_nx_t_gx2);
        self.tmp_nx_t_gx2.mat_mul_into(&self.nx, &mut self.a.a0.matrix);

        for i in 0..NUM_X {
            self.gx2[i * NUM_X + i] *= 2.0
        }
    }
}

// ================================================================
// Stamp_linear_state
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_VAR: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X> {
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
        self.a.a0.matrix.add_from_slice(src);
    }

    pub fn stamp_voltage_source_incident(&mut self, node: usize, idx: usize) {
        let idx = idx + SWITCHES;
        self.b[node * EXTRA + idx] = 1.0;
        self.c[idx * NODES + node] = 1.0;
    }

    pub fn reactive_builder(&mut self)
    -> ReactiveBuilder<'_, NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X> {
        ReactiveBuilder {
            a: &mut self.a,
            z_identity: &mut self.z_identity,
            nx: &mut self.nx,
            nx_t: &mut self.nx_t,
            gx2: &mut self.gx2,
            oversampled_sample_rate: self.oversampled_sample_rate,
            num_x: 0,
            num_cap: 0,
        }
    }

    pub fn variables_builder(&mut self)
    -> VariablesBuilder<'_, NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL> {
        VariablesBuilder {
            a: &mut self.a,
            b: &mut self.b,
            c: &mut self.c,
            d: &mut self.d,
            num_pot: 0,
            num_switch: 0,
            num_nl: 0,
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
    const NUM_VAR: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X> {
    pub fn stamp_nl_conductance(&mut self, g_grid: f64, g_plate: f64, g_m: f64, idx: usize) {
        let offset = idx * 2;

        self.a.c2_inv[offset * NUM_NL + offset] = 1.0/g_grid;
        self.a.c2_inv[(offset + 1) * NUM_NL + offset] = -g_m/(g_grid * g_plate);
        self.a.c2_inv[(offset + 1) * NUM_NL + (offset + 1)] = 1.0/g_plate;
    }
}

// ================================================================
// Stamp lhs
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_VAR: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X> {
    pub fn stamp_switch_ideal(&mut self, n_1: usize, n_2: usize, idx: usize, closed: bool) {
        let p = closed as u8 as f64;

        self.c[idx * NODES + n_1] = p;
        self.c[idx * NODES + n_2] = -p;
        self.d[idx * EXTRA + idx] = 1.0 - p;

        self.b[n_1 * EXTRA + idx] = 1.0;
        self.b[n_2 * EXTRA + idx] = -1.0;
    }

    pub fn stamp_switch_ideal_grounded(&mut self, n_0: usize, idx: usize, closed: bool) {
        let p = closed as u8 as f64;

        self.c[idx * NODES + n_0] = p;
        self.d[idx * EXTRA + idx] = 1.0 - p;

        self.b[n_0 * EXTRA + idx] = 1.0;
    }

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
    const NUM_VAR: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X> {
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
        self.nx.mat_vec_mul_into(&self.x, &mut self.vx);
        self.gx2.mat_vec_mul_sub_into(&self.vx, &self.z_state, &mut self.tmp_z_state);
        self.z_identity.mat_vec_mul_into(&self.tmp_z_state, &mut self.z_state);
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
    const NUM_VAR: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X> {
    /// Newton-raphson solver
    pub fn solve<T>(&mut self, model: &T)
    where
        T: Model<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>
    {
        if self.a.is_dirty {
            if !self.a.factorize1() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed1();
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

            if !self.a.factorize2() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }
            if !self.initialize_schur() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed3();
                return;
            }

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
    const RELATIVE_TOLERANCE: f64 = 1e-4;
    const ABSOLUTE_TOLERANCE: f64 = 1e-6;

    let mut d_acc0 = unsafe { vdupq_n_f64(0.0) };
    let mut d_acc1 = unsafe { vdupq_n_f64(0.0) };
    let mut n_acc0 = unsafe { vdupq_n_f64(0.0) };
    let mut n_acc1 = unsafe { vdupq_n_f64(0.0) };

    let mut j = 0;
    while j + 4 <= EXTRA {
        unsafe {
            let sx_v = vld1q_f64_x2(prev.data.as_ptr().add(j));
            let nx_v = vld1q_f64_x2(new.data.as_ptr().add(j));
            let dx_v = float64x2x2_t(
                vsubq_f64(nx_v.0, sx_v.0),
                vsubq_f64(nx_v.1, sx_v.1),
            );

            d_acc0 = vfmaq_f64(d_acc0, dx_v.0, dx_v.0);
            d_acc1 = vfmaq_f64(d_acc1, dx_v.1, dx_v.1);
            n_acc0 = vfmaq_f64(n_acc0, nx_v.0, nx_v.0);
            n_acc1 = vfmaq_f64(n_acc1, nx_v.1, nx_v.1);
        }
        j += 4;
    }

    let mut d_acc = unsafe { vaddq_f64(d_acc0, d_acc1) };
    let mut n_acc = unsafe { vaddq_f64(n_acc0, n_acc1) };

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

#[inline]
#[cfg(not(target_feature = "neon"))]
fn convergence_check<const EXTRA: usize>(new: &HeapVector<EXTRA>, prev: &HeapVector<EXTRA>) -> bool {
    const RELATIVE_TOLERANCE: f64 = 1e-4;
    const ABSOLUTE_TOLERANCE: f64 = 1e-6;

    let mut delta_norm = 0.0;
    let mut val_norm = 0.0;

    new.iter().zip(prev.iter()).for_each(|(n, p)| {
        let d = n - p;
        delta_norm += d * d;
        val_norm += n * n
    });

    delta_norm < val_norm * RELATIVE_TOLERANCE || delta_norm < ABSOLUTE_TOLERANCE
}

// ================================================================
// Reactive Builder
// ================================================================

pub struct ReactiveBuilder<
    'a,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_VAR: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> {
    a: &'a mut HeapWoodburyPartitioned<NODES, NUM_VAR, NUM_NL>,
    z_identity: &'a mut HeapMatrix<NUM_X>,
    nx: &'a mut HeapMatrix<NUM_X, NODES>,
    nx_t: &'a mut HeapMatrix<NODES, NUM_X>,
    gx2: &'a mut HeapMatrix<NUM_X>,

    oversampled_sample_rate: f64,
    num_x: usize,
    num_cap: usize,
}

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_VAR: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> ReactiveBuilder<'_, NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X> {
    #[inline]
    fn stamp(&mut self, n1: usize, n2: usize, g: f64, z: f64) {
        self.a[n1 * NODES + n1] += g;
        self.a[n1 * NODES + n2] -= g;
        self.a[n2 * NODES + n1] -= g;
        self.a[n2 * NODES + n2] += g;

        let diag_idx = self.num_x * NUM_X + self.num_x;

        self.z_identity[diag_idx] = z;
        self.gx2[diag_idx] = 2.0 * g;

        let offset = self.num_x * NODES;

        self.nx[offset + n1] = 1.0;
        self.nx[offset + n2] = -1.0;

        self.nx_t[n1 * NUM_X + self.num_x] = 1.0;
        self.nx_t[n2 * NUM_X + self.num_x] = -1.0;

        self.num_x += 1;
    }

    #[inline]
    fn stamp_grounded(&mut self, node: usize, g: f64, z: f64) -> &mut Self {
        self.a[node * NODES + node] += g;

        let diag_idx = self.num_x * NUM_X + self.num_x;
        self.z_identity[diag_idx] = z;
        self.gx2[diag_idx] = 2.0 * g;

        let offset = self.num_x * NODES;
        self.nx[offset + node] = 1.0;
        self.nx_t[node * NUM_X + self.num_x] = 1.0;

        self.num_x += 1;
        self
    }

    pub fn stamp_capacitor(&mut self, n1: usize, n2: usize, c: f64) -> &mut Self {
        let g = 2.0 * self.oversampled_sample_rate * c;
        self.stamp(n1, n2, g, 1.0);
        self.num_cap += 1;
        self
    }

    pub fn stamp_capacitor_grounded(&mut self, node: usize, c: f64) -> &mut Self {
        let g = 2.0 * self.oversampled_sample_rate * c;
        self.stamp_grounded(node, g, 1.0);
        self.num_cap += 1;
        self
    }

    pub fn stamp_inductor(&mut self, n1: usize, n2: usize, l: f64) -> &mut Self {
        let g = 1.0 / (2.0 * self.oversampled_sample_rate * l);
        self.stamp(n1, n2, g, -1.0);
        self
    }

    pub fn stamp_inductor_grounded(&mut self, node: usize, l: f64) -> &mut Self {
        let g = 1.0 / (2.0 * self.oversampled_sample_rate * l);
        self.stamp_grounded(node, g, -1.0);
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
    const NUM_VAR: usize,
    const NUM_NL: usize,
> {
    a: &'a mut HeapWoodburyPartitioned<NODES, NUM_VAR, NUM_NL>,
    b: &'a mut HeapMatrix<NODES, EXTRA>,
    c: &'a mut HeapMatrix<EXTRA, NODES>,
    d: &'a mut HeapMatrix<EXTRA>,
    num_pot: usize,
    num_switch: usize,
    num_nl: usize,
}

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_VAR: usize,
    const NUM_NL: usize,
> VariablesBuilder<'_, NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL> {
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

    pub fn stamp_pot_incident(
        &mut self,
        n_top: usize,
        n_mid: usize,
        n_bot: usize,
    ) -> &mut Self {
        let offset_0 = self.num_pot * NODES;
        let offset_1 = (self.num_pot + 1) * NODES;

        self.a.v1[offset_0 + n_top] = 1.0;
        self.a.v1[offset_0 + n_mid] = -1.0;
        self.a.v1[offset_1 + n_mid] = 1.0;
        self.a.v1[offset_1 + n_bot] = -1.0;

        self.num_pot += 2;
        self
    }

    pub fn stamp_pot_incident_grounded(&mut self, n_top: usize, n_mid: usize) -> &mut Self {
        let offset_0 = self.num_pot * NODES;
        let offset_1 = (self.num_pot + 1) * NODES;

        self.a.v1[offset_0 + n_top] = 1.0;
        self.a.v1[offset_0 + n_mid] = -1.0;
        self.a.v1[offset_1 + n_mid] = 1.0;

        self.num_pot += 2;
        self
    }

    pub fn stamp_var_resistor_incident(&mut self, n1: usize, n2: usize) -> &mut Self {
        let offset = self.num_pot * NODES;

        self.a.v1[offset + n1] = 1.0;
        self.a.v1[offset + n2] = -1.0;

        self.num_pot += 1;
        self
    }

    pub fn stamp_var_resistor_incident_grounded(&mut self, node: usize) -> &mut Self {
        let offset = self.num_pot * NODES;

        self.a.v1[offset + node] = 1.0;
        self.num_pot += 1;
        self
    }

    pub fn stamp_non_linear_incident(&mut self, n_g: usize, n_p: usize, n_k: usize) -> &mut Self {
        let offset_0 = self.num_nl * NODES;
        let offset_1 = (self.num_nl + 1) * NODES;

        self.a.v2[offset_0 + n_g] = 1.0;
        self.a.v2[offset_0 + n_k] = -1.0;
        self.a.v2[offset_1 + n_p] = 1.0;
        self.a.v2[offset_1 + n_k] = -1.0;

        self.num_nl += 2;
        self
    }

    pub fn stamp_non_linear_incident_grounded(&mut self, n_g: usize, n_p: usize) -> &mut Self {
        let offset_0 = self.num_nl * NODES;
        let offset_1 = (self.num_nl + 1) * NODES;

        self.a.v2[offset_0 + n_g] = 1.0;
        self.a.v2[offset_1 + n_p] = 1.0;

        self.num_nl += 2;
        self
    }

    pub fn finish(&mut self) {
        self.a.v1.transpose_into(&mut self.a.u1);
        self.a.v2.transpose_into(&mut self.a.u2);
    }
}

// ================================================================
// Circuit Wrapper
// ================================================================

pub struct Circuit<
    T,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_VAR: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
> {
    pub model: T,
    pub mna: MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>
}

impl<
    T,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_VAR: usize,
    const NUM_NL: usize,
    const NUM_X: usize,
>Circuit<T, NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>
where
    T: Model<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>
{
    pub fn new(sample_rate: f64, oversampling: f64) -> Self {
        let mut mna = MnaState2::init(sample_rate, oversampling);
        let model = T::new();

        model.set_constant_input_state(&mut mna);
        model.build_resistor_state(&mut mna);

        let mut reactive_builder = mna.reactive_builder();
        model.build_reactive_state(&mut reactive_builder);
        mna.num_cap = reactive_builder.num_cap;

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
        self.model.build_resistor_state(&mut self.mna);

        if !self.mna.a.finish_preparation() {
            panic!("Linear State is singular")
        }
    }

    pub fn update_pot(&mut self, f: impl FnOnce(&mut T, &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, f64), scale: f64) {
        f(&mut self.model, &mut self.mna, scale)
    }

    pub fn toggle_switch(&mut self, f: impl FnOnce(&mut T, &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_VAR, NUM_NL, NUM_X>, bool), active: bool) {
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
        $num_nl:expr, $num_pot:expr, $num_vari_resistor:expr,
        $num_x:expr
    ) => {
        const EXTRA: usize = $vs + $switches;
        const NUM_NL: usize = $num_nl * 2;
        const NUM_VAR: usize = $num_pot * 2 + $num_vari_resistor;

        // type $state = MnaState2<$nodes, EXTRA, $switches, NUM_VAR, NUM_NL, $num_x>;
        pub type $circuit = Circuit<$inner, $nodes, EXTRA, $switches, NUM_VAR, NUM_NL, $num_x>;
    };
}
