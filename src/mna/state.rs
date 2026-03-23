use crate::matrix::*;
use crate::mna::tonestack::Block;
use crate::vector::VecF;
use crate::{vecf, mat};

pub const GND: usize = usize::MAX;

const MAX_ITER: usize = 60; // Default: 60 => Can often be lower with this robust solver
const REL_TOL_SQ: f64 = 1e-4 * 1e-4;
const ABS_TOL_SQ: f64 = 1e-6 * 1e-6;
const JACOBIAN_REFRESH_INTERVAL: usize = 7;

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
    pub a: Matrix<M, LEN>,
    pub x: VecF<M>,
    pub b: VecF<M>,
    pub a_linear: Matrix<M, LEN>,
    pub b_linear: VecF<M>,
    pub is_dirty: bool,
    pub lu: LUMatrix<M, LEN>,
    pub sample_rate: f64,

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
        is_dirty: true,
        lu: LUMatrix::INIT,
        sample_rate: 48e3,

        #[cfg(feature = "stats")]
        stats: Stats {
            m_samples: 0,
            converged: 0,
            diverged: 0,
            failed: 0,
        }
    };

    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        self.is_dirty = true;
    }

    #[inline(always)]
    pub fn stamp_resistor_linear(&mut self, n1: usize, n2: usize, r: f64) {
        let conductance = r.recip();
        if n1 != GND { self.a_linear.data[n1 * M + n1] += conductance }
        if n2 != GND { self.a_linear.data[n2 * M + n2] += conductance }
        if n1 != GND && n2 != GND {
            self.a_linear.data[n1 * M + n2] -= conductance;
            self.a_linear.data[n2 * M + n1] -= conductance;
        }
    }

    #[inline(always)]
    pub fn stamp_capacitor_a(&mut self, n1: usize, n2: usize, capacitance: f64) {
        let gc = 2.0 * self.sample_rate * capacitance;

        if n1 != GND { self.a_linear.data[n1 * M + n1] += gc }
        if n2 != GND { self.a_linear.data[n2 * M + n2] += gc }
        if n1 != GND && n2 != GND {
            self.a_linear.data[n1 * M + n2] -= gc;
            self.a_linear.data[n2 * M + n1] -= gc;
        }
    }

    #[inline(always)]
    pub fn stamp_capacitor_b(&mut self, n1: usize, n2: usize, z_state: f64) {
        // The z_state *is* the history current source I_eq.
        // Current flows from n2 to n1.
        if n1 != GND { self.b[n1] += z_state }
        if n2 != GND { self.b[n2] -= z_state }
    }

    // Updates the capacitor's history state 'z' for the next time step.
    #[inline(always)]
    pub fn update_capacitor_state(
        &mut self,
        v_n1: f64,
        v_n2: f64,
        capacitance: f64,
        z_state: &mut f64,
    ) {
        let gc = 2.0 * self.sample_rate * capacitance;
        let vc = v_n1 - v_n2; // Current voltage across the capacitor
        *z_state = 2.0 * gc * vc - *z_state;
    }

    #[inline(always)]
    pub fn stamp_inductor_a(&mut self, n1: usize, n2: usize, inductance: f64) {
        let gl = 1.0 / (2.0 * self.sample_rate * inductance);

        if n1 != GND { self.a_linear.data[n1 * M + n1] += gl }
        if n2 != GND { self.a_linear.data[n2 * M + n2] += gl }
        if n1 != GND && n2 != GND {
            self.a_linear.data[n1 * M + n2] -= gl;
            self.a_linear.data[n2 * M + n1] -= gl;
        }
    }

    #[inline(always)]
    pub fn stamp_inductor_b(&mut self, n1: usize, n2: usize, z_state: f64) {
        if n1 != GND { self.b[n1] -= z_state }
        if n2 != GND { self.b[n2] += z_state }
    }

    #[inline(always)]
    pub fn update_inductor_state(
        &mut self,
        v_n1: f64,
        v_n2: f64,
        inductance: f64,
        z_state: &mut f64
    ) {
        let gl = 1.0 / (2.0 * self.sample_rate * inductance);
        let vl = v_n1 - v_n2;
        *z_state += 2.0 * gl * vl;
    }

    #[inline(always)]
    pub fn stamp_voltage_source_a(&mut self, n_p: usize, n_n: usize, v_idx: usize) {
        let idx = NS + v_idx;
        if n_p != GND {
            self.a_linear.data[n_p * M + idx] += 1.0;
            self.a_linear.data[idx * M + n_p] += 1.0;
        }
        if n_n != GND {
            self.a_linear.data[n_n * M + idx] -= 1.0;
            self.a_linear.data[idx * M + n_n] -= 1.0;
        }
    }

    #[inline(always)]
    pub fn stamp_voltage_source_b(&mut self, v_idx: usize, voltage: f64) {
        // Use '=' instead of '+=' as it's the only source here
        self.b[NS + v_idx] = voltage;
    }

    #[inline(always)]
    pub fn stamp_current_source(&mut self, n1: usize, n2: usize, i: f64) {
        if n1 != GND { self.b[n1] -= i };
        if n2 != GND { self.b[n2] += i };
    }

    #[inline(always)]
    pub fn stamp_conductance(&mut self, n1: usize, n2: usize, g: f64) {
        if n1 != GND { self.a.data[n1 * M + n1] += g }
        if n2 != GND { self.a.data[n2 * M + n2] += g }
        if n1 != GND && n2 != GND {
            self.a.data[n1 * M + n2] -= g;
            self.a.data[n2 * M + n1] -= g;
        }
    }

    #[inline(always)]
    pub fn stamp_opamp_ideal(&mut self, n_p: usize, n_n: usize, n_out: usize, v_idx: usize) {
        let idx = NS + v_idx;

        if n_p != GND { self.a_linear.data[idx * M + n_p] += 1.0 }
        if n_n != GND { self.a_linear.data[idx * M + n_n] -= 1.0 }
        if n_out != GND { self.a_linear.data[n_out * M + idx] += 1.0 }
    }
}

