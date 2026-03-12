use crate::vector::*;
use crate::matrix::PaddedMatrix;
use crate::mna::{MNA, StampMode};
use crate::unit::*;
use crate::vecf64;
use crate::mat;

pub struct ToneStack<T, const N: usize, const M: usize, const PAD: usize> {
    pub sub_circuit: T,
    pub mna: MNA<N, M, PAD>
}

impl<T, const N: usize, const M: usize, const PAD: usize> ToneStack<T, N, M, PAD>
where
    T: SubCircuit<N, M, PAD>
{
    pub fn new() -> Self {
        Self {
            sub_circuit: T::INIT,
            mna: MNA::DEFAULT,
        }
    }

    pub fn prepare(&mut self, sample_rate: f64) {
        self.mna.prepare(sample_rate);
    }

    pub fn process(&mut self, input: f64) {
        self.sub_circuit.process(&mut self.mna, input);
    }
}

const MAX_ITER: usize = 60; // Can often be lower with this robust solver
const REL_TOL_SQ: f64 = 1e-4 * 1e-4;
const ABS_TOL_SQ: f64 = 1e-6 * 1e-6;
const JACOBIAN_REFRESH_INTERVAL: usize = 7;

pub trait SubCircuit<const N: usize, const M: usize, const PAD: usize> {
    const INIT: Self;

    fn stamp_linear(&self, mna: &mut MNA<N, M, PAD>);
    fn stamp_dynamic(&self, mna: &mut MNA<N, M, PAD>, v_in: Voltage);
    fn stamp_non_linear(&self, mna: &mut MNA<N, M, PAD>, mode: StampMode);
    fn process(&mut self, mna: &mut MNA<N, M, PAD>, v_in: f64) -> f64;

    fn calculate_residual_norm(&self, mna: &mut MNA<N, M, PAD>, v_in: Voltage, x_guess: &VecF64<M>) -> f64 {
        mna.a = mna.a_linear;
        mna.b = mna.b_linear;
        self.stamp_dynamic(mna, v_in);
        self.stamp_non_linear(mna, StampMode::AB);

        let mut norm_sq = 0f64;

        for r in 0..M {
            let mut residual_r = -mna.b[r];
            for c in 0..M {
                residual_r += mna.a[r][c] * x_guess[c];
            }
            norm_sq += residual_r.powi(2);
        }

        norm_sq
    }

