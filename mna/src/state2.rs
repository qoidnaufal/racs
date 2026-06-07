#[cfg(target_feature = "neon")]
use std::arch::aarch64::*;
use math::heap::heap_matrix::HeapMatrix;
use math::heap::heap_matrix::HeapVector;
use math::heap::heap_lu::HeapLU;

#[cfg(feature = "stats")]
use crate::stats::Stats;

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
    const NUM_X: usize,
> {
    // a: HeapWoodbury<NODES, NUM_NL>,
    a: HeapLU<NODES>,
    a_linear: HeapLU<NODES>,
    b: HeapMatrix<NODES, EXTRA>,
    c: HeapMatrix<EXTRA, NODES>,
    d: HeapMatrix<EXTRA>,

    a_inv_b: HeapMatrix<NODES, EXTRA>,
    schur: HeapLU<EXTRA>,

    x: HeapVector<NODES>,
    y: HeapVector<EXTRA>,
    p_linear: HeapVector<NODES>,
    p: HeapVector<NODES>,
    q: HeapVector<EXTRA>,

    a_inv_p: HeapVector<NODES>,
    q_ca_inv_p: HeapVector<EXTRA>,

    prev_x: HeapVector<NODES>,
    prev_y: HeapVector<EXTRA>,

    resistors: HeapMatrix<NODES>, // resistors
    reactives: HeapVector<NUM_X>, // 2x * oversampled_fs
    z_state: HeapVector<NUM_X>,
    reactive_nodes: ReactiveNodes<NUM_X>,

    base_sample_rate: f64,
    oversampled_sample_rate: f64,

    is_dirty: bool,

    #[cfg(feature = "stats")]
    pub stats: Stats
}

// ================================================================
// State
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_X> {
    pub fn init(sample_rate: f64, oversampling: f64) -> Self {
        Self {
            a: HeapLU::new(),
            a_linear: HeapLU::new(),
            b: HeapMatrix::zero(),
            c: HeapMatrix::zero(),
            d: HeapMatrix::zero(),

            a_inv_b: HeapMatrix::zero(),
            schur: HeapLU::new(),

            x: HeapVector::zero(),
            y: HeapVector::zero(),
            p_linear: HeapVector::zero(),
            p: HeapVector::zero(),
            q: HeapVector::zero(),

            a_inv_p: HeapVector::zero(),
            q_ca_inv_p: HeapVector::zero(),

            prev_x: HeapVector::zero(),
            prev_y: HeapVector::zero(),

            resistors: HeapMatrix::zero(),
            reactives: HeapVector::zero(),
            z_state: HeapVector::zero(),
            reactive_nodes: ReactiveNodes::init(),

            base_sample_rate: sample_rate,
            oversampled_sample_rate: sample_rate * oversampling,

            is_dirty: true,

            #[cfg(feature = "stats")]
            stats: Stats::DEFAULT,
        }
    }

    #[inline]
    fn reset(&mut self) {
        self.x.reset();
        self.y.reset();
    }

    #[inline]
    /// # Schur
    /// S⁻¹ = (D - CA⁻¹B)⁻¹
    /// make sure:
    /// - a is already factorized,
    /// - b, c, d are already initialized
    /// 
    /// # Synchronization with A⁻¹
    /// If A⁻¹ is a [`HeapWoodbury`], you have to recompute schur everytime
    /// there's an update to the woodbury matrix.
    fn compute_schur(&mut self) -> bool {
        self.a.solve_mat(&self.b, &mut self.a_inv_b);
        self.c.sub_mat_mul_into(&self.a_inv_b, &self.d, &mut self.schur.matrix);
        self.schur.factorize()
    }

    #[inline]
    pub fn solve_unknown(&mut self) {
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

        self.a.solve_vec(&self.p, &mut self.a_inv_p);
        self.c.sub_mat_vec_mul_into(&self.a_inv_p, &self.q, &mut self.q_ca_inv_p);
        self.schur.solve_vec(&self.q_ca_inv_p, &mut self.y);
        self.a_inv_b.sub_mat_vec_mul_into(&self.y, &self.a_inv_p, &mut self.x);
    }

    pub fn get_voltage(&self, node: usize) -> f64 {
        self.x[node]
    }

    fn set_sample_rate(&mut self, sample_rate: f64, oversampling: f64) {
        let old = self.oversampled_sample_rate;
        let new = sample_rate * oversampling;
        self.oversampled_sample_rate = new;
        self.base_sample_rate = sample_rate;

        let c_scale = new/old;
        let l_scale = old/new;

        for i in 0..NUM_X {
            match self.reactive_nodes[i] {
                Node::CNonGrounded(_, _)
                | Node::CGrounded(_) => self.reactives[i] *= c_scale,
                Node::LNonGrounded(_, _)
                | Node::LGrounded(_) => self.reactives[i] *= l_scale,
            }
        }

        self.a_linear.reset();
        self.is_dirty = true;
    }
}

