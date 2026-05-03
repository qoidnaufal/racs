use core::arch::aarch64::*;

use math::matrix::*;
use math::vector::VecF;
use math::{vecf, mat};

use crate::circuit::Circuit;
use crate::state::MnaState;

#[derive(Clone, Copy)]
pub enum StampMode {
    AB(bool),
    B,
}

const MAX_ITER: usize = 40;
const JACOBIAN_REFRESH_INTERVAL: usize = 5; // 7

const REL_TOL_SQ: f64 = 1e-4 * 1e-4;
const ABS_TOL_SQ: f64 = 1e-6 * 1e-6;

// ================================================================
// Solve non-linear (Neon)
// ================================================================

#[cfg(target_feature = "neon")]
impl<const NODES: usize, const ELEM: usize, const LEN: usize>
MnaState<NODES, ELEM, LEN> {
    #[inline(always)]
    pub fn calculate_residual_norm<T: Circuit<NODES, ELEM, LEN>>(
        &mut self,
        circuit: &T,
        x_guess: &VecF<ELEM>,
        v_in: f64,
    ) -> f64 {
        self.a = self.a_linear;
        self.b = self.b_linear;
        circuit.stamp_dynamic(self, v_in);
        circuit.stamp_non_linear(x_guess, self, StampMode::AB(false));

        self.a.rows().zip(&self.b).map(|(row, b)| unsafe {
            let mut acc0 = vdupq_n_f64(0.0);
            let mut acc1 = vdupq_n_f64(0.0);
            let mut k = 0;

            while k + 4 <= ELEM {
                let av0 = vld1q_f64(row.as_ptr().add(k));
                let av1 = vld1q_f64(row.as_ptr().add(k + 2));
                let xv0 = vld1q_f64(x_guess.data.as_ptr().add(k));
                let xv1 = vld1q_f64(x_guess.data.as_ptr().add(k + 2));
                acc0 = vfmaq_f64(acc0, av0, xv0);
                acc1 = vfmaq_f64(acc1, av1, xv1);
                k += 4;
            }

            let mut dot = vaddvq_f64(vaddq_f64(acc0, acc1));

            while k < ELEM {
                dot += row[k] * x_guess[k];
                k += 1;
            }

            let d = dot - b;
            d * d
        })
        .sum()
    }

    #[inline(always)]
    pub fn solve<T: Circuit<NODES, ELEM, LEN>>(&mut self, circuit: &T, input: f64, linear_end: usize) {
        if self.is_dirty {
            self.a_linear = mat!();
            self.b_linear = VecF::ZERO;
            circuit.stamp_linear(self);

            if !self.lu_linear.factorize_partial(&self.a_linear, linear_end) {
                self.x = VecF::ZERO;
                #[cfg(feature = "stats")] self.failed();
                return;
            }

            self.lu.update_start(&self.lu_linear, linear_end);
            self.is_dirty = false;
        }

        let mut recompute_jacobian = true;
        let mut next_x = self.x;
        let mut delta_x = vecf!();

        #[cfg(feature = "stats")] let mut refactor_count = 0;

        for i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.max_iter(i + 1);

            // ================================================================
            // Step 1: adaptive Jacobian update
            // ================================================================
            
            self.b = self.b_linear;
            circuit.stamp_dynamic(self, input);

            if recompute_jacobian || i % JACOBIAN_REFRESH_INTERVAL == 0 {
                #[cfg(feature = "stats")] { refactor_count += 1 };
                self.lu.update_end(&self.lu_linear, linear_end);
                self.a = self.a_linear;
                circuit.stamp_non_linear(&next_x, self, StampMode::AB(true));

                if !self.lu.factorize_remaining(linear_end) {
                    self.x = VecF::ZERO;
                    #[cfg(feature = "stats")] {
                        self.failed();
                        self.max_refactor(refactor_count);
                    };
                    return;
                }
                recompute_jacobian = false;
            } else {
                circuit.stamp_non_linear(&next_x, self, StampMode::B);
            }

            // ================================================================
            // Step 2
            // ================================================================

            let initial_error_sq = self.a.rows()
                .zip(&self.b)
                .zip(&mut delta_x)
                .map(|((row, b), dx)| unsafe {
                    let mut acc0 = vdupq_n_f64(0.0);
                    let mut acc1 = vdupq_n_f64(0.0);
                    let mut k = 0;

                    while k + 4 <= ELEM {
                        let av0 = vld1q_f64(row.as_ptr().add(k));
                        let av1 = vld1q_f64(row.as_ptr().add(k + 2));
                        let xv0 = vld1q_f64(self.x.data.as_ptr().add(k));
                        let xv1 = vld1q_f64(self.x.data.as_ptr().add(k + 2));
                        acc0 = vfmaq_f64(acc0, av0, xv0);
                        acc1 = vfmaq_f64(acc1, av1, xv1);
                        k += 4;
                    }

                    let mut dot = vaddvq_f64(vaddq_f64(acc0, acc1));

                    while k < ELEM {
                        dot += row[k] * self.x[k];
                        k += 1;
                    }

                    let d = dot - b;
                    *dx = d;
                    d * d
                })
                .sum::<f64>();

            self.lu.solve_in_place(&mut delta_x);

            // ================================================================
            // Step 3: Backtracking line search
            // ================================================================

            let mut scale: f64 = 1.0;
            let mut improved = false;

            let nxp = next_x.data.as_mut_ptr();
            let sxp = self.x.data.as_ptr();
            let dxp = delta_x.data.as_ptr();

            for _ in 0..5 {
                let v_scale = unsafe { vdupq_n_f64(-scale) };
                let mut j = 0;

                while j + 4 <= ELEM {
                    unsafe {
                        let sxv0 = vld1q_f64(sxp.add(j));
                        let sxv1 = vld1q_f64(sxp.add(j + 2));
                        let dxv0 = vld1q_f64(dxp.add(j));
                        let dxv1 = vld1q_f64(dxp.add(j + 2));

                        vst1q_f64(nxp.add(j), vfmaq_f64(sxv0, v_scale, dxv0));
                        vst1q_f64(nxp.add(j + 2), vfmaq_f64(sxv1, v_scale, dxv1));
                    }
                    j += 4;
                }

                while j < ELEM {
                    next_x[j] = self.x[j] - scale * delta_x[j];
                    j += 1;
                }

                if self.calculate_residual_norm(circuit, &next_x, input) < initial_error_sq {
                    improved = true;
                    break
                }

                scale *= 0.5;
            }

            if !improved { recompute_jacobian = true }

            // ================================================================
            // Step 4: Check convergence
            // ================================================================

            let mut x_chunks = self.x.chunks_exact(4);
            let mut nx_chunks = next_x.chunks_exact(4);

            let mut d0 = unsafe { vdupq_n_f64(0.0) };
            let mut d1 = unsafe { vdupq_n_f64(0.0) };
            let mut n0 = unsafe { vdupq_n_f64(0.0) };
            let mut n1 = unsafe { vdupq_n_f64(0.0) };

            x_chunks.by_ref().zip(nx_chunks.by_ref()).for_each(|(x, nx)| unsafe {
                let xv  = vld1q_f64_x2(x.as_ptr());
                let nxv = vld1q_f64_x2(nx.as_ptr());
                let dx0 = vsubq_f64(nxv.0, xv.0);
                let dx1 = vsubq_f64(nxv.1, xv.1);

                d0 = vfmaq_f64(d0, dx0, dx0);
                d1 = vfmaq_f64(d1, dx1, dx1);
                n0 = vfmaq_f64(n0, nxv.0, nxv.0);
                n1 = vfmaq_f64(n1, nxv.1, nxv.1);
            });

            let mut delta_norm_sq = unsafe { vaddvq_f64(vaddq_f64(d0, d1)) };
            let mut x_norm_sq = unsafe { vaddvq_f64(vaddq_f64(n0, n1)) };

            x_chunks.remainder().iter()
                .zip(nx_chunks.remainder())
                .for_each(|(x, nx)| {
                    let d = nx - x;
                    delta_norm_sq = d.mul_add(d, delta_norm_sq);
                    x_norm_sq = nx.mul_add(*nx, x_norm_sq);
                });

            self.x = next_x;

            if delta_norm_sq < x_norm_sq * REL_TOL_SQ || delta_norm_sq < ABS_TOL_SQ {
                #[cfg(feature = "stats")] {
                    self.converged();
                    self.max_refactor(refactor_count);
                }
                return;
            }
        }

        #[cfg(feature = "stats")] {
            self.diverged();
            self.max_refactor(refactor_count);
        }
    }
}

