use crate::vector::*;
use crate::matrix::Matrix;
use crate::mna::{MnaSolver, StampMode};
use crate::vecf64;
use crate::mat;

pub struct SubCircuit<T, const NS: usize, const VS: usize, const M: usize> {
    pub tone_stack: T,
    pub mna: MnaSolver<NS, VS, M>
}

impl<T, const NS: usize, const VS: usize, const M: usize> SubCircuit<T, NS, VS, M>
where
    T: MNA<NS, VS, M>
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

pub trait MNA<const NS: usize, const VS: usize, const M: usize> {
    const INIT: Self;

    fn stamp_linear(&self, mna: &mut MnaSolver<NS, VS, M>);
    fn stamp_dynamic(&self, mna: &mut MnaSolver<NS, VS, M>, v_in: f64);
    fn stamp_non_linear(&self, x: &VecF64<M>, mna: &mut MnaSolver<NS, VS, M>, mode: StampMode);
    fn process(&mut self, mna: &mut MnaSolver<NS, VS, M>, v_in: f64) -> f64;

    // --- Original ---

    // fn calculate_residual_norm(&self, mna: &mut MNA<N, M, PAD>, v_in: f64, x_guess: &VecF64<M, PAD>) -> f64 {
    //     mna.a = mna.a_linear;
    //     mna.b = mna.b_linear;
    //     self.stamp_dynamic(mna, v_in);
    //     self.stamp_non_linear(mna, StampMode::AB);

    //     let mut norm_sq = 0f64;

    //     for r in 0..M {
    //         let mut residual_r = -mna.b[r];
    //         for c in 0..M {
    //             residual_r += mna.a[r][c] * x_guess[c];
    //         }
    //         norm_sq += residual_r.powi(2);
    //     }

    //     norm_sq
    // }

    // --- Original ---

    // fn solve_non_linear_adaptive_line_search(&self, mna: &mut MNA<N, M, PAD>, input: f64) {
    //     mna.m_samples += 1;

    //     if mna.is_dirty {
    //         mna.a_linear = mat!();
    //         mna.b_linear = vecf64!();
    //         self.stamp_linear(mna);
    //         mna.is_dirty = false;
    //     }

    //     let mut recompute_jacobian = true;

    //     for i in 0..MAX_ITER {
    //         // --- Step 1: adaptive Jacobian update ---
    //         if recompute_jacobian || (i > 0 && i % JACOBIAN_REFRESH_INTERVAL == 0) {
    //             mna.a = mna.a_linear;
    //             mna.b = mna.b_linear;
    //             self.stamp_dynamic(mna, input);
    //             self.stamp_non_linear(mna, StampMode::AB);
    //             if !mna.lu_decompose() {
    //                 mna.x = vecf64!();
    //                 mna.failed += 1;
    //                 return;
    //             }
    //             recompute_jacobian = false;
    //         } else {
    //             mna.b = mna.b_linear;
    //             self.stamp_dynamic(mna, input);
    //             self.stamp_non_linear(mna, StampMode::B);
    //         }

    //         // --- Step 2: calculate residual and solve for update step ---
    //         let mut residual = vecf64!();
    //         let mut initial_error_sq = 0.0; // the squared norm of the residual

    //         for r in 0..M {
    //             let mut ax_r = 0f64;
    //             let row_ar = &mna.a[r];
    //             for c in 0..M { ax_r += row_ar[c] * mna.x[c] }
    //             residual[r] = ax_r - mna.b[r];
    //             initial_error_sq += residual[r].powi(2);
    //         }

    //         let mut delta_x = vecf64!();
    //         mna.lu_solve_residual(&residual, &mut delta_x);

    //         // --- Step 3: backtracking line search ---
    //         let mut scale = 1f64;
    //         let mut next_x = vecf64!();

    //         for j in 0..5 {
    //             for k in 0..M { next_x[k] = mna.x[k] - scale * delta_x[k] }
    //             let new_error_sq = self.calculate_residual_norm(mna, input, &next_x);
    //             if new_error_sq < initial_error_sq { break }
    //             scale *= 0.5;
    //             if j == 4 { recompute_jacobian = true; } // if we backtracked fully, Jacobian is bad
    //         }

    //         // --- Step 4: check for final convergence ---
    //         let mut delta_norm_sq = 0.0;
    //         let mut x_norm_sq = 0.0;

