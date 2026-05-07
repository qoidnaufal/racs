use core::arch::aarch64::*;

// use math::matrix::*;
// use math::{vecf, mat};
use math::vector::VecF;
use math::vecf;

use crate::circuit::Circuit;
use crate::state::MnaState;

// ================================================================
// Solve linear
// ================================================================

impl<const NODES: usize, const ELEM: usize, const LEN: usize>
MnaState<NODES, ELEM, LEN> {
    #[inline(always)]
    pub fn solve_linear<T>(&mut self, circuit: &T, input: f64, linear_end: usize)
    where
        T: Circuit<NODES, ELEM, LEN>
    {
        if self.is_dirty {
            self.a_linear.reset();
            circuit.stamp_linear(self);

            if !self.a_linear.factorize_partial(linear_end) {
                self.x = vecf!();
                #[cfg(feature = "stats")] self.failed();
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
                self.failed();
                self.max_refactor(1);
            };
            return;
        }

        self.a.solve_for(&self.b, &mut self.x);

        #[cfg(feature = "stats")] {
            self.converged();
            self.max_refactor(1);
        }
    }
}

const MAX_ITER: usize = 10;
const RELATIVE_TOLERANCE: f64 = 1e-4;
const ABSOLUTE_TOLERANCE: f64 = 1e-6;

// ================================================================
// Solve non-linear (Neon)
// ================================================================

