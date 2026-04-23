use core::arch::aarch64::*;

use math::matrix::*;
use math::vector::VecF;
use math::lu::LUMatrix;
use math::{vecf, mat};

use crate::circuit::Circuit;

pub const GND: usize = usize::MAX;

#[derive(Clone, Copy)]
pub enum StampMode {
    AB(bool),
    B,
}

/// ELEM => (NODES + Voltage Sources)
/// LEN => ELEM * ELEM
pub struct MnaState<const NODES: usize, const ELEM: usize, const LEN: usize> {
    pub a: Matrix<LEN, ELEM>,
    pub x: VecF<ELEM>,
    pub b: VecF<ELEM>,
    /// cached topology
    pub a_linear: Matrix<LEN, ELEM>,
    pub b_linear: VecF<ELEM>,
    pub lu: LUMatrix<LEN, ELEM>,
    pub lu_linear: LUMatrix<LEN, ELEM>,
    // pub non_linear: Matrix<>,
    pub sample_rate: f64,
    pub is_dirty: bool,

    // --- debug stats ---
    #[cfg(feature = "stats")]
    pub stats: Stats
}

impl<const NODES: usize, const ELEM: usize, const LEN: usize>
Default for MnaState<NODES, ELEM, LEN> {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl<const NODES: usize, const ELEM: usize, const LEN: usize>
MnaState<NODES, ELEM, LEN> {
    pub const DEFAULT: Self = Self {
        a: mat!(),
        x: vecf!(),
        b: vecf!(),
        a_linear: mat!(),
        b_linear: vecf!(),
        lu: LUMatrix::INIT,
        lu_linear: LUMatrix::INIT,
        // non_linear: vecf!(),
        sample_rate: 48e3,
        is_dirty: true,

        #[cfg(feature = "stats")]
        stats: Stats::DEFAULT,
    };

    pub const fn new(sample_rate: f64) -> Self {
        Self {
            a: mat!(),
            x: vecf!(),
            b: vecf!(),
            a_linear: mat!(),
            b_linear: vecf!(),
            lu: LUMatrix::INIT,
            lu_linear: LUMatrix::INIT,
            // non_linear: vecf!(),
            sample_rate: sample_rate,
            is_dirty: true,

            #[cfg(feature = "stats")]
            stats: Stats::DEFAULT,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        self.is_dirty = true;
    }

    // ================================================================
    // Linear stamps
    // ================================================================

    #[inline(always)]
    pub fn stamp_resistor(&mut self, n1: usize, n2: usize, r: f64) {
        let gr = r.recip();

        if n1 != GND { self.a_linear[n1 * ELEM + n1] += gr }
        if n2 != GND { self.a_linear[n2 * ELEM + n2] += gr }
        if n1 != GND && n2 != GND {
            self.a_linear[n1 * ELEM + n2] -= gr;
            self.a_linear[n2 * ELEM + n1] -= gr;
        }
    }

    #[inline(always)]
    pub fn stamp_capacitor(&mut self, n1: usize, n2: usize, c: f64) {
        let gc = 2.0 * self.sample_rate * c;

        if n1 != GND { self.a_linear[n1 * ELEM + n1] += gc }
        if n2 != GND { self.a_linear[n2 * ELEM + n2] += gc }
        if n1 != GND && n2 != GND {
            self.a_linear[n1 * ELEM + n2] -= gc;
            self.a_linear[n2 * ELEM + n1] -= gc;
        }
    }

    #[inline(always)]
    pub fn stamp_inductor(&mut self, n1: usize, n2: usize, l: f64) {
        let gl = 1.0 / (2.0 * self.sample_rate * l);

        if n1 != GND { self.a_linear[n1 * ELEM + n1] += gl }
        if n2 != GND { self.a_linear[n2 * ELEM + n2] += gl }
        if n1 != GND && n2 != GND {
            self.a_linear[n1 * ELEM + n2] -= gl;
            self.a_linear[n2 * ELEM + n1] -= gl;
        }
    }

    // ================================================================
    // Stamp voltage source
    // ================================================================

    #[inline(always)]
    pub fn stamp_voltage_source_a(&mut self, n_p: usize, n_n: usize, v_idx: usize) {
        let idx = NODES + v_idx;
        if n_p != GND {
            self.a_linear[n_p * ELEM + idx] += 1.0;
            self.a_linear[idx * ELEM + n_p] += 1.0;
        }
        if n_n != GND {
            self.a_linear[n_n * ELEM + idx] -= 1.0;
            self.a_linear[idx * ELEM + n_n] -= 1.0;
        }
    }

    #[inline(always)]
    pub fn stamp_voltage_source_b(&mut self, v_idx: usize, voltage: f64) {
        self.b[NODES + v_idx] = voltage;
    }

    #[inline(always)]
    pub fn stamp_opamp_ideal(&mut self, n_p: usize, n_n: usize, n_o: usize, v_idx: usize) {
        let idx = NODES + v_idx;

        if n_p != GND { self.a_linear[idx * ELEM + n_p] += 1.0 }
        if n_n != GND { self.a_linear[idx * ELEM + n_n] -= 1.0 }
        if n_o != GND { self.a_linear[n_o * ELEM + idx] += 1.0 }
    }

    #[inline(always)]
    pub fn stamp_opamp_non_ideal(
        &mut self, 
        n_p: usize, 
        n_n: usize, 
        n_o: usize, 
        v_idx: usize, 
        gain: f64,
        r_out: f64
    ) {
        let idx = NODES + v_idx;

        if n_p != GND { self.a_linear[idx * ELEM + n_p] += 1.0; }
        if n_n != GND { self.a_linear[idx * ELEM + n_n] -= 1.0; }
        if n_o != GND {
            self.a_linear[idx * ELEM + n_o] -= gain.recip(); 
            self.a_linear[idx * ELEM + idx] -= r_out / gain;
            self.a_linear[n_o * ELEM + idx] += 1.0;
        }
    }

    // ================================================================
    // Non-linear stamps
    // ================================================================

    #[inline(always)]
    pub fn stamp_current_source(&mut self, n1: usize, n2: usize, i: f64) {
        if n1 != GND { self.b[n1] -= i };
        if n2 != GND { self.b[n2] += i };
    }

    #[inline(always)]
    pub fn stamp_conductance(&mut self, n1: usize, n2: usize, g: f64, update_lu: bool) {
        if n1 != GND { self.a[n1 * ELEM + n1] += g }
        if n2 != GND { self.a[n2 * ELEM + n2] += g }
        if n1 != GND && n2 != GND {
            self.a[n1 * ELEM + n2] -= g;
            self.a[n2 * ELEM + n1] -= g;
        }

        if !update_lu { return }

        if n1 != GND { self.lu.lu[n1 * ELEM + n1] += g }
        if n2 != GND { self.lu.lu[n2 * ELEM + n2] += g }
        if n1 != GND && n2 != GND {
            self.lu.lu[n1 * ELEM + n2] -= g;
            self.lu.lu[n2 * ELEM + n1] -= g;
        }
    }

    #[inline(always)]
    pub fn stamp_transconductance(&mut self, np: usize, ng: usize, nk: usize, g_m: f64, update_lu: bool) {
        self.a[np * ELEM + ng] += g_m;
        self.a[np * ELEM + nk] -= g_m;
        self.a[nk * ELEM + ng] -= g_m;
        self.a[nk * ELEM + nk] += g_m;

        if !update_lu { return }

        self.lu.lu[np * ELEM + ng] += g_m;
        self.lu.lu[np * ELEM + nk] -= g_m;
        self.lu.lu[nk * ELEM + ng] -= g_m;
        self.lu.lu[nk * ELEM + nk] += g_m;
    }

    // ================================================================
    // Z-state
    // ================================================================

    #[inline(always)]
    pub fn stamp_capacitor_z_state(&mut self, n1: usize, n2: usize, z_state: f64) {
        if n1 != GND { self.b[n1] += z_state }
        if n2 != GND { self.b[n2] -= z_state }
    }

    #[inline(always)]
    pub fn stamp_inductor_z_state(&mut self, n1: usize, n2: usize, z_state: f64) {
        if n1 != GND { self.b[n1] -= z_state }
        if n2 != GND { self.b[n2] += z_state }
    }

    #[inline(always)]
    pub fn update_capacitor_z_state(
        &mut self,
        v_n1: f64,
        v_n2: f64,
        c: f64,
        z_state: &mut f64,
    ) {
        let gc = 2.0 * self.sample_rate * c;
        let vc = v_n1 - v_n2;
        *z_state = 2.0 * gc * vc - *z_state;
    }

    #[inline(always)]
    pub fn update_inductor_z_state(
        &mut self,
        v_n1: f64,
        v_n2: f64,
        l: f64,
        z_state: &mut f64
    ) {
        let gl = 1.0 / (2.0 * self.sample_rate * l);
        let vl = v_n1 - v_n2;
        *z_state += 2.0 * gl * vl;
    }

    // ================================================================
    // Switch
    // ================================================================

    #[inline(always)]
    pub fn stamp_switch(&mut self, n1: usize, n2: usize, closed: bool) {
        let g = if closed { 1.0 } else { 0.0 };

        if n1 != GND { self.a_linear[n1 * ELEM + n1] += g }
        if n2 != GND { self.a_linear[n2 * ELEM + n2] += g }
        if n1 != GND && n2 != GND {
            self.a_linear[n1 * ELEM + n2] -= g;
            self.a_linear[n2 * ELEM + n1] -= g;
        }
    }
}

const MAX_ITER: usize = 40;
const JACOBIAN_REFRESH_INTERVAL: usize = 5;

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
        let row_start = linear_end * ELEM;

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

            unsafe {
                self.lu.lu.data.get_unchecked_mut(..row_start)
                    .copy_from_slice(self.lu_linear.lu.data.get_unchecked(..row_start));
                self.lu.perm.data.get_unchecked_mut(..linear_end)
                    .copy_from_slice(self.lu_linear.perm.data.get_unchecked(..linear_end));
            }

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
                unsafe {
                    self.lu.lu.data.get_unchecked_mut(row_start..)
                        .copy_from_slice(self.lu_linear.lu.data.get_unchecked(row_start..));
                    self.lu.perm.data.get_unchecked_mut(linear_end..)
                        .copy_from_slice(self.lu_linear.perm.data.get_unchecked(linear_end..));
                }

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
        let row_start = linear_end * ELEM;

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

            unsafe {
                self.lu.lu.data.get_unchecked_mut(..row_start)
                    .copy_from_slice(self.lu_linear.lu.data.get_unchecked(..row_start));
                self.lu.perm.data.get_unchecked_mut(..linear_end)
                    .copy_from_slice(self.lu_linear.perm.data.get_unchecked(..linear_end));
            }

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
                // self.lu.lu = self.lu_linear.lu;
                // self.lu.perm = self.lu_linear.perm;
                unsafe {
                    self.lu.lu.data.get_unchecked_mut(row_start..)
                        .copy_from_slice(self.lu_linear.lu.data.get_unchecked(row_start..));
                    self.lu.perm.data.get_unchecked_mut(linear_end..)
                        .copy_from_slice(self.lu_linear.perm.data.get_unchecked(linear_end..));
                }

                self.a = self.a_linear;
                circuit.stamp_non_linear(&next_x, self, StampMode::AB(true));

                // if !self.lu.factorize(&self.a) {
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
                .map(|((row, b), res)| {
                    let dot = row.iter().zip(&self.x)
                        .map(|(a, x)| a * x).sum::<f64>();

                    let d = dot - b;

                    *res = d;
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

// ================================================================
// Stats
// ================================================================

#[cfg(feature = "stats")]
pub struct Stats {
    pub max_iter: usize,
    pub total_iter: usize,
    pub max_refactor: usize,
    pub total_refactor: usize,
    pub converged: usize,
    pub diverged: usize,
    pub failed: usize,
}

#[cfg(feature = "stats")]
impl Stats {
    const DEFAULT: Self = Self {
        max_iter: 0,
        total_iter: 0,
        max_refactor: 0,
        total_refactor: 0,
        converged: 0,
        diverged: 0,
        failed: 0,
    };
}

#[cfg(feature = "stats")]
impl<const NODES: usize, const ELEM: usize, const LEN: usize>
MnaState<NODES, ELEM, LEN> {
    #[inline(always)]
    pub fn reset_stats(&mut self) {
        self.stats.max_iter = 0;
        self.stats.total_iter = 0;
        self.stats.max_refactor = 0;
        self.stats.total_refactor = 0;
        self.stats.converged = 0;
        self.stats.diverged = 0;
        self.stats.failed = 0;
    }

    #[inline(always)]
    pub fn max_iter(&mut self, iter: usize) {
        self.stats.total_iter += 1;
        if iter > self.stats.max_iter {
            self.stats.max_iter = iter;
        }
    }

    #[inline(always)]
    pub fn max_refactor(&mut self, count: usize) {
        self.stats.total_refactor += count;
        if count > self.stats.max_refactor {
            self.stats.max_refactor = count
        }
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
    pub fn print_stats(&self, name: &str, num_samples: f64) {
        let converged_pct = 100.0 * self.stats.converged as f64 / num_samples;
        let diverged_pct = 100.0 * self.stats.diverged as f64 / num_samples;
        let failed_pct = 100.0 * self.stats.failed as f64 / num_samples;
        println!("--- Stats of {name} ---");
        println!(" > max_iter            : {}x", self.stats.max_iter);
        println!(" > iter per sample     : {:.2}x", self.stats.total_iter as f64 / num_samples);
        println!(" > max_refactor        : {}x", self.stats.max_refactor);
        println!(" > refactor per sample : {:.2}x", self.stats.total_refactor as f64 / num_samples);
        println!("   --------------------");
        println!(" > converged           : {} => {converged_pct:.2} %", self.stats.converged);
        println!(" > diverged            : {} => {diverged_pct:.2} %", self.stats.diverged);
        println!(" > failed              : {} => {failed_pct:.2} %", self.stats.failed);
        println!();
    }
}
