#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;

use math::vector::VecF;

use crate::circuit::Circuit;
use crate::linear_state::LinearState;
use crate::state::NonLinearState;

// ================================================================
// Solve linear
// ================================================================

impl<const NODES: usize, const ELEM: usize, const LEN: usize>
LinearState<NODES, ELEM, LEN> {
    pub fn solve<T>(&mut self, circuit: &T, input: f64)
    where
        T: Circuit<NODES, ELEM, LEN, State = Self>
    {
        if self.is_dirty {
            self.a.matrix = T::RESISTORS;
            circuit.stamp_linear(self);

            if !self.a.factorize() {
                self.x = math::vecf!();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }

            self.is_dirty = false;
        }

        self.b = math::vecf!();
        circuit.stamp_dynamic(self, input);
        self.a.solve_vec_into(&self.b, &mut self.x);

        #[cfg(feature = "stats")] {
            self.stats.converged();
        }
    }
}

// ================================================================
// Solve non-linear (Neon)
// ================================================================

const MAX_ITER: usize = 10;
const RELATIVE_TOLERANCE: f64 = 1e-4;
const ABSOLUTE_TOLERANCE: f64 = 1e-6;

#[cfg(target_feature = "neon")]
impl<const NODES: usize, const ELEM: usize, const LEN: usize>
NonLinearState<NODES, ELEM, LEN> {
    pub fn solve<T>(&mut self, circuit: &mut T, input: f64, nl_start: usize)
    where
        T: Circuit<NODES, ELEM, LEN, State = Self>
    {
        if self.is_dirty {
            self.a_linear.matrix = T::RESISTORS;
            circuit.stamp_linear(self);

            if !self.a_linear.factorize_partial(nl_start) {
                self.x = math::vecf!();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }

            self.a.update_start(&self.a_linear, nl_start);
            self.is_dirty = false;
        }

        let mut next_x = self.x.scalar_mul_sub(2.0, &self.prev_x);
        self.prev_x = self.x;
        self.b_linear = math::vecf!();
        circuit.stamp_dynamic(self, input);

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);
        
            self.b = self.b_linear;
            self.a.update_end(&self.a_linear, nl_start);
            circuit.stamp_non_linear(&next_x, self);

            if !self.a.factorize_remaining(nl_start) {
                self.x = math::vecf!();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }

            self.a.solve_vec_into(&self.b, &mut next_x);

            let converged = convergence_check(&self.x, &next_x);
            self.x = next_x;
            if converged {
                #[cfg(feature = "stats")] self.stats.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] self.stats.diverged();
    }

    pub fn solve_without_interpolation<T>(&mut self, circuit: &mut T, input: f64, nl_start: usize)
    where
        T: Circuit<NODES, ELEM, LEN, State = Self>
    {
        if self.is_dirty {
            self.a_linear.matrix = T::RESISTORS;
            circuit.stamp_linear(self);

            if !self.a_linear.factorize_partial(nl_start) {
                self.x = math::vecf!();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }

            self.a.update_start(&self.a_linear, nl_start);
            self.is_dirty = false;
        }

        let mut next_x = self.x;
        self.b_linear = math::vecf!();
        circuit.stamp_dynamic(self, input);

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);
        
            self.b = self.b_linear;
            self.a.update_end(&self.a_linear, nl_start);
            circuit.stamp_non_linear(&next_x, self);

            if !self.a.factorize_remaining(nl_start) {
                self.x = math::vecf!();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }

            self.a.solve_vec_into(&self.b, &mut next_x);

            let converged = convergence_check(&self.x, &next_x);
            self.x = next_x;
            if converged {
                #[cfg(feature = "stats")] self.stats.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] self.stats.diverged();
    }
}

// ================================================================
// Solve non-linear (non-NEON)
// ================================================================