// ================================================================
// Solve non-linear (non-NEON)
// ================================================================

#[cfg(not(target_feature = "neon"))]
impl<const NODES: usize, const ELEM: usize, const LEN: usize>
MnaState<NODES, ELEM, LEN> {
    #[inline(always)]
    pub fn calculate_residual_norm<T: Circuit<NODES, ELEM, LEN>>(
        &mut self,
        circuit: &T,
        x_guess: &VecF<ELEM>,
        v_in: f64,
    ) -> f64 {
        self.a = self.a_linear;
        self.b = self.b_linear;
        circuit.stamp_dynamic(self, v_in);
        circuit.stamp_non_linear(x_guess, self, StampMode::AB(false));

        self.a.rows().zip(&self.b).map(|(row, b)| {
            let dot = row.iter().zip(x_guess)
                .map(|(a, x)| a * x).sum::<f64>();
            let d = dot - b;
            d * d
        })
        .sum()
    }

    #[inline(always)]
    pub fn solve<T: Circuit<NODES, ELEM, LEN>>(&mut self, circuit: &T, input: f64) {
        if self.is_dirty {
            self.a_linear = mat!();
            self.b_linear = VecF::ZERO;
            circuit.stamp_linear(self);

            // --- new ---
            if !self.lu_linear.factorize_partial(&self.a_linear, linear_end) {
                self.x = VecF::ZERO;
                #[cfg(feature = "stats")] self.failed();
                return;
            }

            self.lu.update_start(&self.lu_linear, linear_end);
            self.is_dirty = false;
        }

        let mut recompute_jacobian = true;
        let mut next_x = self.x;
        let mut delta_x = vecf!();

        #[cfg(feature = "stats")] let mut refactor_count = 0;

        for i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.max_iter(i + 1);

            // ================================================================
            // Step 1: adaptive Jacobian update
            // ================================================================
            
            self.b = self.b_linear;
            circuit.stamp_dynamic(self, input);

            if recompute_jacobian || i % JACOBIAN_REFRESH_INTERVAL == 0 {
                #[cfg(feature = "stats")] { refactor_count += 1 };
                // --- new ---
                self.lu.update_end(&self.lu_linear, linear_end);
                self.a = self.a_linear;
                circuit.stamp_non_linear(&next_x, self, StampMode::AB(true));

                if !self.lu.factorize_remaining(linear_end) {
                    self.x = VecF::ZERO;
                    #[cfg(feature = "stats")] {
                        self.failed();
                        self.max_refactor(refactor_count);
                    };
                    return;
                }
                recompute_jacobian = false;
            } else {
                circuit.stamp_non_linear(&next_x, self, StampMode::B);
            }

            // ================================================================
            // Step 2
            // ================================================================

            let initial_error_sq = self.a.rows().zip(&self.b).zip(&mut delta_x)
                .map(|((row, b), dx)| {
                    let dot = row.iter().zip(&self.x)
                        .map(|(a, x)| a * x).sum::<f64>();

                    let d = dot - b;

                    *dx = d;
                    d * d
                })
                .sum::<f64>();

            self.lu.solve_in_place(&mut delta_x);

            // ================================================================
            // Step 3: Backtracking line search
            // ================================================================

            let mut scale: f64 = 1.0;
            let mut improved = false;

            for _ in 0..5 {
                for j in 0..M {
                    next_x[j] = self.x[j] - scale * delta_x[j]
                }

                if self.calculate_residual_norm(circuit, &next_x, input) < initial_error_sq {
                    improved = true;
                    break
                }
                scale *= 0.5;
            }

            if !improved { recompute_jacobian = true }

            // ================================================================
            // Step 4: Check convergence
            // ================================================================
            
            let mut delta_norm_sq = 0.0;
            let mut x_norm_sq = 0.0;

            next_x.iter().zip(&self.x).for_each(|(nx, x)| {
                let d = nx - x;
                delta_norm_sq += d * d;
                x_norm_sq += nx * nx;
            });

            self.x = next_x;

            if delta_norm_sq < x_norm_sq * REL_TOL_SQ || delta_norm_sq < ABS_TOL_SQ {
                #[cfg(feature = "stats")] {
                    self.converged();
                    self.max_refactor(refactor_count);
                }
                return;
            }
        }

        #[cfg(feature = "stats")] {
            self.diverged();
            self.max_refactor(refactor_count);
        }
    }
}