// ================================================================
// Builders
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_X> {
    fn constant_state_builder(&mut self) -> ConstantStateBuilder<'_, NODES, EXTRA, SWITCHES> {
        ConstantStateBuilder {
            resistors: &mut self.resistors,
            a_linear: &mut self.a_linear,
            b: &mut self.b,
            c: &mut self.c,
            q: &mut self.q,
        }
    }

    fn reactive_builder(&mut self) -> ReactiveBuilder<'_, NODES, NUM_X> {
        ReactiveBuilder {
            a_linear: &mut self.a_linear,
            reactives: &mut self.reactives,
            reactive_nodes: &mut self.reactive_nodes,
            oversampled_sample_rate: self.oversampled_sample_rate,
            num_x: 0,
        }
    }

    fn variables_builder(&mut self) -> VariablesBuilder<'_, NODES, EXTRA, SWITCHES> {
        VariablesBuilder {
            a_linear: &mut self.a_linear,
            b: &mut self.b,
            c: &mut self.c,
            d: &mut self.d,
            num_switch: 0,
        }
    }
}

// ================================================================
// Stamp lhs
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_X> {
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
// Reactives
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_X> {
    #[inline]
    fn stamp_reactives(&mut self) {
        for i in 0..NUM_X {
            let g = self.reactives[i];
            match self.reactive_nodes[i] {
                Node::CNonGrounded(n1, n2) | Node::LNonGrounded(n1, n2) => {
                    self.a_linear[n1 * NODES + n1] += g;
                    self.a_linear[n1 * NODES + n2] -= g;
                    self.a_linear[n2 * NODES + n1] -= g;
                    self.a_linear[n2 * NODES + n2] += g;
                },
                Node::CGrounded(node) | Node::LGrounded(node) => {
                    self.a_linear[node * NODES + node] += g;
                },
            }
        }
    }

    #[inline]
    fn stamp_z_state(&mut self) {
        self.p_linear.reset();

        for i in 0..NUM_X {
            let z_state = self.z_state[i];
            match self.reactive_nodes[i] {
                Node::CNonGrounded(n1, n2) => {
                    self.p_linear[n1] += z_state;
                    self.p_linear[n2] -= z_state;
                },
                Node::CGrounded(node) => self.p_linear[node] += z_state,
                Node::LNonGrounded(n1, n2) => {
                    self.p_linear[n1] -= z_state;
                    self.p_linear[n2] += z_state;
                },
                Node::LGrounded(node) => self.p_linear[node] -= z_state,
            }
        }
    }

    #[inline]
    fn update_z_state(&mut self) {
        for i in 0..NUM_X {
            let g = self.reactives[i];
            let z_state = &mut self.z_state[i];

            match self.reactive_nodes[i] {
                Node::CNonGrounded(n1, n2) => {
                    let v = self.x[n1] - self.x[n2];
                    *z_state = 2.0 * g * v - *z_state;
                },
                Node::CGrounded(node) => {
                    *z_state = 2.0 * g * self.x[node] - *z_state;
                },
                Node::LNonGrounded(n1, n2) => {
                    let v = self.x[n1] - self.x[n2];
                    *z_state += 2.0 * g * v;
                },
                Node::LGrounded(node) => {
                    *z_state += 2.0 * g * self.x[node];
                },
            }
        }
    }
}

// ================================================================
// Stamp rhs
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_X> {
    pub fn set_input(&mut self, idx: usize, v_in: f64) {
        let idx = idx + SWITCHES;
        self.q[idx] = v_in;
    }

    pub fn stamp_current_source(&mut self, n_1: usize, n_2: usize, i: f64) {
        self.p[n_1] -= i;
        self.p[n_2] += i;
    }

    pub fn stamp_current_source_grounded(&mut self, n_0: usize, i: f64) {
        self.p[n_0] -= i;
    }
}

// ================================================================
// Stamp NL-jacobian
// ================================================================

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_X> {
    pub fn stamp_nl_conductance(
        &mut self,
        ng: usize,
        np: usize,
        nk: usize,
        g_grid: f64,
        g_plate: f64,
        g_m: f64,
    ) {
        self.a[ng * NODES + ng] += g_grid;
        self.a[ng * NODES + nk] -= g_grid;
        self.a[nk * NODES + ng] -= g_grid;
        self.a[nk * NODES + nk] += g_grid;

        self.a[np * NODES + np] += g_plate;
        self.a[np * NODES + nk] -= g_plate;
        self.a[nk * NODES + np] -= g_plate;
        self.a[nk * NODES + nk] += g_plate;

        self.a[np * NODES + ng] += g_m;
        self.a[np * NODES + nk] -= g_m;
        self.a[nk * NODES + ng] -= g_m;
        self.a[nk * NODES + nk] += g_m;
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
    const NUM_X: usize,
> MnaState2<NODES, EXTRA, SWITCHES, NUM_X> {
    /// Newton-raphson solver
    pub fn solve<T>(&mut self, model: &T, nl_start: usize)
    where
        T: Model<NODES, EXTRA, SWITCHES, NUM_X>
    {
        if self.is_dirty {
            self.a_linear.matrix.copy_data(&self.resistors);
            self.stamp_reactives();
            model.build_variables(self.variables_builder());

            if !self.a_linear.factorize_partial_until(nl_start) {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }

            self.a.update(&self.a_linear, 0, nl_start);
            self.is_dirty = false;
        }

        self.stamp_z_state();

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);

            self.prev_x.copy_data(&self.x);
            self.p.copy_data(&self.p_linear);
            self.a.update(&self.a_linear, nl_start, NODES);
            model.stamp_non_linear(self);

            if !self.a.factorize_partial_from(nl_start) {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }
            if !self.compute_schur() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed3();
                return;
            }

            self.prev_y.copy_data(&self.y);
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
fn convergence_check<const EXTRA: usize>(new: &HeapVector<EXTRA>, old: &HeapVector<EXTRA>) -> bool {
    const RELATIVE_TOLERANCE: f64 = 1e-4;
    const ABSOLUTE_TOLERANCE: f64 = 1e-6;

    let mut d_acc0 = unsafe { vdupq_n_f64(0.0) };
    let mut d_acc1 = unsafe { vdupq_n_f64(0.0) };
    let mut n_acc0 = unsafe { vdupq_n_f64(0.0) };
    let mut n_acc1 = unsafe { vdupq_n_f64(0.0) };

    let mut j = 0;
    while j + 4 <= EXTRA {
        unsafe {
            let ox_v = vld1q_f64_x2(old.data.as_ptr().add(j));
            let nx_v = vld1q_f64_x2(new.data.as_ptr().add(j));
            let dx_v = float64x2x2_t(
                vsubq_f64(nx_v.0, ox_v.0),
                vsubq_f64(nx_v.1, ox_v.1),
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
            let ox_v = vld1q_f64(old.data.as_ptr().add(j));
            let nx_v = vld1q_f64(new.data.as_ptr().add(j));
            let dx_v = vsubq_f64(nx_v, ox_v);

            d_acc = vfmaq_f64(d_acc, dx_v, dx_v);
            n_acc = vfmaq_f64(n_acc, nx_v, nx_v);
        }
        j += 2;
    }

    let mut delta_norm_sq = unsafe { vaddvq_f64(d_acc) };
    let mut val_norm_sq = unsafe { vaddvq_f64(n_acc) };

    if j < EXTRA {
        let nx = new[j];
        let d = nx - old[j];
        delta_norm_sq = d.mul_add(d, delta_norm_sq);
        val_norm_sq = nx.mul_add(nx, val_norm_sq);
    }

    delta_norm_sq < val_norm_sq * RELATIVE_TOLERANCE || delta_norm_sq < ABSOLUTE_TOLERANCE
}

#[inline]
#[cfg(not(target_feature = "neon"))]
fn convergence_check<const EXTRA: usize>(new: &HeapVector<EXTRA>, old: &HeapVector<EXTRA>) -> bool {
    const RELATIVE_TOLERANCE: f64 = 1e-4;
    const ABSOLUTE_TOLERANCE: f64 = 1e-6;

    let mut delta_norm_sq = 0.0;
    let mut val_norm_sq = 0.0;

    new.iter().zip(old.iter()).for_each(|(n, o)| {
        let d = n - o;
        delta_norm_sq = d.mul_add(d, delta_norm_sq);
        val_norm_sq = n.mul_add(n, val_norm_sq);
    });

    delta_norm_sq < val_norm_sq * RELATIVE_TOLERANCE || delta_norm_sq < ABSOLUTE_TOLERANCE
}

// ================================================================
// Constant State Builder
// ================================================================

pub struct ConstantStateBuilder<'a, const NODES: usize, const EXTRA: usize, const SWITCHES: usize> {
    resistors: &'a mut HeapMatrix<NODES>,
    a_linear: &'a mut HeapLU<NODES>,
    b: &'a mut HeapMatrix<NODES, EXTRA>,
    c: &'a mut HeapMatrix<EXTRA, NODES>,
    q: &'a mut HeapVector<EXTRA>,
}

impl<
    const NODES: usize, const EXTRA: usize, const SWITCHES: usize
> ConstantStateBuilder<'_, NODES, EXTRA, SWITCHES> {
    pub fn stamp_voltage_source_incident(&mut self, node: usize, idx: usize) {
        let idx = idx + SWITCHES;
        self.b[node * EXTRA + idx] = 1.0;
        self.c[idx * NODES + node] = 1.0;
    }

    pub fn set_power_supply(&mut self, idx: usize, v: f64) {
        self.q[idx + SWITCHES] = v;
    }

    /// Use this to add the resistors one-by-one,
    /// or you can use [`set_resistor_state`](Self::set_resistor_state),
    /// to add them in one go
    pub fn stamp_resistor(&mut self, n1: usize, n2: usize, r: f64) {
        let g = r.recip();
        self.resistors[n1 * NODES + n1] += g;
        self.resistors[n1 * NODES + n2] -= g;
        self.resistors[n2 * NODES + n1] -= g;
        self.resistors[n2 * NODES + n2] += g;
    }

    /// Use this to add the resistors one-by-one,
    /// or you can use [`set_resistor_state`](Self::set_resistor_state),
    /// to add them in one go
    pub fn stamp_resistor_grounded(&mut self, node: usize, r: f64) {
        let g = r.recip();
        self.resistors[node * NODES + node] += g;
    }

    /// Use this to automatically add all the resistors in one go,
    /// or you can use [`stamp_resistor`](Self::stamp_resistor) and [`stamp_resistor_grounded`](Self::stamp_resistor_grounded),
    /// to add them one-by-one
    pub fn set_resistor_state(&mut self, src: &[f64]) {
        self.resistors.data.copy_from_slice(src);
    }

    pub fn finish(self) {
        self.a_linear.matrix.copy_data(self.resistors);
    }
}

// ================================================================
// Reactive Nodes
// ================================================================

#[derive(Debug, Clone, Copy)]
enum Node {
    CNonGrounded(usize, usize),
    CGrounded(usize),
    LNonGrounded(usize, usize),
    LGrounded(usize)
}

#[derive(Debug)]
struct ReactiveNodes<const NUM_X: usize> {
    nodes: Box<[Node]>
}

impl<const NUM_X: usize> ReactiveNodes<NUM_X> {
    fn init() -> Self {
        Self {
            nodes: vec![Node::CNonGrounded(0, 0); NUM_X].into_boxed_slice()
        }
    }
}

impl<const NUM_X: usize> core::ops::Index<usize> for ReactiveNodes<NUM_X> {
    type Output = Node;
    fn index(&self, index: usize) -> &Self::Output {
        unsafe {
            self.nodes.get_unchecked(index)
        }
    }
}

impl<const NUM_X: usize> core::ops::IndexMut<usize> for ReactiveNodes<NUM_X> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        unsafe {
            self.nodes.get_unchecked_mut(index)
        }
    }
}

