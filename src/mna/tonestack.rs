use crate::vector::*;
use crate::matrix::Matrix;
use crate::vecf64;
use crate::mat;

use super::solver::{MnaSolver, StampMode};

pub struct SubCircuit<T, const NS: usize, const VS: usize, const M: usize> {
    pub tone_stack: T,
    pub mna: MnaSolver<NS, VS, M>
}

impl<T, const NS: usize, const VS: usize, const M: usize> SubCircuit<T, NS, VS, M>
where
    T: ToneStack<NS, VS, M>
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

pub trait ToneStack<const NS: usize, const VS: usize, const M: usize> {
    const INIT: Self;

    fn stamp_linear(&self, mna: &mut MnaSolver<NS, VS, M>);
    fn stamp_dynamic(&self, mna: &mut MnaSolver<NS, VS, M>, v_in: f64);
    fn stamp_non_linear(&self, x: &VecF64<M>, mna: &mut MnaSolver<NS, VS, M>, mode: StampMode);
    fn process(&mut self, mna: &mut MnaSolver<NS, VS, M>, v_in: f64) -> f64;

    fn calculate_residual_norm(
        &self,
        mna: &mut MnaSolver<NS, VS, M>,
        v_in: f64,
        x_guess: &VecF64<M>,
    ) -> f64 {
        mna.a = mna.a_linear;
        mna.b = mna.b_linear;
        self.stamp_dynamic(mna, v_in);
        self.stamp_non_linear(x_guess, mna, StampMode::AB);

        let residual = mna.a * x_guess - mna.b;
        residual.iter().map(|val| val.powi(2)).sum()
    }

    fn solve_non_linear_adaptive_line_search(&self, mna: &mut MnaSolver<NS, VS, M>, input: f64) {
        mna.m_samples += 1;

        if mna.is_dirty {
            mna.a_linear = mat!();
            mna.b_linear = VecF64::ZERO;
            self.stamp_linear(mna);
            mna.is_dirty = false;
        }

        let mut recompute_jacobian = true;

        for i in 0..MAX_ITER {
            // --- Step 1: adaptive Jacobian update ---

            if recompute_jacobian || (i > 0 && i % JACOBIAN_REFRESH_INTERVAL == 0) {
                mna.a = mna.a_linear;
                mna.b = mna.b_linear;
                self.stamp_dynamic(mna, input);
                let x = &mna.x as *const VecF64<M>;
                unsafe { self.stamp_non_linear(&*x, mna, StampMode::AB) }
                if !mna.lu.decompose(&mna.a) {
                    mna.x = VecF64::ZERO;
                    mna.failed += 1;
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

            let mut residual = vecf64!();

            residual.iter_mut()
                .zip(mna.b.iter())
                .zip(mna.a.iter())
                .for_each(|((res, b), a)| {
                    let sum = a.iter().zip(mna.x.iter())
                        .map(|(r, factor)| r * factor)
                        .sum::<f64>();
                    *res = sum - b
                });

            let initial_error_sq = residual.iter().map(|val| val.powi(2)).sum();

            let mut delta_x = vecf64!();
            mna.lu.solve_in_place(&residual, &mut delta_x);

            // --- Step 3: Backtracking line search ---

            let mut scale = 1f64;
            let mut next_x = vecf64!();

            for j in 0..5 {
                next_x.iter_mut()
                    .zip(mna.x.iter()
                    .zip(delta_x.iter()))
                    .for_each(|(nx, (x, dx))| *nx = x - scale * dx);
                let new_error_sq = self.calculate_residual_norm(mna, input, &next_x);
                if new_error_sq < initial_error_sq { break }
                scale *= 0.5;
                if j == 4 { recompute_jacobian = true } // if we backtracked fully, Jacobian is bad
            }

            // --- Step 4: Check final convergence ---

            let delta_norm_sq: f64 = (next_x - mna.x).map(|val| val.powi(2)).iter().sum();
            let x_norm_sq: f64 = next_x.map(|val| val.powi(2)).iter().sum();

            mna.x = next_x;

            if delta_norm_sq < x_norm_sq * REL_TOL_SQ || delta_norm_sq < ABS_TOL_SQ {
                mna.converged += 1;
                return;
            }
        }
        mna.diverged += 1;
    }
}
