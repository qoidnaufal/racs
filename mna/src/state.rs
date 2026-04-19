use core::arch::aarch64::*;

use math::matrix::*;
use math::vector::VecF;
use math::{vecf, mat};

use crate::block::Circuit;
use crate::Sample;

pub const GND: usize = usize::MAX;

#[derive(Clone, Copy)]
pub enum StampMode {
    AB,
    B,
}

#[cfg(feature = "stats")]
pub struct Stats {
    pub m_samples: usize,
    pub converged: usize,
    pub diverged: usize,
    pub failed: usize,
}

pub struct MnaState<const NS: usize, const VS: usize, const M: usize, const LEN: usize> {
    pub a: Matrix<LEN, M>,
    pub x: VecF<M>,
    pub b: VecF<M>,
    /// cached topology
    pub a_linear: Matrix<LEN, M>,
    pub b_linear: VecF<M>,
    pub lu: LUMatrix<LEN, M>,
    pub sample_rate: Sample,
    pub is_dirty: bool,

    // --- debug stats ---
    #[cfg(feature = "stats")]
    pub stats: Stats
}

impl<const NS: usize, const VS: usize, const M: usize, const LEN: usize>
Default for MnaState<NS, VS, M, LEN> {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl<const NS: usize, const VS: usize, const M: usize, const LEN: usize>
MnaState<NS, VS, M, LEN> {
    pub const DEFAULT: Self = Self {
        a: mat!(),
        x: vecf!(),
        b: vecf!(),
        a_linear: mat!(),
        b_linear: vecf!(),
        lu: LUMatrix::INIT,
        sample_rate: 48e3,
        is_dirty: true,

        #[cfg(feature = "stats")]
        stats: Stats {
            m_samples: 0,
            converged: 0,
            diverged: 0,
            failed: 0,
        }
    };

    pub const fn new(sample_rate: Sample) -> Self {
        Self {
            a: mat!(),
            x: vecf!(),
            b: vecf!(),
            a_linear: mat!(),
            b_linear: vecf!(),
            lu: LUMatrix::INIT,
            sample_rate: sample_rate,
            is_dirty: true,

            #[cfg(feature = "stats")]
            stats: Stats {
                m_samples: 0,
                converged: 0,
                diverged: 0,
                failed: 0,
            }
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: Sample) {
        self.sample_rate = sample_rate;
        self.is_dirty = true;
    }

    // ================================================================
    // Linear stamps
    // ================================================================

    #[inline(always)]
    pub fn stamp_resistor_linear(&mut self, n1: usize, n2: usize, r: Sample) {
        let gr = r.recip();

        if n1 != GND { self.a_linear[n1 * M + n1] += gr }
        if n2 != GND { self.a_linear[n2 * M + n2] += gr }
        if n1 != GND && n2 != GND {
            self.a_linear[n1 * M + n2] -= gr;
            self.a_linear[n2 * M + n1] -= gr;
        }
    }

    #[inline(always)]
    pub fn stamp_capacitor_a(&mut self, n1: usize, n2: usize, c: Sample) {
        let gc = 2.0 * self.sample_rate * c;

        if n1 != GND { self.a_linear[n1 * M + n1] += gc }
        if n2 != GND { self.a_linear[n2 * M + n2] += gc }
        if n1 != GND && n2 != GND {
            self.a_linear[n1 * M + n2] -= gc;
            self.a_linear[n2 * M + n1] -= gc;
        }
    }

    #[inline(always)]
    pub fn stamp_inductor_a(&mut self, n1: usize, n2: usize, l: Sample) {
        let gl = 1.0 / (2.0 * self.sample_rate * l);

        if n1 != GND { self.a_linear[n1 * M + n1] += gl }
        if n2 != GND { self.a_linear[n2 * M + n2] += gl }
        if n1 != GND && n2 != GND {
            self.a_linear[n1 * M + n2] -= gl;
            self.a_linear[n2 * M + n1] -= gl;
        }
    }

    #[inline(always)]
    pub fn stamp_opamp_ideal(&mut self, n_p: usize, n_n: usize, n_o: usize, v_idx: usize) {
        let idx = NS + v_idx;

        if n_p != GND { self.a_linear[idx * M + n_p] += 1.0 }
        if n_n != GND { self.a_linear[idx * M + n_n] -= 1.0 }
        if n_o != GND { self.a_linear[n_o * M + idx] += 1.0 }
    }

    // ================================================================
    // Stamp voltage source
    // ================================================================

    #[inline(always)]
    pub fn stamp_voltage_source_a(&mut self, n_p: usize, n_n: usize, v_idx: usize) {
        let idx = NS + v_idx;
        if n_p != GND {
            self.a_linear[n_p * M + idx] += 1.0;
            self.a_linear[idx * M + n_p] += 1.0;
        }
        if n_n != GND {
            self.a_linear[n_n * M + idx] -= 1.0;
            self.a_linear[idx * M + n_n] -= 1.0;
        }
    }

    #[inline(always)]
    pub fn stamp_voltage_source_b(&mut self, v_idx: usize, voltage: Sample) {
        self.b[NS + v_idx] = voltage;
    }

    // ================================================================
    // Non-linear stamps
    // ================================================================

    #[inline(always)]
    pub fn stamp_current_source(&mut self, n1: usize, n2: usize, i: Sample) {
        if n1 != GND { self.b[n1] -= i };
        if n2 != GND { self.b[n2] += i };
    }

    #[inline(always)]
    pub fn stamp_conductance(&mut self, n1: usize, n2: usize, g: Sample) {
        if n1 != GND { self.a[n1 * M + n1] += g }
        if n2 != GND { self.a[n2 * M + n2] += g }
        if n1 != GND && n2 != GND {
            self.a[n1 * M + n2] -= g;
            self.a[n2 * M + n1] -= g;
        }
    }

    #[inline(always)]
    pub fn stamp_transconductance(&mut self, np: usize, ng: usize, nk: usize, g_m: Sample) {
        self.a[np * M + ng] += g_m;
        self.a[np * M + nk] -= g_m;
        self.a[nk * M + ng] -= g_m;
        self.a[nk * M + nk] += g_m;
    }

    // ================================================================
    // Z-state
    // ================================================================

    #[inline(always)]
    pub fn stamp_capacitor_b(&mut self, n1: usize, n2: usize, z_state: Sample) {
        if n1 != GND { self.b[n1] += z_state }
        if n2 != GND { self.b[n2] -= z_state }
    }

    #[inline(always)]
    pub fn stamp_inductor_b(&mut self, n1: usize, n2: usize, z_state: Sample) {
        if n1 != GND { self.b[n1] -= z_state }
        if n2 != GND { self.b[n2] += z_state }
    }

    #[inline(always)]
    pub fn update_capacitor_state(
        &mut self,
        v_n1: Sample,
        v_n2: Sample,
        c: Sample,
        z_state: &mut Sample,
    ) {
        let gc = 2.0 * self.sample_rate * c;
        let vc = v_n1 - v_n2;
        *z_state = 2.0 * gc * vc - *z_state;
    }

    #[inline(always)]
    pub fn update_inductor_state(
        &mut self,
        v_n1: Sample,
        v_n2: Sample,
        l: Sample,
        z_state: &mut Sample
    ) {
        let gl = 1.0 / (2.0 * self.sample_rate * l);
        let vl = v_n1 - v_n2;
        *z_state += 2.0 * gl * vl;
    }

    // ================================================================
    // Z-state
    // ================================================================

    #[inline(always)]
    pub fn stamp_switch(&mut self, n1: usize, n2: usize, idx: usize, closed: bool) {
        let p = if closed { 1.0 } else { 0.0 };
        if n1 != GND {
            self.a_linear[n1 * M + idx] = 1.0;
            self.a_linear[idx * M + n1] = p; 
        }
        if n2 != GND {
            self.a_linear[n2 * M + idx] = -1.0;
            self.a_linear[idx * M + n1] = -p;
        }
        if n1 != GND || n2 != GND {
            self.a_linear[idx * M + idx] = 1.0 - p;
        }
    }
}

// ================================================================
// Solve linear
// ================================================================

impl<const NS: usize, const VS: usize, const M: usize, const LEN: usize>
MnaState<NS, VS, M, LEN> {
    #[inline(always)]
    pub fn solve_linear<T: Circuit<NS, VS, M, LEN>>(&mut self, circuit: &T, input: Sample) {
        #[cfg(feature = "stats")] self.add_sample_count();

        if self.is_dirty {
            self.a_linear = mat!();
            self.b_linear = VecF::ZERO;
            circuit.stamp_linear(self);
            self.is_dirty = false;
        }

        self.a = self.a_linear;
        self.b = self.b_linear;

        circuit.stamp_dynamic(self, input);

        if !self.lu.decompose_square(&self.a) {
            self.x = VecF::ZERO;
            #[cfg(feature = "stats")] self.failed();
            return;
        }

        self.x = self.lu.solve(&self.b);
        #[cfg(feature = "stats")] self.converged();
    }
}

const MAX_ITER: usize = 60;
const JACOBIAN_REFRESH_INTERVAL: usize = 5;

#[cfg(not(feature = "f32"))]
const REL_TOL_SQ: Sample = 1e-4 * 1e-4;
#[cfg(not(feature = "f32"))]
const ABS_TOL_SQ: Sample = 1e-6 * 1e-6;

#[cfg(feature = "f32")]
const REL_TOL_SQ: Sample = 1e-2;
#[cfg(feature = "f32")]
const ABS_TOL_SQ: Sample = 1e-3;

// ================================================================
// Solve non-linear (Neon)
// ================================================================

#[cfg(target_feature = "neon")]
#[cfg(not(feature = "f32"))]
impl<const NS: usize, const VS: usize, const M: usize, const LEN: usize>
MnaState<NS, VS, M, LEN> {
    #[inline(always)]
    pub fn calculate_residual_norm<T: Circuit<NS, VS, M, LEN>>(
        &mut self,
        circuit: &T,
        x_guess: &VecF<M>,
        v_in: Sample,
    ) -> Sample {
        self.a = self.a_linear;
        self.b = self.b_linear;
        circuit.stamp_dynamic(self, v_in);
        circuit.stamp_non_linear(x_guess, self, StampMode::AB);

        self.a.rows().zip(&self.b).map(|(row, b)| unsafe {
            let mut acc0 = vdupq_n_f64(0.0);
            let mut acc1 = vdupq_n_f64(0.0);
            let mut k = 0;

            while k + 4 <= M {
                let av0 = vld1q_f64(row.as_ptr().add(k));
                let av1 = vld1q_f64(row.as_ptr().add(k + 2));
                let xv0 = vld1q_f64(x_guess.data.as_ptr().add(k));
                let xv1 = vld1q_f64(x_guess.data.as_ptr().add(k + 2));
                acc0 = vfmaq_f64(acc0, av0, xv0);
                acc1 = vfmaq_f64(acc1, av1, xv1);
                k += 4;
            }

            let mut dot = vaddvq_f64(vaddq_f64(acc0, acc1));

            while k < M {
                dot += row[k] * x_guess[k];
                k += 1;
            }

            let d = dot - b;
            
            d * d
        })
        .sum()
    }

    #[inline(always)]
    pub fn solve<T: Circuit<NS, VS, M, LEN>>(&mut self, circuit: &T, input: Sample) {
        #[cfg(feature = "stats")] self.add_sample_count();

        if self.is_dirty {
            self.a_linear = mat!();
            self.b_linear = VecF::ZERO;
            circuit.stamp_linear(self);
            self.is_dirty = false;
        }

        let mut recompute_jacobian = true;
        let mut next_x = self.x;
        let mut delta_x = vecf!();

        for i in 0..MAX_ITER {
            // ================================================================
            // Step 1: adaptive Jacobian update
            // ================================================================
            
            if recompute_jacobian || i % JACOBIAN_REFRESH_INTERVAL == 0 {
                self.a = self.a_linear;
                self.b = self.b_linear;
                circuit.stamp_dynamic(self, input);
                circuit.stamp_non_linear(&next_x, self, StampMode::AB);
                if !self.lu.decompose_square(&self.a) {
                    self.x = VecF::ZERO;
                    #[cfg(feature = "stats")] self.failed();
                    return;
                }
                recompute_jacobian = false;
            } else {
                self.b = self.b_linear;
                circuit.stamp_dynamic(self, input);
                circuit.stamp_non_linear(&next_x, self, StampMode::B);
            }

            // ================================================================
            // Step 2
            // ================================================================

            let initial_error_sq = self.a.rows().zip(&self.b).zip(&mut delta_x)
                .map(|((row, b), dx)| unsafe {
                    let mut acc0 = vdupq_n_f64(0.0);
                    let mut acc1 = vdupq_n_f64(0.0);
                    let mut k = 0;

                    while k + 4 <= M {
                        let av0 = vld1q_f64(row.as_ptr().add(k));
                        let av1 = vld1q_f64(row.as_ptr().add(k + 2));
                        let xv0 = vld1q_f64(self.x.data.as_ptr().add(k));
                        let xv1 = vld1q_f64(self.x.data.as_ptr().add(k + 2));
                        acc0 = vfmaq_f64(acc0, av0, xv0);
                        acc1 = vfmaq_f64(acc1, av1, xv1);
                        k += 4;
                    }

                    let mut dot = vaddvq_f64(vaddq_f64(acc0, acc1));

                    while k < M {
                        dot += row[k] * self.x[k];
                        k += 1;
                    }

                    let d = dot - b;
                    *dx = d;
                    d * d
                })
                .sum::<Sample>();

            self.lu.solve_in_place(&mut delta_x);

            // ================================================================
            // Step 3: Backtracking line search
            // ================================================================

            let mut scale: Sample = 1.0;
            let mut improved = false;

            let nxp = next_x.data.as_mut_ptr();
            let sxp = self.x.data.as_ptr();
            let dxp = delta_x.data.as_ptr();

            for _ in 0..5 {
                let v_scale = unsafe { vdupq_n_f64(-scale) };
                let mut j = 0;

                while j + 4 <= M {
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

                while j < M {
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
                #[cfg(feature = "stats")] self.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] self.diverged();
    }
}

#[cfg(target_feature = "neon")]
#[cfg(feature = "f32")]
impl<const NS: usize, const VS: usize, const M: usize, const LEN: usize>
MnaState<NS, VS, M, LEN> {
    #[inline(always)]
    pub fn calculate_residual_norm<T: Circuit<NS, VS, M, LEN>>(
        &mut self,
        circuit: &T,
        x_guess: &VecF<M>,
        v_in: Sample,
    ) -> Sample {
        self.a = self.a_linear;
        self.b = self.b_linear;
        circuit.stamp_dynamic(self, v_in);
        circuit.stamp_non_linear(x_guess, self, StampMode::AB);

        self.a.rows().zip(&self.b).map(|(row, b)| unsafe {
            let mut acc = vdupq_n_f32(0.0);
            let mut k = 0;

            while k + 4 <= M {
                let av = vld1q_f32(row.as_ptr().add(k));
                let xv = vld1q_f32(x_guess.data.as_ptr().add(k));
                acc = vfmaq_f32(acc, av, xv);
                k += 4;
            }

            let mut dot = vaddvq_f32(acc);

            while k < M {
                dot += row[k] * x_guess[k];
                k += 1;
            }

            let d = dot - b;
            
            d * d
        })
        .sum()
    }

    #[inline(always)]
    pub fn solve<T: Circuit<NS, VS, M, LEN>>(&mut self, circuit: &T, input: Sample) {
        #[cfg(feature = "stats")] self.add_sample_count();

        if self.is_dirty {
            self.a_linear = mat!();
            self.b_linear = VecF::ZERO;
            circuit.stamp_linear(self);
            self.is_dirty = false;
        }

        let mut recompute_jacobian = true;
        let mut next_x = self.x;
        let mut delta_x = vecf!();

        for i in 0..MAX_ITER {
            // ================================================================
            // Step 1: adaptive Jacobian update
            // ================================================================
            
            if recompute_jacobian || i % JACOBIAN_REFRESH_INTERVAL == 0 {
                self.a = self.a_linear;
                self.b = self.b_linear;
                circuit.stamp_dynamic(self, input);
                circuit.stamp_non_linear(&next_x, self, StampMode::AB);
                if !self.lu.decompose_square(&self.a) {
                    self.x = VecF::ZERO;
                    #[cfg(feature = "stats")] self.failed();
                    return;
                }
                recompute_jacobian = false;
            } else {
                self.b = self.b_linear;
                circuit.stamp_dynamic(self, input);
                circuit.stamp_non_linear(&next_x, self, StampMode::B);
            }

            // ================================================================
            // Step 2
            // ================================================================

            let initial_error_sq = self.a.rows().zip(&self.b).zip(&mut delta_x)
                .map(|((row, b), dx)| unsafe {
                    let mut acc = vdupq_n_f32(0.0);
                    let mut k = 0;

                    while k + 4 <= M {
                        let av = vld1q_f32(row.as_ptr().add(k));
                        let xv = vld1q_f32(self.x.data.as_ptr().add(k));
                        acc = vfmaq_f32(acc, av, xv);
                        k += 4;
                    }

                    let mut dot = vaddvq_f32(acc);

                    while k < M {
                        dot += row[k] * self.x[k];
                        k += 1;
                    }

                    let d = dot - b;
                    *dx = d;
                    d * d
                })
                .sum::<Sample>();

            self.lu.solve_in_place(&mut delta_x);

            // ================================================================
            // Step 3: Backtracking line search
            // ================================================================

            let mut scale: Sample = 1.0;
            let mut improved = false;

            let nxp = next_x.data.as_mut_ptr();
            let sxp = self.x.data.as_ptr();
            let dxp = delta_x.data.as_ptr();

            for _ in 0..5 {
                let v_scale = unsafe { vdupq_n_f32(-scale) };
                let mut j = 0;

                while j + 4 <= M {
                    unsafe {
                        let sxv = vld1q_f32(sxp.add(j));
                        let dxv = vld1q_f32(dxp.add(j));
                        vst1q_f32(nxp.add(j), vfmaq_f32(sxv, v_scale, dxv));
                    }
                    j += 4;
                }

                while j < M {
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

            let mut dv = unsafe { vdupq_n_f32(0.0) };
            let mut nv = unsafe { vdupq_n_f32(0.0) };

            x_chunks.by_ref().zip(nx_chunks.by_ref())
                .for_each(|(x, nx)| unsafe {
                    let xv  = vld1q_f32(x.as_ptr());
                    let nxv = vld1q_f32(nx.as_ptr());
                    let dx = vsubq_f32(nxv, xv);

                    dv = vfmaq_f32(dv, dx, dx);
                    nv = vfmaq_f32(nv, nxv, nxv);
                });

            let mut delta_norm_sq = unsafe { vaddvq_f32(dv) };
            let mut x_norm_sq = unsafe { vaddvq_f32(nv) };

            x_chunks.remainder().iter()
                .zip(nx_chunks.remainder())
                .for_each(|(x, nx)| {
                    let d = nx - x;
                    delta_norm_sq = d.mul_add(d, delta_norm_sq);
                    x_norm_sq = nx.mul_add(*nx, x_norm_sq);
                });

            self.x = next_x;

            if delta_norm_sq < x_norm_sq * REL_TOL_SQ || delta_norm_sq < ABS_TOL_SQ {
                #[cfg(feature = "stats")] self.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] self.diverged();
    }
}

// ================================================================
// Solve non-linear (non-NEON)
// ================================================================

#[cfg(not(target_feature = "neon"))]
impl<const NS: usize, const VS: usize, const M: usize, const LEN: usize>
MnaState<NS, VS, M, LEN> {
    #[inline(always)]
    pub fn calculate_residual_norm<T: Circuit<NS, VS, M, LEN>>(
        &mut self,
        circuit: &T,
        x_guess: &VecF<M>,
        v_in: Sample,
    ) -> Sample {
        self.a = self.a_linear;
        self.b = self.b_linear;
        circuit.stamp_dynamic(self, v_in);
        circuit.stamp_non_linear(x_guess, self, StampMode::AB);

        self.a.rows().zip(&self.b).map(|(row, b)| {
            let dot = row.iter().zip(x_guess)
                .map(|(a, x)| a * x).sum::<Sample>();

            let d = dot - b;
            
            d * d
        })
        .sum()
    }

    /// non-linear adpative line search
    #[inline(always)]
    pub fn solve<T: Circuit<NS, VS, M, LEN>>(&mut self, circuit: &T, input: Sample) {
        #[cfg(feature = "stats")] self.add_sample_count();

        if self.is_dirty {
            self.a_linear = mat!();
            self.b_linear = VecF::ZERO;
            circuit.stamp_linear(self);
            self.is_dirty = false;
        }

        let mut recompute_jacobian = true;
        let mut next_x = self.x;
        let mut residual = self.x;

        for i in 0..MAX_ITER {
            // ================================================================
            // Step 1: adaptive Jacobian update
            // ================================================================
            
            if recompute_jacobian || i % JACOBIAN_REFRESH_INTERVAL == 0 {
                self.a = self.a_linear;
                self.b = self.b_linear;
                circuit.stamp_dynamic(self, input);
                circuit.stamp_non_linear(&next_x, self, StampMode::AB);
                if !self.lu.decompose_square(&self.a) {
                    self.x = VecF::ZERO;
                    #[cfg(feature = "stats")] self.failed();
                    return;
                }
                recompute_jacobian = false;
            } else {
                self.b = self.b_linear;
                circuit.stamp_dynamic(self, input);
                circuit.stamp_non_linear(&next_x, self, StampMode::B);
            }

            // ================================================================
            // Step 2
            // ================================================================

            let initial_error_sq = self.a.rows().zip(&self.b).zip(&mut residual)
                .map(|((row, b), res)| {
                    let dot = row.iter().zip(&self.x)
                        .map(|(a, x)| a * x).sum::<Sample>();

                    let d = dot - b;

                    *res = d;
                    d * d
                })
                .sum::<Sample>();

            let delta_x = self.lu.solve(&residual);

            // ================================================================
            // Step 3: Backtracking line search
            // ================================================================

            let mut scale: Sample = 1.0;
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
                #[cfg(feature = "stats")] self.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] self.diverged();
    }
}

// ================================================================
// Stats
// ================================================================

#[cfg(feature = "stats")]
impl<const NS: usize, const VS: usize, const M: usize, const LEN: usize>
MnaState<NS, VS, M, LEN> {
    #[inline(always)]
    pub fn reset_stats(&mut self) {
        self.stats.m_samples = 0;
        self.stats.converged = 0;
        self.stats.diverged = 0;
        self.stats.failed = 0;
    }

    #[inline(always)]
    pub fn add_sample_count(&mut self) {
        self.stats.m_samples += 1
    }

    #[inline(always)]
    pub fn converged(&mut self) {
        self.stats.converged += 1;
    }

    #[inline(always)]
    pub fn diverged(&mut self) {
        self.stats.diverged += 1;
    }

    #[inline(always)]
    pub fn failed(&mut self) {
        self.stats.failed += 1;
    }

    #[inline(always)]
    pub fn print_stats(&self, name: &str) {
        let converged_pct = 100.0 * self.stats.converged as Sample / self.stats.m_samples as Sample;
        let diverged_pct = 100.0 * self.stats.diverged as Sample / self.stats.m_samples as Sample;
        let failed_pct = 100.0 * self.stats.failed as Sample / self.stats.m_samples as Sample;
        println!("--- Stats of {name} ---");
        println!(" > converged : {} => {converged_pct:.2} %", self.stats.converged);
        println!(" > diverged  : {} => {diverged_pct:.2} %", self.stats.diverged);
        println!(" > failed    : {} => {failed_pct:.2} %", self.stats.failed);
        println!();
    }
}