    fn solve_non_linear_adaptive_line_search(&self, mna: &mut MNA<N, M, PAD>, input: f64) {
        if mna.is_dirty {
            mna.a_linear = mat!();
            mna.b_linear = vecf64!();
            self.stamp_linear(mna);
            mna.is_dirty = false;
        }

        let mut recompute_jacobian = true;

        for i in 0..MAX_ITER {
            // --- Step 1: adaptive Jacobian update ---
            if recompute_jacobian || (i > 0 && i % JACOBIAN_REFRESH_INTERVAL == 0) {
                mna.a = mna.a_linear;
                mna.b = mna.b_linear;
                self.stamp_dynamic(mna, Voltage(input));
                self.stamp_non_linear(mna, StampMode::AB);
                if !mna.lu_decompose() {
                    mna.x = vecf64!();
                    return;
                }
                recompute_jacobian = false;
            } else {
                mna.b = mna.b_linear;
                self.stamp_dynamic(mna, Voltage(input));
                self.stamp_non_linear(mna, StampMode::B);
            }

            // --- Step 2: calculate residual and solve for update step ---
            let mut residual = vecf64!();
            let mut initial_error_sq = 0.0; // the squared norm of the residual

            for r in 0..M {
                let mut ax_r = 0f64;
                for c in 0..M { ax_r += mna.a[r][c] * mna.x[c] }
                residual[r] = ax_r - mna.b[r];
                initial_error_sq += residual[r].powi(2);
            }

            let mut delta_x = vecf64!();
            mna.lu_solve_residual(&residual, &mut delta_x);

            // --- Step 3: backtracking line search ---
            let mut scale = 1f64;
            let mut next_x = vecf64!();

            'inner: for j in 0..5 {
                for k in 0..M { next_x[k] = mna.x[k] - scale * delta_x[k] }
                let new_error_sq = self.calculate_residual_norm(mna, Voltage(input), &next_x);
                if new_error_sq < initial_error_sq { break 'inner; }
                scale *= 0.5;
                if j == 4 { recompute_jacobian = true; } // if we backtracked fully, Jacobian is bad
            }

            // --- Step 4: check for final convergence ---
            let mut delta_norm_sq = 0.0;
            let mut x_norm_sq = 0.0;

            for j in 0..M {
                let final_delta = next_x[j] - mna.x[j];
                if j < N {
                    delta_norm_sq += final_delta.powi(2);
                    x_norm_sq += next_x[j].powi(2);
                }
            }

            mna.x = next_x;

            if delta_norm_sq < x_norm_sq * REL_TOL_SQ || delta_norm_sq < ABS_TOL_SQ {
                return;
            }
        }
    }
}

    // fn calculate_residual_norm(
    //     &self,
    //     mna: &mut MNA<N, M, PAD>,
    //     v_in: Voltage,
    //     x_guess: &VecF64<M>,
    // ) -> f64 {
    //     // Save current a and b so we don't destroy the Jacobian/LU from step 1.
    //     // PaddedMatrix and VecF64 are Copy so this is just a stack memcpy.
    //     let a_saved = mna.a;
    //     let b_saved = mna.b;

    //     mna.a = mna.a_linear;
    //     mna.b = mna.b_linear;
    //     self.stamp_dynamic(mna, v_in);
    //     self.stamp_non_linear(mna, StampMode::AB);

    //     let mut norm_sq = 0f64;
    //     for r in 0..M {
    //         let mut residual_r = -mna.b.data[r];
    //         for c in 0..M {
    //             residual_r += mna.a.data[r][c] * x_guess.data[c];
    //         }
    //         norm_sq += residual_r.powi(2);
    //     }

    //     // Restore — mna.lu remains valid for the remainder of the line search
    //     mna.a = a_saved;
    //     mna.b = b_saved;

    //     norm_sq
    // }

    // fn solve_non_linear_adaptive_line_search(&self, mna: &mut MNA<N, M, PAD>, input: f64) {
    //     if mna.is_dirty {
    //         mna.a_linear = mat!();
    //         mna.b_linear = VecF64::ZERO;
    //         self.stamp_linear(mna);
    //         mna.is_dirty = false;
    //     }

    //     let mut recompute_jacobian = true;

    //     for i in 0..MAX_ITER {
    //         // --- Step 1: adaptive Jacobian update ---
    //         if recompute_jacobian || (i > 0 && i % JACOBIAN_REFRESH_INTERVAL == 0) {
    //             mna.a = mna.a_linear;
    //             mna.b = mna.b_linear;
    //             self.stamp_dynamic(mna, Voltage(input));
    //             self.stamp_non_linear(mna, StampMode::AB);
    //             if !mna.lu_decompose() {
    //                 mna.x = VecF64::ZERO;
    //                 return;
    //             }
    //             recompute_jacobian = false;
    //         } else {
    //             mna.b = mna.b_linear;
    //             self.stamp_dynamic(mna, Voltage(input));
    //             self.stamp_non_linear(mna, StampMode::B);
    //         }

    //         // --- Step 2 ---
    //         let (delta_x, initial_error_sq) = {
    //             let Some(lu) = &mna.lu else { return };

    //             let mut residual = VecF64::<M>::ZERO;
    //             let mut error_sq = 0.0;

    //             for r in 0..M {
    //                 let ax_r: f64 = (0..M).map(|c| mna.a.data[r][c] * mna.x.data[c]).sum();
    //                 residual.data[r] = ax_r - mna.b.data[r];
    //                 error_sq += residual.data[r].powi(2);
    //             }

    //             // lu borrow ends here after solve() returns owned [f64; M]
    //             (lu.solve(&residual.data), error_sq)
    //         };

    //         // --- Step 3: mna is now freely &mut again ---
    //         let mut scale = 1f64;
    //         let mut next_x = VecF64::<M>::ZERO;

    //         'inner: for j in 0..5 {
    //             for k in 0..M {
    //                 next_x.data[k] = mna.x.data[k] - scale * delta_x[k];
    //             }
    //             let new_error_sq = self.calculate_residual_norm(mna, Voltage(input), &next_x);
    //             if new_error_sq < initial_error_sq {
    //                 break 'inner;
    //             }
    //             scale *= 0.5;
    //             if j == 4 {
    //                 recompute_jacobian = true;
    //             }
    //         }

    //         // // --- Step 2: compute residual r = A·x - b, solve A·delta = r ---
    //         // // No need for a separate residual vector allocation — solve directly.
    //         // let Some(lu) = &mna.lu else { return };

    //         // let mut residual = VecF64::<M>::ZERO;
    //         // let mut initial_error_sq = 0.0;

    //         // for r in 0..M {
    //         //     let ax_r: f64 = (0..M).map(|c| mna.a.data[r][c] * mna.x.data[c]).sum();
    //         //     residual.data[r] = ax_r - mna.b.data[r];
    //         //     initial_error_sq += residual.data[r].powi(2);
    //         // }

    //         // // Solve A·delta = residual using cached LU — no re-factoring needed
    //         // let delta_x = lu.solve(&residual.data);

    //         // // --- Step 3: backtracking line search ---
    //         // let mut scale = 1f64;
    //         // let mut next_x = VecF64::<M>::ZERO;

    //         // 'inner: for j in 0..5 {
    //         //     for k in 0..M {
    //         //         next_x.data[k] = mna.x.data[k] - scale * delta_x[k];
    //         //     }
    //         //     let new_error_sq = self.calculate_residual_norm(mna, Voltage(input), &next_x);
    //         //     if new_error_sq < initial_error_sq {
    //         //         break 'inner;
    //         //     }
    //         //     scale *= 0.5;
    //         //     if j == 4 {
    //         //         recompute_jacobian = true;
    //         //     }
    //         // }

    //         // --- Step 4: check convergence on node voltages only (0..N) ---
    //         let mut delta_norm_sq = 0.0;
    //         let mut x_norm_sq = 0.0;

    //         for j in 0..N {  // only node voltages, not vsrc currents
    //             let d = next_x.data[j] - mna.x.data[j];
    //             delta_norm_sq += d.powi(2);
    //             x_norm_sq += next_x.data[j].powi(2);
    //         }

    //         mna.x = next_x;

    //         if delta_norm_sq < x_norm_sq * REL_TOL_SQ || delta_norm_sq < ABS_TOL_SQ {
    //             return;
    //         }
    //     }
    // }


