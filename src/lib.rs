// pub(crate) mod iirbiquad;
pub(crate) mod matrix;
pub(crate) mod mna;
mod macros;
pub(crate) mod triode;
pub(crate) mod unit;
pub(crate) mod vector;
pub(crate) mod v1a;
pub(crate) mod grid_matrix;
pub(crate) mod padded_matrix;

pub use crate::grid_matrix::*;
pub use crate::padded_matrix::*;
pub use crate::matrix::*;
pub use crate::vector::*;
pub use crate::triode::*;

use crate::unit::*;
use crate::mna::{MNA, StampMode};
use crate::v1a::V1A;

// ────────────────────────────────────────────────────────────────────────────
// Concrete matrix types
// ────────────────────────────────────────────────────────────────────────────

// create_mat!(Mat3x3,   3);
// create_mat!(Mat8x8,   8);    // 2×2 = 4  blocks, zero padding
// create_mat!(Mat10x10, 10);   // 3×3 = 9  blocks, 2-row/col padding
// create_mat!(Mat11x11, 11);   // 3×3 = 9  blocks, 1-row/col padding
// create_mat!(Mat20x20, 20);   // 5×5 = 25 blocks, zero padding

pub const GND: usize = usize::MAX;

const MAX_ITER: usize = 60; // Can often be lower with this robust solver
const REL_TOL_SQ: f32 = 1e-4 * 1e-4;
const ABS_TOL_SQ: f32 = 1e-6 * 1e-6;
const JACOBIAN_REFRESH_INTERVAL: usize = 7;

pub trait SubCircuit<const N: usize, const M: usize> {
    const INIT: Self;

    fn stamp_linear(&self, mna: &mut MNA<N, M>);
    fn stamp_dynamic(&self, mna: &mut MNA<N, M>, v_in: Voltage);
    fn stamp_non_linear(&self, mna: &mut MNA<N, M>, mode: StampMode);
    fn process(&mut self, mna: &mut MNA<N, M>, v_in: f32) -> f32;

    fn calculate_residual_norm(&self, mna: &mut MNA<N, M>, v_in: Voltage, x_guess: &VecF32<M>) -> f32 {
        mna.a = mna.a_linear;
        mna.b = mna.b_linear;
        self.stamp_dynamic(mna, v_in);
        self.stamp_non_linear(mna, StampMode::AB);

        let mut norm_sq = 0f32;

        for r in 0..M {
            let mut residual_r = -mna.b[r];
            for c in 0..M {
                residual_r += mna.a[r][c] * x_guess[c];
            }
            norm_sq += residual_r.powi(2);
        }

        norm_sq
    }

    fn solve_non_linear_adaptive_line_search(&self, mna: &mut MNA<N, M>, input: f32) {
        if mna.is_dirty {
            mna.a_linear = mat!();
            mna.b_linear = vecf32!();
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
                    mna.x = vecf32!();
                    return;
                }
                recompute_jacobian = false;
            } else {
                mna.b = mna.b_linear;
                self.stamp_dynamic(mna, Voltage(input));
                self.stamp_non_linear(mna, StampMode::B);
            }

            // --- Step 2: calculate residual and solve for update step ---
            let mut residual = vecf32!();
            let mut initial_error_sq = 0.0; // the squared norm of the residual

            for r in 0..M {
                let mut ax_r = 0f32;
                for c in 0..M { ax_r += mna.a[r][c] * mna.x[c] }
                residual[r] = ax_r - mna.b[r];
                initial_error_sq += residual[r].powi(2);
            }

            let mut delta_x = vecf32!();
            mna.lu_solve_residual(&residual, &mut delta_x);

            // --- Step 3: backtracking line search ---
            let mut scale = 1f32;
            let mut next_x = vecf32!();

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

pub struct ToneStack<T, const N: usize, const M: usize> {
    pub sub_circuit: T,
    pub mna: MNA<N, M>
}

impl<T, const N: usize, const M: usize> ToneStack<T, N, M>
where
    T: SubCircuit<N, M>
{
    pub fn new() -> Self {
        Self {
            sub_circuit: T::INIT,
            mna: MNA::DEFAULT,
        }
    }

    pub fn prepare(&mut self, sample_rate: f32) {
        self.mna.prepare(sample_rate);
    }

    pub fn process(&mut self, input: f32) {
        self.sub_circuit.process(&mut self.mna, input);
    }
}

pub struct PreAmp {
    // size: 1736
    pub v1a: ToneStack<V1A, 10, 11>,
}

impl PreAmp {
    pub fn prepare(&mut self, sample_rate: f32) {
        self.v1a.prepare(sample_rate);
    }
}
