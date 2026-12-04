#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;

use math::vector::VecF;

use crate::circuit::Mna;
use crate::state::{LinearState, NonLinearState};
use crate::state2::{NonLinearState2, LinearState2, MnaCircuit};

// ================================================================
// Solve linear
// ================================================================

impl<const NODES: usize, const ELEM: usize, const LEN: usize>
LinearState<NODES, ELEM, LEN> {
    pub fn solve<T: Mna<State = Self>>(&mut self, model: &T) {
        if !self.clean_dirty_state_if_necessary(model) { return }

        self.a.solve_vec_into(&self.b, &mut self.x);

        #[cfg(feature = "stats")] self.stats.converged();
    }
}

impl<const NODES: usize, const EXTRA: usize, const SWITCHES: usize>
LinearState2<NODES, EXTRA, SWITCHES> {
    pub fn solve<T: MnaCircuit<State = Self>>(&mut self, model: &T) {
        if !self.clear_dirty_state_if_necessary(model) { return }
        if !self.clear_switch_state_if_necessary(model) { return }

        self.solve_unknowns();

        #[cfg(feature = "stats")] self.stats.converged();
    }
}

// ================================================================
// Solve Non Linear State
// ================================================================

const MAX_ITER: usize = 30;

impl<const NODES: usize, const ELEM: usize, const LEN: usize>
NonLinearState<NODES, ELEM, LEN> {
    pub fn solve<T: Mna<State = Self>>(&mut self, circuit: &mut T, nl_start: usize) {
        if self.is_dirty {
            self.a.matrix = self.resistors;
            circuit.stamp_linear(self);

            if !self.a.factorize_partial(nl_start) {
                self.x = math::vecf!();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }

            self.a_nl.update_start(&self.a, nl_start);
            self.is_dirty = false;
        }

        self.interpolate_next_x();

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);
        
            self.b_nl = self.b;
            self.a_nl.update_end(&self.a, nl_start);
            circuit.stamp_non_linear(self);

            if !self.a_nl.factorize_remaining(nl_start) {
                self.x = math::vecf!();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }

            self.a_nl.solve_vec_into(&self.b_nl, &mut self.next_x);
            let converged = convergence_check(&self.x, &self.next_x);
            self.x = self.next_x;

            if converged {
                #[cfg(feature = "stats")] self.stats.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] self.stats.diverged();
    }
}

// ================================================================
// Non Linear State 2
// ================================================================

impl<
    const ELEM: usize,
    const NODES: usize,
    const SWITCHES: usize,
    const NUM_NL: usize,
> NonLinearState2<ELEM, NODES, SWITCHES, NUM_NL> {
    /// Newton-raphson solver
    pub fn solve<T: MnaCircuit<State = Self>>(&mut self, model: &T) {
        if !self.clean_dirty_state_if_necessary(model) { return }
        self.interpolate_unknowns();

        for _i in 0..MAX_ITER {
            #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);
            self.iter_start();
            model.stamp_non_linear(self);
            if !self.a.factorize_update() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }

            self.a.solve_vec_into(&self.b_nl, &mut self.next_x);
            let converged = convergence_check(&self.x, &self.next_x);
            self.x = self.next_x;

            if converged {
                #[cfg(feature = "stats")] self.stats.converged();
                return;
            }
        }
        #[cfg(feature = "stats")] self.stats.diverged();
    }

    /// dc operating point
    pub fn solve_dc<T: MnaCircuit<State = Self>>(&mut self, model: &T) {
        if !self.clean_dirty_state_if_necessary(model) { return }

        for _i in 0..100 {
            #[cfg(feature = "stats")] self.stats.max_iter(_i + 1);
            self.iter_start();
            model.stamp_non_linear(self);
            if !self.a.factorize_update() {
                self.reset();
                #[cfg(feature = "stats")] self.stats.failed2();
                return;
            }

            self.a.solve_vec_into(&self.b_nl, &mut self.next_x);
            let converged = convergence_check(&self.x, &self.next_x);
            self.x = self.next_x;

            if converged {
                #[cfg(feature = "stats")] self.stats.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] self.stats.diverged();
    }
}

// ================================================================
// Convergence check
// ================================================================

const ABS_TOL: f64 = 1e-6;
const REL_TOL: f64 = 1e-2;

// ================================================================
// Convergence check
// ================================================================

pub fn convergence_check<const ELEM: usize>(prev: &VecF<ELEM>, next: &VecF<ELEM>) -> bool {
    #[cfg(target_feature = "neon")]
    {
        convergence_check_neon(prev, next)
    }
    #[cfg(not(target_feature = "neon"))]
    {
        convergence_check_scalar(prev, next)
    }
}

#[inline(always)]
pub fn convergence_check_scalar<const ELEM: usize>(prev: &VecF<ELEM>, next: &VecF<ELEM>) -> bool {
    let mut converged = true;

    for i in 0..ELEM {
        let p = prev[i];
        let n = next[i];
        let pn_max = f64::max(p.abs(), n.abs());
        let tol = REL_TOL.mul_add(pn_max, ABS_TOL);
        converged &= (n - p).abs() < tol;
    }

    converged
}

#[inline(always)]
#[cfg(target_feature = "neon")]
pub fn convergence_check_neon<const ELEM: usize>(prev: &VecF<ELEM>, next: &VecF<ELEM>) -> bool {
    let one = unsafe { vdupq_n_u64(1) };
    let abs_tol = unsafe { vdupq_n_f64(ABS_TOL) };
    let rel_tol = unsafe { vdupq_n_f64(REL_TOL) };
    let mut converged = uint64x2x2_t(one, one);

    let mut j = 0;
    while j + 4 <= ELEM {
        let prev_v = unsafe { vld1q_f64_x2(prev.ptr(j)) };
        let next_v = unsafe { vld1q_f64_x2(next.ptr(j)) };
        let abs_p = math::simd::fabs64_x4(prev_v);
        let abs_n = math::simd::fabs64_x4(next_v);
        let max = math::simd::fmax64_4x4(abs_p, abs_n);
        let tol = math::simd::fma64_2x4x2(abs_tol, max, rel_tol);
        let delta = math::simd::fabd64_4x4(next_v, prev_v);
        let conv = math::simd::fclt64_4x4(delta, tol);
        converged = math::simd::uand64_4x4(converged, conv);
        j += 4;
    }

    let mut converged = unsafe { vandq_u64(converged.0, converged.1) };

    if j + 2 <= ELEM {
        unsafe {
            let prev_v = vld1q_f64(prev.ptr(j));
            let next_v = vld1q_f64(next.ptr(j));
            let abs_p = vabsq_f64(prev_v);
            let abs_n = vabsq_f64(next_v);
            let max = vmaxq_f64(abs_p, abs_n);
            let tol = vfmaq_f64(abs_tol, max, rel_tol);
            let delta = vabdq_f64(next_v, prev_v);
            let conv = vcltq_f64(delta, tol);
            converged = vandq_u64(converged, conv);
        }
        j += 2;
    }

    let mut converged = unsafe { vaddvq_u64(converged) == 2 };

    if j < ELEM {
        let p = prev[j];
        let n = next[j];
        let pn_max = f64::max(p.abs(), n.abs());
        let tol = REL_TOL.mul_add(pn_max, ABS_TOL);
        converged &= (n - p).abs() < tol;
    }

    converged
}