// Looking at this carefully with fresh eyes:
// lu_solve_residual — takes the residual vector r = A·x - b computed at the current linearisation point and solves A·delta = r using the cached LU. This gives the Newton step delta_x that tells you which direction and how far to move from mna.x.
// calculate_residual_norm — takes a candidate point x_guess (i.e. mna.x - scale * delta_x), re-stamps the full nonlinear system at that point to get a fresh A(x_guess) and b(x_guess), then measures ‖A(x_guess)·x_guess - b(x_guess)‖². This answers "how well does this candidate point satisfy the nonlinear equations?"
// The distinction is subtle but important:

// lu_solve_residual operates on the linearised system at the current x — it uses the existing mna.a, mna.lu
// calculate_residual_norm evaluates the true nonlinear residual at a new point — it must re-stamp because the nonlinear components (the tube model) produce different A and b at every x

// So the full Newton loop is:

// Linearise at current x → factor → lu_solve_residual → get delta_x
// Try x_guess = x - scale * delta_x, measure true nonlinear residual via calculate_residual_norm
// If worse, halve scale and retry — this is the backtracking line search
// Accept the best x_guess, check convergence

// Both methods are genuinely needed. I was wrong to drop lu_solve_residual — it's not redundant with lu.solve(), it just wraps it. The real issue is just the borrow conflict I identified, which the block-scope fix resolves.