#[cfg(target_feature = "neon")]
impl<const NODES: usize, const ELEM: usize, const LEN: usize>
MnaState<NODES, ELEM, LEN> {
    #[inline(always)]
    pub fn solve<T: Circuit<NODES, ELEM, LEN>>(&mut self, circuit: &T, input: f64, linear_end: usize) {
        if self.is_dirty {
            self.a_linear.reset();
            circuit.stamp_linear(self);

            if !self.a_linear.factorize_partial(linear_end) {
                self.x = vecf!();
                #[cfg(feature = "stats")] self.failed();
                return;
            }

            self.a.update_start(&self.a_linear, linear_end);
            self.is_dirty = false;
        }

        let mut next_x = self.x;

        #[cfg(feature = "stats")] let mut refactor_count = 0;

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.max_iter(_i + 1);
            #[cfg(feature = "stats")] { refactor_count += 1 };

            // ================================================================
            // Step 1: Factorize the non-linear nodes
            // ================================================================
        
            self.b = vecf!();
            circuit.stamp_dynamic(self, input);
            self.a.update_end(&self.a_linear, linear_end);
            circuit.stamp_non_linear(&next_x, self);

            if !self.a.factorize_remaining(linear_end) {
                self.x = vecf!();
                #[cfg(feature = "stats")] {
                    self.failed();
                    self.max_refactor(refactor_count);
                };
                return;
            }

            // ================================================================
            // Step 2: Solve x
            // ================================================================

            self.a.solve_for(&self.b, &mut next_x);

            // ================================================================
            // Step 3: Check convergence
            // ================================================================

            let mut dv = unsafe { vdupq_n_f64(0.0) };
            let mut nv = unsafe { vdupq_n_f64(0.0) };
            let sx_ptr = self.x.data.as_ptr();
            let nx_ptr = next_x.data.as_ptr();

            let mut j = 0;
            while j + 2 <= ELEM {
                unsafe {
                    let sx_v = vld1q_f64(sx_ptr.add(j));
                    let nx_v = vld1q_f64(nx_ptr.add(j));
                    let dx_v = vsubq_f64(nx_v, sx_v);

                    dv = vfmaq_f64(dv, dx_v, dx_v);
                    nv = vfmaq_f64(nv, nx_v, nx_v);
                }
                j += 2;
            }

            let mut delta_norm_sq = unsafe { vaddvq_f64(dv) };
            let mut x_norm_sq = unsafe { vaddvq_f64(nv) };

            if j < ELEM {
                unsafe {
                    let nx = *nx_ptr.add(j);
                    let d = nx - *sx_ptr.add(j);
                    delta_norm_sq = d.mul_add(d, delta_norm_sq);
                    x_norm_sq = nx.mul_add(nx, x_norm_sq);
                }
            }

            self.x = next_x;

            if delta_norm_sq < x_norm_sq * RELATIVE_TOLERANCE || delta_norm_sq < ABSOLUTE_TOLERANCE {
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
    pub fn solve<T: Circuit<NODES, ELEM, LEN>>(&mut self, circuit: &T, input: f64, linear_end: usize) {
        if self.is_dirty {
            self.a_linear.reset();
            circuit.stamp_linear(self);

            if !self.a_linear.factorize_partial(linear_end) {
                self.x = vecf!();
                #[cfg(feature = "stats")] self.failed();
                return;
            }

            self.a.update_start(&self.a_linear, linear_end);
            self.is_dirty = false;
        }

        let mut next_x = self.x;

        #[cfg(feature = "stats")] let mut refactor_count = 0;

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.max_iter(_i + 1);
            #[cfg(feature = "stats")] { refactor_count += 1 };

            // ================================================================
            // Step 1: Factorize the non-linear nodes
            // ================================================================
        
            self.b = vecf!();
            circuit.stamp_dynamic(self, input);
            self.a.update_end(&self.a_linear, linear_end);
            circuit.stamp_non_linear_with_lu(&next_x, self);

            if !self.a.factorize_remaining(linear_end) {
                self.x = vecf!();
                #[cfg(feature = "stats")] {
                    self.failed();
                    self.max_refactor(max_refactor);
                };
                return;
            }

            // ================================================================
            // Step 2: Solve x
            // ================================================================

            self.a.solve_for(&self.b, &mut next_x);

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
// Legacy solver: Newton-Raphson with Backtracking Line Search
// ================================================================

// const JACOBIAN_REFRESH_INTERVAL: usize = 5; // 7

// const REL_TOL_SQ: f64 = 1e-4 * 1e-4;
// const ABS_TOL_SQ: f64 = 1e-6 * 1e-6;

// #[cfg(target_feature = "neon")]
// impl<const NODES: usize, const ELEM: usize, const LEN: usize>
// MnaState<NODES, ELEM, LEN> {
//     #[inline(always)]
//     pub fn calculate_residual_norm<T: Circuit<NODES, ELEM, LEN>>(
//         &mut self,
//         circuit: &T,
//         x_guess: &VecF<ELEM>,
//         v_in: f64,
//     ) -> f64 {
//         self.a = self.a_linear;
//         self.b = vecf!();
//         circuit.stamp_dynamic(self, v_in);
//         circuit.stamp_non_linear_ab(x_guess, self);

//         let a_ptr = self.a.data.as_ptr();
//         let x_ptr = x_guess.data.as_ptr();
//         let mut residual_norm = unsafe { vdupq_n_f64(0.0) };

//         let mut j = 0;
//         while j + 2 <= ELEM {
//             unsafe {
//                 let row0 = a_ptr.add(j * ELEM);
//                 let row1 = a_ptr.add((j + 1) * ELEM);

//                 let mut acc00 = vdupq_n_f64(0.0);
//                 let mut acc01 = vdupq_n_f64(0.0);
//                 let mut acc10 = vdupq_n_f64(0.0);
//                 let mut acc11 = vdupq_n_f64(0.0);

//                 let mut k = 0;
//                 while k + 4 <= ELEM {
//                     let xv0 = vld1q_f64(x_ptr.add(k));
//                     let xv1 = vld1q_f64(x_ptr.add(k + 2));

//                     acc00 = vfmaq_f64(acc00, vld1q_f64(row0.add(k)), xv0);
//                     acc01 = vfmaq_f64(acc01, vld1q_f64(row0.add(k + 2)), xv1);
//                     acc10 = vfmaq_f64(acc10, vld1q_f64(row1.add(k)), xv0);
//                     acc11 = vfmaq_f64(acc11, vld1q_f64(row1.add(k + 2)), xv1);

//                     k += 4;
//                 }

//                 let mut dot0 = vaddvq_f64(vaddq_f64(acc00, acc01));
//                 let mut dot1 = vaddvq_f64(vaddq_f64(acc10, acc11));

//                 while k < ELEM {
//                     let x = *x_ptr.add(k);
//                     dot0 += *row0.add(k) * x;
//                     dot1 += *row1.add(k) * x;
//                     k += 1;
//                 }

//                 let d0 = dot0 - self.b[j];
//                 let d1 = dot1 - self.b[j + 1];

//                 let dv = vcombine_f64(vdup_n_f64(d0), vdup_n_f64(d1));
//                 residual_norm = vfmaq_f64(residual_norm, dv, dv);

//                 j += 2;
//             }
//         }

//         if j < ELEM {
//             unsafe {
//                 let row = a_ptr.add(j * ELEM);
//                 let mut dot = 0.0_f64;
//                 for k in 0..ELEM { dot += *row.add(k) * *x_ptr.add(k) }
//                 let db = dot - self.b[j];
//                 residual_norm = vfmaq_f64(
//                     residual_norm,
//                     vcombine_f64(vdup_n_f64(db), vdup_n_f64(0.0)),
//                     vcombine_f64(vdup_n_f64(db), vdup_n_f64(0.0)),
//                 );
//             }
//         }

//         unsafe { vaddvq_f64(residual_norm) }
//     }

//     #[inline(always)]
//     pub fn solve_newton_raphson<T>(
//         &mut self,
//         circuit: &T,
//         input: f64,
//         linear_end: usize
//     )
//     where
//         T: Circuit<NODES, ELEM, LEN>
//     {
//         if self.is_dirty {
//             self.a_linear = mat!();
//             circuit.stamp_linear(self);

//             if !self.lu_linear.factorize_partial(&self.a_linear, linear_end) {
//                 self.x = vecf!();
//                 #[cfg(feature = "stats")] self.failed();
//                 return;
//             }

//             self.lu.update_start(&self.lu_linear, linear_end);
//             self.is_dirty = false;
//         }

//         let mut recompute_jacobian = true;
//         let mut next_x = self.x;
//         let mut delta_x: VecF<ELEM> = vecf!();

//         #[cfg(feature = "stats")] let mut refactor_count = 0;

//         for i in 0..MAX_ITER {
//             #[cfg(feature = "stats")] self.max_iter(i + 1);

//             // ================================================================
//             // Step 1: adaptive Jacobian update
//             // ================================================================
            
//             self.b = vecf!();
//             circuit.stamp_dynamic(self, input);

//             if recompute_jacobian || i % JACOBIAN_REFRESH_INTERVAL == 0 {
//                 #[cfg(feature = "stats")] { refactor_count += 1 };

//                 self.lu.update_end(&self.lu_linear, linear_end);
//                 self.a = self.a_linear;
//                 circuit.stamp_non_linear_with_lu(&next_x, self);

//                 if !self.lu.factorize_remaining(linear_end) {
//                     self.x = vecf!();
//                     #[cfg(feature = "stats")] {
//                         self.failed();
//                         self.max_refactor(refactor_count);
//                     };
//                     return;
//                 }
//                 recompute_jacobian = false;
//             } else {
//                 circuit.stamp_non_linear_b(&next_x, self);
//             }

//             // ================================================================
//             // Step 2
//             // ================================================================

//             let a_ptr = self.a.data.as_ptr();
//             let x_ptr = self.x.data.as_ptr();
//             let dx_ptr = delta_x.data.as_mut_ptr();

//             let mut err_v = unsafe { vdupq_n_f64(0.0) };
//             let mut j = 0;

//             while j + 2 <= ELEM {
//                 unsafe {
//                     let row0 = a_ptr.add(j * ELEM);
//                     let row1 = a_ptr.add((j + 1) * ELEM);

//                     let mut acc00 = vdupq_n_f64(0.0);
//                     let mut acc01 = vdupq_n_f64(0.0);
//                     let mut acc10 = vdupq_n_f64(0.0);
//                     let mut acc11 = vdupq_n_f64(0.0);

//                     let mut k = 0;
//                     while k + 4 <= ELEM {
//                         let xv0 = vld1q_f64(x_ptr.add(k));
//                         let xv1 = vld1q_f64(x_ptr.add(k + 2));

//                         acc00 = vfmaq_f64(acc00, vld1q_f64(row0.add(k)), xv0);
//                         acc01 = vfmaq_f64(acc01, vld1q_f64(row0.add(k + 2)), xv1);
//                         acc10 = vfmaq_f64(acc10, vld1q_f64(row1.add(k)), xv0);
//                         acc11 = vfmaq_f64(acc11, vld1q_f64(row1.add(k + 2)), xv1);

//                         k += 4;
//                     }

//                     let mut dot0 = vaddvq_f64(vaddq_f64(acc00, acc01));
//                     let mut dot1 = vaddvq_f64(vaddq_f64(acc10, acc11));

//                     while k < ELEM {
//                         let x = *x_ptr.add(k);
//                         dot0 += *row0.add(k) * x;
//                         dot1 += *row1.add(k) * x;
//                         k += 1;
//                     }

//                     let d0 = dot0 - self.b[j];
//                     let d1 = dot1 - self.b[j + 1];

//                     let dv = vcombine_f64(vdup_n_f64(d0), vdup_n_f64(d1));
//                     vst1q_f64(dx_ptr.add(j), dv);

//                     err_v = vfmaq_f64(err_v, dv, dv);

//                     j += 2;
//                 }
//             }

//             if j < ELEM {
//                 unsafe {
//                     let row = a_ptr.add(j * ELEM);
//                     let mut dot = 0.0_f64;
//                     for k in 0..ELEM { dot += *row.add(k) * *x_ptr.add(k) }
//                     let d = dot - self.b[j];
//                     *dx_ptr.add(j) = d;
//                     err_v = vfmaq_f64(
//                         err_v,
//                         vcombine_f64(vdup_n_f64(d), vdup_n_f64(0.0)),
//                         vcombine_f64(vdup_n_f64(d), vdup_n_f64(0.0))
//                     );
//                 }
//             }

//             let initial_error_sq = unsafe { vaddvq_f64(err_v) };

//             self.lu.solve_in_place(&mut delta_x);

//             // ================================================================
//             // Step 3: Backtracking line search
//             // ================================================================

//             let mut scale: f64 = 1.0;
//             let mut improved = false;

//             let nxp = next_x.data.as_mut_ptr();
//             let sxp = self.x.data.as_ptr();
//             let dxp = delta_x.data.as_ptr();

//             for _ in 0..5 {
//                 let v_scale = unsafe { vdupq_n_f64(-scale) };

//                 let mut j = 0;
//                 while j + 4 <= ELEM {
//                     unsafe {
//                         let sxv0 = vld1q_f64(sxp.add(j));
//                         let sxv1 = vld1q_f64(sxp.add(j + 2));
//                         let dxv0 = vld1q_f64(dxp.add(j));
//                         let dxv1 = vld1q_f64(dxp.add(j + 2));

//                         vst1q_f64(nxp.add(j), vfmaq_f64(sxv0, v_scale, dxv0));
//                         vst1q_f64(nxp.add(j + 2), vfmaq_f64(sxv1, v_scale, dxv1));
//                     }
//                     j += 4;
//                 }

//                 while j < ELEM {
//                     next_x[j] = self.x[j] - scale * delta_x[j];
//                     j += 1;
//                 }

//                 if self.calculate_residual_norm(circuit, &next_x, input) < initial_error_sq {
//                     improved = true;
//                     break
//                 }

//                 scale *= 0.5;
//             }

//             if !improved { recompute_jacobian = true }

//             // ================================================================
//             // Step 4: Check convergence
//             // ================================================================

//             let mut x_chunks = self.x.chunks_exact(4);
//             let mut nx_chunks = next_x.chunks_exact(4);

//             let mut d0 = unsafe { vdupq_n_f64(0.0) };
//             let mut d1 = unsafe { vdupq_n_f64(0.0) };
//             let mut n0 = unsafe { vdupq_n_f64(0.0) };
//             let mut n1 = unsafe { vdupq_n_f64(0.0) };

//             x_chunks
//                 .by_ref()
//                 .zip(nx_chunks.by_ref())
//                 .for_each(|(x, nx)| unsafe {
//                     let xv  = vld1q_f64_x2(x.as_ptr());
//                     let nxv = vld1q_f64_x2(nx.as_ptr());
//                     let dx0 = vsubq_f64(nxv.0, xv.0);
//                     let dx1 = vsubq_f64(nxv.1, xv.1);

//                     d0 = vfmaq_f64(d0, dx0, dx0);
//                     d1 = vfmaq_f64(d1, dx1, dx1);
//                     n0 = vfmaq_f64(n0, nxv.0, nxv.0);
//                     n1 = vfmaq_f64(n1, nxv.1, nxv.1);
//                 });

//             let mut delta_norm_sq = unsafe { vaddvq_f64(vaddq_f64(d0, d1)) };
//             let mut x_norm_sq = unsafe { vaddvq_f64(vaddq_f64(n0, n1)) };

//             x_chunks
//                 .remainder()
//                 .iter()
//                 .zip(nx_chunks.remainder())
//                 .for_each(|(x, nx)| {
//                     let d = nx - x;
//                     delta_norm_sq = d.mul_add(d, delta_norm_sq);
//                     x_norm_sq = nx.mul_add(*nx, x_norm_sq);
//                 });

//             self.x = next_x;

//             if delta_norm_sq < x_norm_sq * REL_TOL_SQ || delta_norm_sq < ABS_TOL_SQ {
//                 #[cfg(feature = "stats")] {
//                     self.converged();
//                     self.max_refactor(refactor_count);
//                 }
//                 return;
//             }
//         }

//         #[cfg(feature = "stats")] {
//             self.diverged();
//             self.max_refactor(refactor_count);
//         }
//     }
// }

// #[cfg(not(target_feature = "neon"))]
// impl<const NODES: usize, const ELEM: usize, const LEN: usize>
// MnaState<NODES, ELEM, LEN> {
//     #[inline(always)]
//     pub fn calculate_residual_norm<T: Circuit<NODES, ELEM, LEN>>(
//         &mut self,
//         circuit: &T,
//         x_guess: &VecF<ELEM>,
//         v_in: f64,
//     ) -> f64 {
//         self.a = self.a_linear;
//         self.b = vecf!();
//         circuit.stamp_dynamic(self, v_in);
//         circuit.stamp_non_linear_ab(x_guess, self);

//         self.a.rows().zip(&self.b).map(|(row, b)| {
//             let dot = row.iter().zip(x_guess)
//                 .map(|(a, x)| a * x).sum::<f64>();
//             let d = dot - b;
//             d * d
//         })
//         .sum()
//     }

//     #[inline(always)]
//     pub fn solve_newton_raphson<T: Circuit<NODES, ELEM, LEN>>(
//         &mut self,
//         circuit: &T,
//         input: f64,
//         linear_end: usize
//     ) {
//         if self.is_dirty {
//             self.a_linear = mat!();
//             circuit.stamp_linear(self);

//             if !self.lu_linear.factorize_partial(&self.a_linear, linear_end) {
//                 self.x = VecF::ZERO;
//                 #[cfg(feature = "stats")] self.failed();
//                 return;
//             }

//             self.lu.update_start(&self.lu_linear, linear_end);
//             self.is_dirty = false;
//         }

//         let mut recompute_jacobian = true;
//         let mut next_x = self.x;
//         let mut delta_x = vecf!();

//         #[cfg(feature = "stats")] let mut refactor_count = 0;

//         for i in 0..MAX_ITER {
//             #[cfg(feature = "stats")] self.max_iter(i + 1);

//             // ================================================================
//             // Step 1: adaptive Jacobian update
//             // ================================================================
            
//             self.b = vecf!();
//             circuit.stamp_dynamic(self, input);

//             if recompute_jacobian || i % JACOBIAN_REFRESH_INTERVAL == 0 {
//                 #[cfg(feature = "stats")] { refactor_count += 1 };
//                 self.lu.update_end(&self.lu_linear, linear_end);
//                 self.a = self.a_linear;
//                 circuit.stamp_non_linear_with_lu(&next_x, self);

//                 if !self.lu.factorize_remaining(linear_end) {
//                     self.x = VecF::ZERO;
//                     #[cfg(feature = "stats")] {
//                         self.failed();
//                         self.max_refactor(refactor_count);
//                     };
//                     return;
//                 }
//                 recompute_jacobian = false;
//             } else {
//                 circuit.stamp_non_linear_b(&next_x, self);
//             }

//             // ================================================================
//             // Step 2
//             // ================================================================

//             let initial_error_sq = self.a.rows()
//                 .zip(&self.b)
//                 .zip(&mut delta_x)
//                 .map(|((row, b), dx)| {
//                     let dot = row
//                         .iter()
//                         .zip(&self.x)
//                         .map(|(a, x)| a * x)
//                         .sum::<f64>();

//                     let d = dot - b;

//                     *dx = d;
//                     d * d
//                 })
//                 .sum::<f64>();

//             self.lu.solve_in_place(&mut delta_x);

//             // ================================================================
//             // Step 3: Backtracking line search
//             // ================================================================

//             let mut scale: f64 = 1.0;
//             let mut improved = false;

//             for _ in 0..5 {
//                 for j in 0..ELEM {
//                     next_x[j] = self.x[j] - scale * delta_x[j]
//                 }

//                 if self.calculate_residual_norm(circuit, &next_x, input) < initial_error_sq {
//                     improved = true;
//                     break
//                 }
//                 scale *= 0.5;
//             }

//             if !improved { recompute_jacobian = true }

//             // ================================================================
//             // Step 4: Check convergence
//             // ================================================================
            
//             let mut delta_norm_sq = 0.0;
//             let mut x_norm_sq = 0.0;

//             next_x.iter().zip(&self.x).for_each(|(nx, x)| {
//                 let d = nx - x;
//                 delta_norm_sq += d * d;
//                 x_norm_sq += nx * nx;
//             });

//             self.x = next_x;

//             if delta_norm_sq < x_norm_sq * REL_TOL_SQ || delta_norm_sq < ABS_TOL_SQ {
//                 #[cfg(feature = "stats")] {
//                     self.converged();
//                     self.max_refactor(refactor_count);
//                 }
//                 return;
//             }
//         }

//         #[cfg(feature = "stats")] {
//             self.diverged();
//             self.max_refactor(refactor_count);
//         }
//     }
// }