impl<const NS: usize, const VS: usize, const M: usize, const LEN: usize>
MnaState<NS, VS, M, LEN> {
    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    pub fn calculate_residual_norm<T: Block<NS, VS, M, LEN>>(
        &mut self,
        block: &T,
        x_guess: &VecF<M>,
        v_in: f64,
    ) -> f64 {
        self.a = self.a_linear;
        self.b = self.b_linear;
        block.stamp_dynamic(self, v_in);
        block.stamp_non_linear(x_guess, self, StampMode::AB);

        self.a.rows().zip(&self.b).map(|(row, b)| {
            let dot = row.iter().zip(x_guess)
                .map(|(a, x)| a * x).sum::<f64>();

            let d = dot - b;
            
            d * d
        })
        .sum()
    }

    /// non-linear adpative line search
    #[inline(always)]
    #[cfg(not(target_feature = "neon"))]
    pub fn solve<T: Block<NS, VS, M, LEN>>(&mut self, block: &T, input: f64) {
        #[cfg(feature = "stats")] self.add_sample_count();

        if self.is_dirty {
            self.a_linear = mat!();
            self.b_linear = VecF::ZERO;
            block.stamp_linear(self);
            self.is_dirty = false;
        }

        let mut recompute_jacobian = true;
        let mut next_x = vecf!();
        let mut residual = vecf!();

        for i in 0..MAX_ITER {
            // --- Step 1: adaptive Jacobian update ---
            
            if recompute_jacobian || i % JACOBIAN_REFRESH_INTERVAL == 0 {
                self.a = self.a_linear;
                self.b = self.b_linear;
                block.stamp_dynamic(self, input);
                let x = &self.x as *const VecF<M>;
                unsafe { block.stamp_non_linear(&*x, self, StampMode::AB) }
                if !self.lu.decompose(&self.a) {
                    self.x = VecF::ZERO;
                    #[cfg(feature = "stats")] self.failed();
                    return;
                }
                recompute_jacobian = false;
            } else {
                self.b = self.b_linear;
                block.stamp_dynamic(self, input);
                let x = &self.x as *const VecF<M>;
                unsafe { block.stamp_non_linear(&*x, self, StampMode::B) }
            }

            // --- Step 2 ---

            let initial_error_sq = self.a.rows().zip(&self.b).zip(&mut residual)
                .map(|((row, b), res)| {
                    let dot = row.iter().zip(&self.x)
                        .map(|(a, x)| a * x).sum::<f64>();

                    let d = dot - b;

                    *res = d;
                    d * d
                })
                .sum::<f64>();

            let delta_x = self.lu.solve(&residual);

            // --- Step 3: Backtracking line search ---

            let mut scale = 1f64;
            let mut improved = false;

            for _ in 0..5 {
                for j in 0..M {
                    next_x[j] = self.x[j] - scale * delta_x[j]
                }

                if self.calculate_residual_norm(block, &next_x, input) < initial_error_sq {
                    improved = true;
                    break
                }
                scale *= 0.5;
            }

            if !improved { recompute_jacobian = true }

            // --- Step 4: Check convergence ---
            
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

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn calculate_residual_norm<T: Block<NS, VS, M, LEN>>(
        &mut self,
        block: &T,
        x_guess: &VecF<M>,
        v_in: f64,
    ) -> f64 {
        self.a = self.a_linear;
        self.b = self.b_linear;
        block.stamp_dynamic(self, v_in);
        block.stamp_non_linear(x_guess, self, StampMode::AB);

        self.a.rows().zip(&self.b).map(|(row, b)| {
            let mut r_chunk = row.chunks_exact(4);
            let mut x_chunk = x_guess.chunks_exact(4);
            let dot = r_chunk.by_ref().zip(x_chunk.by_ref()).map(|(a, x)| unsafe {
                use core::arch::aarch64::*;

                let a0 = vld1q_f64(a[0..2].as_ptr());
                let a2 = vld1q_f64(a[2..4].as_ptr());
                let x0 = vld1q_f64(x[0..2].as_ptr());
                let x2 = vld1q_f64(x[2..4].as_ptr());
                let mut dot = vmulq_f64(a0, x0);
                dot = vfmaq_f64(dot, a2, x2);
                vaddvq_f64(dot)
            })
            .sum::<f64>();

            let rem = r_chunk.remainder().iter().zip(x_chunk.remainder())
                .map(|(a, b)| a * b).sum::<f64>();

            let d = dot + rem - b;
            
            d * d
        })
        .sum()
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn solve<T: Block<NS, VS, M, LEN>>(&mut self, block: &T, input: f64) {
        #[cfg(feature = "stats")] self.add_sample_count();

        if self.is_dirty {
            self.a_linear = mat!();
            self.b_linear = VecF::ZERO;
            block.stamp_linear(self);
            self.is_dirty = false;
        }

        let mut recompute_jacobian = true;
        let mut next_x = vecf!();
        let mut residual = vecf!();

        for i in 0..MAX_ITER {
            // --- Step 1: adaptive Jacobian update ---
            
            if recompute_jacobian || i % JACOBIAN_REFRESH_INTERVAL == 0 {
                self.a = self.a_linear;
                self.b = self.b_linear;
                block.stamp_dynamic(self, input);
                let x = &self.x as *const VecF<M>;
                unsafe { block.stamp_non_linear(&*x, self, StampMode::AB) }
                if !self.lu.decompose(&self.a) {
                    self.x = VecF::ZERO;
                    #[cfg(feature = "stats")] self.failed();
                    return;
                }
                recompute_jacobian = false;
            } else {
                self.b = self.b_linear;
                block.stamp_dynamic(self, input);
                let x = &self.x as *const VecF<M>;
                unsafe { block.stamp_non_linear(&*x, self, StampMode::B) }
            }

            // --- Step 2 ---

            let initial_error_sq = self.a.rows().zip(&self.b).zip(&mut residual)
                .map(|((row, b), res)| {
                    use core::arch::aarch64::*;

                    let mut r_chunk = row.chunks_exact(4);
                    let mut x_chunk = self.x.chunks_exact(4);

                    let dot = r_chunk.by_ref().zip(x_chunk.by_ref())
                        .map(|(a, x)| unsafe {
                            let a0 = vld1q_f64(a[0..2].as_ptr());
                            let a2 = vld1q_f64(a[2..4].as_ptr());
                            let x0 = vld1q_f64(x[0..2].as_ptr());
                            let x2 = vld1q_f64(x[2..4].as_ptr());
                            let mut dot = vmulq_f64(a0, x0);
                            dot = vfmaq_f64(dot, a2, x2);
                            vaddvq_f64(dot)
                        })
                        .sum::<f64>();

                    let rem = r_chunk.remainder().iter()
                        .zip(x_chunk.remainder())
                        .map(|(a, b)| a * b).sum::<f64>();

                    let d = dot + rem - b;
                    *res = d;
                    d * d
                })
                .sum::<f64>();

            let delta_x = self.lu.solve(&residual);

            // --- Step 3: Backtracking line search ---

            let mut scale = 1f64;
            let mut improved = false;

            for _ in 0..5 {
                use core::arch::aarch64::*;

                let mut next_x_chunks = next_x.chunks_exact_mut(4);
                let mut x_chunk = self.x.chunks_exact(4);
                let mut delta_x_chunks = delta_x.chunks_exact(4);

                next_x_chunks.by_ref().zip(x_chunk.by_ref()).zip(delta_x_chunks.by_ref())
                    .for_each(|((nx, x), dx)| unsafe {
                        let scv = vdupq_n_f64(-scale);
                        let mut x02 = vld1q_f64(x[0..2].as_ptr());
                        let mut x24 = vld1q_f64(x[2..4].as_ptr());
                        let dx02 = vld1q_f64(dx[0..2].as_ptr());
                        let dx24 = vld1q_f64(dx[2..4].as_ptr());
                        x02 = vfmaq_f64(x02, dx02, scv);
                        x24 = vfmaq_f64(x24, dx24, scv);
                        vst1q_f64(nx[0..2].as_mut_ptr(), x02);
                        vst1q_f64(nx[2..4].as_mut_ptr(), x24);
                    });

                next_x_chunks.into_remainder().iter_mut()
                    .zip(x_chunk.remainder())
                    .zip(delta_x_chunks.remainder())
                    .for_each(|((nx, x), dx)| {
                        *nx = x - scale * dx
                    });

                if self.calculate_residual_norm(block, &next_x, input) < initial_error_sq {
                    improved = true;
                    break
                }
                scale *= 0.5;
            }

            if !improved { recompute_jacobian = true }

            // --- Step 4: Check convergence ---
            
            use core::arch::aarch64::*;
            let mut x_chunks = self.x.chunks_exact(4);
            let mut nx_chunks = next_x.chunks_exact(4);

            let VecF { data: [mut delta_norm_sq, mut x_norm_sq] } = x_chunks.by_ref()
                .zip(nx_chunks.by_ref())
                .map(|(x, nx)| unsafe {
                    let x0 = vld1q_f64(x[0..2].as_ptr());
                    let x2 = vld1q_f64(x[2..4].as_ptr());
                    let nx0 = vld1q_f64(nx[0..2].as_ptr());
                    let nx2 = vld1q_f64(nx[2..4].as_ptr());

                    let d0 = vsubq_f64(nx0, x0);
                    let d2 = vsubq_f64(nx2, x2);
                    let d_sq0 = vmulq_f64(d0, d0);
                    let d_sq2 = vmulq_f64(d2, d2);
                    let nx_sq0 = vmulq_f64(nx0, nx0);
                    let nx_sq2 = vmulq_f64(nx2, nx2);

                    let d_add = vaddq_f64(d_sq0, d_sq2);
                    let nx_add = vaddq_f64(nx_sq0, nx_sq2);

                    let delta_norm_sq = vaddvq_f64(d_add);
                    let x_norm_sq = vaddvq_f64(nx_add);

                    vecf!(2 => delta_norm_sq, x_norm_sq)
                })
                .sum::<VecF::<2>>();

            x_chunks.remainder().iter()
                .zip(nx_chunks.remainder())
                .for_each(|(x, nx)| {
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

impl<const NS: usize, const VS: usize, const M: usize, const LEN: usize>
MnaState<NS, VS, M, LEN> {
    #[cfg(feature = "stats")]
    #[inline(always)]
    pub fn reset_stats(&mut self) {
        self.stats.m_samples = 0;
        self.stats.converged = 0;
        self.stats.diverged = 0;
        self.stats.failed = 0;
    }

    #[cfg(feature = "stats")]
    #[inline(always)]
    pub fn add_sample_count(&mut self) {
        self.stats.m_samples += 1
    }

    #[cfg(feature = "stats")]
    #[inline(always)]
    pub fn converged(&mut self) {
        self.stats.converged += 1;
    }

    #[cfg(feature = "stats")]
    #[inline(always)]
    pub fn diverged(&mut self) {
        self.stats.diverged += 1;
    }

    #[cfg(feature = "stats")]
    #[inline(always)]
    pub fn failed(&mut self) {
        self.stats.failed += 1;
    }

    #[cfg(feature = "stats")]
    #[inline(always)]
    pub fn print_stats(&self, name: &str) {
        println!("--- Stats of {name} ---");
        println!(" > converged : {} => {:.2} %", self.stats.converged, 100.0 * self.stats.converged as f64 / self.stats.m_samples as f64);
        println!(" > diverged  : {} => {:.2} %", self.stats.diverged, 100.0 * self.stats.diverged as f64 / self.stats.m_samples as f64);
        println!(" > failed    : {} => {:.2} %", self.stats.failed, 100.0 * self.stats.failed as f64 / self.stats.m_samples as f64);
        println!();
    }
}
