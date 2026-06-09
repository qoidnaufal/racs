#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;

use math::vector::VecF;
use math::vecf;

use crate::circuit::Model;
use crate::state::MnaState;

// ================================================================
// Solve linear
// ================================================================

impl<const NODES: usize, const ELEM: usize, const LEN: usize>
MnaState<NODES, ELEM, LEN> {
    pub fn solve_linear<T>(&mut self, circuit: &T, input: f64, linear_end: usize)
    where
        T: Model<NODES, ELEM, LEN>
    {
        if self.is_dirty {
            self.a_linear.matrix = T::LINEAR;
            circuit.stamp_linear(self);

            if !self.a_linear.factorize_partial(linear_end) {
                self.x = vecf!();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }

            self.a.update_start(&self.a_linear, linear_end);
            self.is_dirty = false;
        }

        self.b = vecf!();
        circuit.stamp_dynamic(self, input);
        self.a.update_end(&self.a_linear, linear_end);

        if !self.a.factorize_remaining(linear_end) {
            self.x = vecf!();
            #[cfg(feature = "stats")] {
                self.stats.failed2();
            };
            return;
        }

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
MnaState<NODES, ELEM, LEN> {
    pub fn solve<T: Model<NODES, ELEM, LEN>>(&mut self, circuit: &T, input: f64, linear_end: usize) {
        if self.is_dirty {
            self.a_linear.matrix = T::LINEAR;
            circuit.stamp_linear(self);

            if !self.a_linear.factorize_partial(linear_end) {
                self.x = vecf!();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }

            self.a.update_start(&self.a_linear, linear_end);
            self.is_dirty = false;
        }

        let mut next_x = self.x.scalar_mul_sub(2.0, &self.prev_x);
        self.prev_x = self.x;

        // let mut next_x = self.x;
        self.b_linear = vecf!();
        circuit.stamp_dynamic(self, input);

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);

            // ================================================================
            // Step 1: Factorize the non-linear nodes
            // ================================================================
        
            self.b = self.b_linear;
            self.a.update_end(&self.a_linear, linear_end);
            circuit.stamp_non_linear(&next_x, self);

            if !self.a.factorize_remaining(linear_end) {
                self.x = vecf!();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }

            // ================================================================
            // Step 2: Solve x
            // ================================================================

            self.a.solve_vec_into(&self.b, &mut next_x);

            // ================================================================
            // Step 3: Check convergence
            // ================================================================

            let mut dv0 = unsafe { vdupq_n_f64(0.0) };
            let mut dv1 = unsafe { vdupq_n_f64(0.0) };
            let mut nv0 = unsafe { vdupq_n_f64(0.0) };
            let mut nv1 = unsafe { vdupq_n_f64(0.0) };

            let mut j = 0;
            while j + 4 <= ELEM {
                unsafe {
                    let sx_v = vld1q_f64_x2(self.x.data.as_ptr().add(j));
                    let nx_v = vld1q_f64_x2(next_x.data.as_ptr().add(j));
                    let dx_v = float64x2x2_t(
                        vsubq_f64(nx_v.0, sx_v.0),
                        vsubq_f64(nx_v.1, sx_v.1),
                    );

                    dv0 = vfmaq_f64(dv0, dx_v.0, dx_v.0);
                    dv1 = vfmaq_f64(dv1, dx_v.1, dx_v.1);
                    nv0 = vfmaq_f64(nv0, nx_v.0, nx_v.0);
                    nv1 = vfmaq_f64(nv1, nx_v.1, nx_v.1);
                }
                j += 4;
            }

            let mut dv = unsafe { vaddq_f64(dv0, dv1) };
            let mut nv = unsafe { vaddq_f64(nv0, nv1) };

            while j + 2 <= ELEM {
                unsafe {
                    let sx_v = vld1q_f64(self.x.data.as_ptr().add(j));
                    let nx_v = vld1q_f64(next_x.data.as_ptr().add(j));
                    let dx_v = vsubq_f64(nx_v, sx_v);

                    dv = vfmaq_f64(dv, dx_v, dx_v);
                    nv = vfmaq_f64(nv, nx_v, nx_v);
                }
                j += 2;
            }

            let mut delta_norm_sq = unsafe { vaddvq_f64(dv) };
            let mut x_norm_sq = unsafe { vaddvq_f64(nv) };

            if j < ELEM {
                let nx = next_x[j];
                let d = nx - self.x[j];
                delta_norm_sq = d.mul_add(d, delta_norm_sq);
                x_norm_sq = nx.mul_add(nx, x_norm_sq);
            }

            self.x = next_x;

            if delta_norm_sq < x_norm_sq * RELATIVE_TOLERANCE || delta_norm_sq < ABSOLUTE_TOLERANCE {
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
MnaState<NODES, ELEM, LEN> {
    pub fn solve<T: Model<NODES, ELEM, LEN>>(&mut self, circuit: &T, input: f64, linear_end: usize) {
        if self.is_dirty {
            self.a_linear.matrix = T::LINEAR;
            circuit.stamp_linear(self);

            if !self.a_linear.factorize_partial(linear_end) {
                self.x = vecf!();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }

            self.a.update_start(&self.a_linear, linear_end);
            self.is_dirty = false;
        }

        let mut next_x = self.x.scalar_mul_sub(2.0, &self.prev_x);
        self.prev_x = self.x;

        // let mut next_x = self.x;
        self.b_linear = vecf!();
        circuit.stamp_dynamic(self, input);

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);

            // ================================================================
            // Step 1: Factorize the non-linear nodes
            // ================================================================
        
            self.b = self.b_linear;
            self.a.update_end(&self.a_linear, linear_end);
            circuit.stamp_non_linear(&next_x, self);

            if !self.a.factorize_remaining(linear_end) {
                self.x = vecf!();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }

            // ================================================================
            // Step 2: Solve x
            // ================================================================

            self.a.solve_vec_into(&self.b, &mut next_x);

            // ================================================================
            // Step 3: Check convergence
            // ================================================================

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