#[cfg(not(target_feature = "neon"))]
impl<const NODES: usize, const ELEM: usize, const LEN: usize>
NonLinearState<NODES, ELEM, LEN> {
    pub fn solve<T>(&mut self, circuit: &mut T, input: f64, linear_end: usize)
    where
        T: Circuit<NODES, ELEM, LEN, State = Self>
    {
        if self.is_dirty {
            self.a_linear.matrix = T::RESISTORS;
            circuit.stamp_linear(self);

            if !self.a_linear.factorize_partial(linear_end) {
                self.x = math::vecf!();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }

            self.a.update_start(&self.a_linear, linear_end);
            self.is_dirty = false;
        }

        let mut next_x = self.x.scalar_mul_sub(2.0, &self.prev_x);
        self.prev_x = self.x;

        // let mut next_x = self.x;
        self.b_linear = math::vecf!();
        circuit.stamp_dynamic(self, input);

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);
        
            self.b = self.b_linear;
            self.a.update_end(&self.a_linear, linear_end);
            circuit.stamp_non_linear(&next_x, self);

            if !self.a.factorize_remaining(linear_end) {
                self.x = math::vecf!();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }

            self.a.solve_vec_into(&self.b, &mut next_x);

            let mut delta_norm_sq = 0.0;
            let mut x_norm_sq = 0.0;

            next_x.iter().zip(&self.x).for_each(|(nx, sx)| {
                let d = nx - sx;
                delta_norm_sq += d * d;
                x_norm_sq += nx * nx;
            });

            self.x = next_x;

            if delta_norm_sq < x_norm_sq * RELATIVE_TOLERANCE || delta_norm_sq < ABSOLUTE_TOLERANCE {
                #[cfg(feature = "stats")] self.stats.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] self.stats.diverged();
    }

    pub fn solve_without_linear_interpolation<T>(&mut self, circuit: &mut T, input: f64, linear_end: usize)
    where
        T: Circuit<NODES, ELEM, LEN, State = Self>
    {
        if self.is_dirty {
            self.a_linear.matrix = T::RESISTORS;
            circuit.stamp_linear(self);

            if !self.a_linear.factorize_partial(linear_end) {
                self.x = math::vecf!();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }

            self.a.update_start(&self.a_linear, linear_end);
            self.is_dirty = false;
        }

        let mut next_x = self.x;
        self.b_linear = math::vecf!();
        circuit.stamp_dynamic(self, input);

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);
        
            self.b = self.b_linear;
            self.a.update_end(&self.a_linear, linear_end);
            circuit.stamp_non_linear(&next_x, self);

            if !self.a.factorize_remaining(linear_end) {
                self.x = math::vecf!();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }

            self.a.solve_vec_into(&self.b, &mut next_x);

            let mut delta_norm_sq = 0.0;
            let mut x_norm_sq = 0.0;

            next_x.iter().zip(&self.x).for_each(|(nx, sx)| {
                let d = nx - sx;
                delta_norm_sq += d * d;
                x_norm_sq += nx * nx;
            });

            self.x = next_x;

            if delta_norm_sq < x_norm_sq * RELATIVE_TOLERANCE || delta_norm_sq < ABSOLUTE_TOLERANCE {
                #[cfg(feature = "stats")] self.stats.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] self.stats.diverged();
    }
}

#[inline(always)]
fn convergence_check<const ELEM: usize>(prev: &VecF<ELEM>, next: &VecF<ELEM>) -> bool {
    let mut dv0 = unsafe { vdupq_n_f64(0.0) };
    let mut dv1 = unsafe { vdupq_n_f64(0.0) };
    let mut nv0 = unsafe { vdupq_n_f64(0.0) };
    let mut nv1 = unsafe { vdupq_n_f64(0.0) };

    let mut j = 0;
    while j + 4 <= ELEM {
        unsafe {
            let prev_v = vld1q_f64_x2(prev.data.as_ptr().add(j));
            let next_v = vld1q_f64_x2(next.data.as_ptr().add(j));
            let dx_v = float64x2x2_t(
                vsubq_f64(next_v.0, prev_v.0),
                vsubq_f64(next_v.1, prev_v.1),
            );

            dv0 = vfmaq_f64(dv0, dx_v.0, dx_v.0);
            dv1 = vfmaq_f64(dv1, dx_v.1, dx_v.1);
            nv0 = vfmaq_f64(nv0, next_v.0, next_v.0);
            nv1 = vfmaq_f64(nv1, next_v.1, next_v.1);
        }
        j += 4;
    }

    let mut dv = unsafe { vaddq_f64(dv0, dv1) };
    let mut nv = unsafe { vaddq_f64(nv0, nv1) };

    while j + 2 <= ELEM {
        unsafe {
            let prev_v = vld1q_f64(prev.data.as_ptr().add(j));
            let next_v = vld1q_f64(next.data.as_ptr().add(j));
            let dx_v = vsubq_f64(next_v, prev_v);

            dv = vfmaq_f64(dv, dx_v, dx_v);
            nv = vfmaq_f64(nv, next_v, next_v);
        }
        j += 2;
    }

    let mut delta_norm_sq = unsafe { vaddvq_f64(dv) };
    let mut next_norm_sq = unsafe { vaddvq_f64(nv) };

    if j < ELEM {
        let nx = next[j];
        let d = nx - prev[j];
        delta_norm_sq = d.mul_add(d, delta_norm_sq);
        next_norm_sq = nx.mul_add(nx, next_norm_sq);
    }

    delta_norm_sq < next_norm_sq * RELATIVE_TOLERANCE || delta_norm_sq < ABSOLUTE_TOLERANCE
}