// ================================================================
// Reactive Builder
// ================================================================

pub struct ReactiveBuilder<'a, const NODES: usize, const NUM_X: usize> {
    a_linear: &'a mut HeapLU<NODES>,
    reactives: &'a mut HeapVector<NUM_X>,
    reactive_nodes: &'a mut ReactiveNodes<NUM_X>,
    oversampled_sample_rate: f64,
    num_x: usize,
}

impl<const NODES: usize, const NUM_X: usize> ReactiveBuilder<'_, NODES, NUM_X> {
    pub fn stamp_capacitor(&mut self, n1: usize, n2: usize, c: f64) {
        let g = 2.0 * self.oversampled_sample_rate * c;

        self.reactives[self.num_x] = g;
        self.reactive_nodes[self.num_x] = Node::CNonGrounded(n1, n2);
        self.num_x += 1;
    }

    pub fn stamp_capacitor_grounded(&mut self, node: usize, c: f64) {
        let g = 2.0 * self.oversampled_sample_rate * c;

        self.reactives[self.num_x] = g;
        self.reactive_nodes[self.num_x] = Node::CGrounded(node);
        self.num_x += 1;
    }

    pub fn stamp_inductor(&mut self, n1: usize, n2: usize, l: f64) {
        let g = 1.0 / (2.0 * self.oversampled_sample_rate * l);

        self.reactives[self.num_x] = g;
        self.reactive_nodes[self.num_x] = Node::LNonGrounded(n1, n2);
        self.num_x += 1;
    }

    pub fn stamp_inductor_grounded(&mut self, node: usize, l: f64) {
        let g = 1.0 / (2.0 * self.oversampled_sample_rate * l);

        self.reactives[self.num_x] = g;
        self.reactive_nodes[self.num_x] = Node::LGrounded(node);
        self.num_x += 1;
    }

    pub fn finish(self) {
        for i in 0..NUM_X {
            let g = self.reactives[i];
            match self.reactive_nodes[i] {
                Node::CNonGrounded(n1, n2) | Node::LNonGrounded(n1, n2) => {
                    self.a_linear[n1 * NODES + n1] += g;
                    self.a_linear[n1 * NODES + n2] -= g;
                    self.a_linear[n2 * NODES + n1] -= g;
                    self.a_linear[n2 * NODES + n2] += g;
                },
                Node::CGrounded(node) | Node::LGrounded(node) => {
                    self.a_linear[node * NODES + node] += g;
                },
            }
        }
    }
}

