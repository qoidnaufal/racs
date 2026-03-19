use crate::vector::*;
use crate::matrix::Matrix;
use crate::vecf64;
use crate::mat;

use super::solver::{MnaSolver, StampMode};

pub struct SubCircuit<T, const NS: usize, const VS: usize, const M: usize, const LEN: usize> {
    pub tone_stack: T,
    pub mna: MnaSolver<NS, VS, M, LEN>
}

impl<T, const NS: usize, const VS: usize, const M: usize, const LEN: usize>
SubCircuit<T, NS, VS, M, LEN>
where
    T: ToneStack<NS, VS, M, LEN>
{
    pub const fn new() -> Self {
        Self {
            tone_stack: T::INIT,
            mna: MnaSolver::DEFAULT,
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.mna.set_sample_rate(sample_rate);
    }

    #[inline(always)]
    pub fn set_dirty(&mut self) {
        self.mna.is_dirty = true;
    }

    #[inline(always)]
    pub fn process(&mut self, input: f64) -> f64 {
        self.tone_stack.process(&mut self.mna, input)
    }
}

const MAX_ITER: usize = 60; // Default: 60 => Can often be lower with this robust solver
const REL_TOL_SQ: f64 = 1e-4 * 1e-4;
const ABS_TOL_SQ: f64 = 1e-6 * 1e-6;
const JACOBIAN_REFRESH_INTERVAL: usize = 7;

pub trait ToneStack<const NS: usize, const VS: usize, const M: usize, const LEN: usize> {
    const INIT: Self;

    fn stamp_linear(&self, mna: &mut MnaSolver<NS, VS, M, LEN>);
    fn stamp_dynamic(&self, mna: &mut MnaSolver<NS, VS, M, LEN>, v_in: f64);
    fn stamp_non_linear(&self, x: &VecF64<M>, mna: &mut MnaSolver<NS, VS, M, LEN>, mode: StampMode);
    fn process(&mut self, mna: &mut MnaSolver<NS, VS, M, LEN>, v_in: f64) -> f64;

    #[inline(always)]
    fn calculate_residual_norm(
        &self,
        mna: &mut MnaSolver<NS, VS, M, LEN>,
        x_guess: &VecF64<M>,
        v_in: f64,
    ) -> f64 {
        mna.a = mna.a_linear;
        mna.b = mna.b_linear;
        self.stamp_dynamic(mna, v_in);
        self.stamp_non_linear(x_guess, mna, StampMode::AB);

        mna.a.chunks().zip(&mna.b).map(|(row, b)| {
            let dot = row.iter().zip(x_guess)
                .map(|(a, x)| a * x).sum::<f64>();
            let d = dot - b;
            d * d
        })
        .sum()
    }

    /// non-linear adpative line search
    #[inline(always)]
    fn solve(&self, mna: &mut MnaSolver<NS, VS, M, LEN>, input: f64) {
        #[cfg(feature = "stats")] mna.add_samples();

        if mna.is_dirty {
            mna.a_linear = mat!();
            mna.b_linear = VecF64::ZERO;
            self.stamp_linear(mna);
            mna.is_dirty = false;
        }

        let mut recompute_jacobian = true;
        let mut next_x = vecf64!();
        let mut residual = vecf64!();

        for i in 0..MAX_ITER {
            // --- Step 1: adaptive Jacobian update ---
            
            if recompute_jacobian || i % JACOBIAN_REFRESH_INTERVAL == 0 {
                mna.a = mna.a_linear;
                mna.b = mna.b_linear;
                self.stamp_dynamic(mna, input);
                let x = &mna.x as *const VecF64<M>;
                unsafe { self.stamp_non_linear(&*x, mna, StampMode::AB) }
                if !mna.lu.decompose(&mna.a) {
                    mna.x = VecF64::ZERO;
                    #[cfg(feature = "stats")] mna.failed();
                    return;
                }
                recompute_jacobian = false;
            } else {
                mna.b = mna.b_linear;
                self.stamp_dynamic(mna, input);
                let x = &mna.x as *const VecF64<M>;
                unsafe { self.stamp_non_linear(&*x, mna, StampMode::B) }
            }

            // --- Step 2 ---

            let mut initial_error_sq = 0.0;

            mna.a.chunks().zip(&mna.b).zip(&mut residual)
                .for_each(|((row, b), res)| {
                    let dot = row.iter().zip(&mna.x)
                        .map(|(a, x)| a * x).sum::<f64>();
                    let d = dot - b;
                    *res = d;
                    initial_error_sq += d * d;
                });

            let delta_x = mna.lu.solve(&residual);

            // --- Step 3: Backtracking line search ---

            let mut scale = 1f64;
            let mut improved = false;

            for _ in 0..5 {
                for j in 0..M {
                    next_x[j] = mna.x[j] - scale * delta_x[j]
                }

                if self.calculate_residual_norm(mna, &next_x, input) < initial_error_sq {
                    improved = true;
                    break
                }

                scale *= 0.5;
            }

            if !improved { recompute_jacobian = true }

            // --- Step 4: Check final convergence ---
            
            let mut delta_norm_sq = 0.0;
            let mut x_norm_sq = 0.0;

            next_x.iter().zip(&mna.x).for_each(|(nx, x)| {
                let d = nx - x;
                delta_norm_sq += d * d;
                x_norm_sq += nx * nx;
            });

            mna.x = next_x;

            if delta_norm_sq < x_norm_sq * REL_TOL_SQ || delta_norm_sq < ABS_TOL_SQ {
                #[cfg(feature = "stats")] mna.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] mna.diverged();
    }
}