    //         for j in 0..M {
    //             let final_delta = next_x[j] - mna.x[j];
    //             if j < N {
    //                 delta_norm_sq += final_delta.powi(2);
    //                 x_norm_sq += next_x[j].powi(2);
    //             }
    //         }

    //         mna.x = next_x;

    //         if delta_norm_sq < x_norm_sq * REL_TOL_SQ || delta_norm_sq < ABS_TOL_SQ {
    //             mna.converged += 1;
    //             return;
    //         }
    //     }
    //     mna.diverged += 1;
    // }

    // --- My Version ---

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

    // --- My Version ---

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
                unsafe {
                    let x = &mna.x as *const VecF64<M>;
                    self.stamp_non_linear(&*x, mna, StampMode::AB);
                }
                if !mna.lu_decompose() {
                    mna.x = VecF64::ZERO;
                    mna.failed += 1;
                    return;
                }
                recompute_jacobian = false;
            } else {
                mna.b = mna.b_linear;
                self.stamp_dynamic(mna, input);
                unsafe {
                    let x = &mna.x as *const VecF64<M>;
                    self.stamp_non_linear(&*x, mna, StampMode::B);
                }
            }

            // --- Step 2 ---

            let mut residual = vecf64!();
            // let mut initial_error_sq = 0.0; // the squared norm of the residual

            for r in 0..M {
                let ax_r = mna.a[r].iter().zip(mna.x.iter())
                    .map(|(row_val, factor)| *row_val * *factor)
                    .sum::<f64>();
                residual[r] = ax_r - mna.b[r];
                // initial_error_sq += residual[r].powi(2);
            }

            let initial_error_sq = residual.iter().map(|val| val.powi(2)).sum();

            let mut delta_x = vecf64!();
            mna.lu_solve_residual(&residual, &mut delta_x);

            // --- Step 3: Backtracking line search ---

            let mut scale = 1f64;
            let mut next_x = vecf64!();

            for j in 0..5 {
                for k in 0..M { next_x[k] = mna.x[k] - scale * delta_x[k] }
                let new_error_sq = self.calculate_residual_norm(mna, input, &next_x);
                if new_error_sq < initial_error_sq { break }
                scale *= 0.5;
                if j == 4 { recompute_jacobian = true; } // if we backtracked fully, Jacobian is bad
            }

            // let mut scale = 1f64;
            // let mut next_x = vecf64!();

            // 'inner: for j in 0..5 {
            //     next_x = mna.x - delta_x.scalar_mul(scale);
            //     let new_error_sq = self.calculate_residual_norm(mna, input, &next_x);
            //     if new_error_sq < initial_error_sq { break 'inner }
            //     scale *= 0.5; // a - (a^2 * X) * 0.5a;
            //     if j == 4 { recompute_jacobian = true }
            // }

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

// Looking at this carefully with fresh eyes:
// 
// lu_solve_residual — takes the residual vector r = A·x - b computed at the current
// linearisation point and solves A·delta = r using the cached LU.
// This gives the Newton step delta_x that tells you which direction and how far to move from mna.x.
// 
// calculate_residual_norm — takes a candidate point x_guess (i.e. mna.x - scale * delta_x),
// re-stamps the full nonlinear system at that point to get a fresh A(x_guess) and b(x_guess),
// then measures ‖A(x_guess)·x_guess - b(x_guess)‖².
// This answers "how well does this candidate point satisfy the nonlinear equations?"
// The distinction is subtle but important:

// lu_solve_residual operates on the linearised system at the current x — it uses the existing mna.a, mna.lu
// calculate_residual_norm evaluates the true nonlinear residual at a new point
// — it must re-stamp because the nonlinear components (the tube model) produce different A and b at every x

// So the full Newton loop is:

// Linearise at current x → factor → lu_solve_residual → get delta_x
// Try x_guess = x - scale * delta_x, measure true nonlinear residual via calculate_residual_norm
// If worse, halve scale and retry — this is the backtracking line search
// Accept the best x_guess, check convergence

// Both methods are genuinely needed.
// I was wrong to drop lu_solve_residual — it's not redundant with lu.solve(), it just wraps it.
// The real issue is just the borrow conflict I identified, which the block-scope fix resolves.