// ===================================================================
// Variables Builder (Switches, Pots, VariResistors, Input Incidents)
// ===================================================================

pub struct VariablesBuilder<
    'a,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
> {
    a_linear: &'a mut HeapLU<NODES>,
    b: &'a mut HeapMatrix<NODES, EXTRA>,
    c: &'a mut HeapMatrix<EXTRA, NODES>,
    d: &'a mut HeapMatrix<EXTRA>,
    num_switch: usize,
}

impl<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
> VariablesBuilder<'_, NODES, EXTRA, SWITCHES> {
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
        self.a_linear[n_top * NODES + n_top] += g_top;
        self.a_linear[n_top * NODES + n_mid] -= g_top;
        self.a_linear[n_mid * NODES + n_top] -= g_top;
        self.a_linear[n_mid * NODES + n_mid] += g_top;

        self.a_linear[n_mid * NODES + n_mid] += g_bot;
        self.a_linear[n_mid * NODES + n_bot] -= g_bot;
        self.a_linear[n_bot * NODES + n_mid] -= g_bot;
        self.a_linear[n_bot * NODES + n_bot] += g_bot;

        self
    }

    pub fn stamp_potentiometer_grounded(
        &mut self,
        n_top: usize,
        n_mid: usize,
        g_top: f64,
        g_bot: f64
    ) -> &mut Self {
        self.a_linear[n_top * NODES + n_top] += g_top;
        self.a_linear[n_top * NODES + n_mid] -= g_top;
        self.a_linear[n_mid * NODES + n_top] -= g_top;
        self.a_linear[n_mid * NODES + n_mid] += g_top;

        self.a_linear[n_mid * NODES + n_mid] += g_bot;
        self
    }

    pub fn stamp_var_resistor(&mut self, n1: usize, n2: usize, g: f64) -> &mut Self {
        self.a_linear[n1 * NODES + n1] += g;
        self.a_linear[n1 * NODES + n2] -= g;
        self.a_linear[n2 * NODES + n1] -= g;
        self.a_linear[n2 * NODES + n2] += g;
        self
    }

    pub fn stamp_var_resistor_grounded(&mut self, node: usize, g: f64) -> &mut Self {
        self.a_linear[node * NODES + node] += g;
        self
    }

    pub fn finish(&mut self) {}
}

// ================================================================
// Model
// ================================================================

pub trait Model<
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_X: usize,
> {
    fn new() -> Self;
    fn build_constant_state(&self, builder: ConstantStateBuilder<'_, NODES, EXTRA, SWITCHES>);
    fn build_reactive_state(&self, builder: ReactiveBuilder<'_, NODES, NUM_X>);
    fn build_variables(&self, builder: VariablesBuilder<'_, NODES, EXTRA, SWITCHES>);
    fn stamp_non_linear(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_X>);
    fn process(&self, mna: &mut MnaState2<NODES, EXTRA, SWITCHES, NUM_X>, v_in: f64) -> f64;
}

// ================================================================
// Circuit Wrapper
// ================================================================

pub struct Circuit<
    T,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_X: usize,
> {
    pub model: T,
    pub mna: MnaState2<NODES, EXTRA, SWITCHES, NUM_X>
}

impl<
    T,
    const NODES: usize,
    const EXTRA: usize,
    const SWITCHES: usize,
    const NUM_X: usize,
>Circuit<T, NODES, EXTRA, SWITCHES, NUM_X>
where
    T: Model<NODES, EXTRA, SWITCHES, NUM_X>
{
    pub fn new(sample_rate: f64, oversampling: f64) -> Self {
        let mut mna = MnaState2::init(sample_rate, oversampling);
        let model = T::new();

        model.build_constant_state(mna.constant_state_builder());
        model.build_reactive_state(mna.reactive_builder());

        Self {
            model,
            mna,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64, oversampling: f64) {
        self.mna.set_sample_rate(sample_rate, oversampling);
    }

    pub fn update_pot(&mut self, f: impl FnOnce(&mut T, f64), scale: f64) {
        f(&mut self.model, scale);
        self.mna.is_dirty = true;
    }

    pub fn toggle_switch(&mut self, f: impl FnOnce(&mut T, bool), active: bool) {
        f(&mut self.model, active);
        self.mna.is_dirty = true;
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
        $nodes:expr, $vs:expr,
        $switches:expr, $num_x:expr
    ) => {
        const EXTRA: usize = $vs + $switches;
        pub type $circuit = Circuit<$inner, $nodes, EXTRA, $switches, $num_x>;
    };
}
