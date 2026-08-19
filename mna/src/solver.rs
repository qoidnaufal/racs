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

const MAX_ITER: usize = 20;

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
            self.b_nl = self.b;
            self.nl_offset = 0;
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
// const REL_TOL: f64 = 1e-3;
const REL_TOL: f64 = 1e-2;

#[inline(always)]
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
    let mut delta_norm: f64 = 0.0;
    let mut prev_norm: f64 = 0.0;

    for i in 0..ELEM {
        let p = prev[i];
        let d = next[i] - p;
        delta_norm = delta_norm.max(d.abs());
        prev_norm = prev_norm.max(p.abs());
    }

    delta_norm < ABS_TOL + REL_TOL * prev_norm
}

#[inline(always)]
#[cfg(target_feature = "neon")]
pub fn convergence_check_neon<const ELEM: usize>(prev: &VecF<ELEM>, next: &VecF<ELEM>) -> bool {
    let mut dv0 = unsafe { vdupq_n_f64(0.0) };
    let mut dv1 = unsafe { vdupq_n_f64(0.0) };
    let mut pv0 = unsafe { vdupq_n_f64(0.0) };
    let mut pv1 = unsafe { vdupq_n_f64(0.0) };

    let mut j = 0;
    while j + 4 <= ELEM {
        unsafe {
            let prev_v = vld1q_f64_x2(prev.ptr(j));
            let next_v = vld1q_f64_x2(next.ptr(j));

            dv0 = vmaxq_f64(dv0, vabdq_f64(next_v.0, prev_v.0));
            dv1 = vmaxq_f64(dv1, vabdq_f64(next_v.1, prev_v.1));
            pv0 = vmaxq_f64(pv0, vabsq_f64(prev_v.0));
            pv1 = vmaxq_f64(pv1, vabsq_f64(prev_v.1));
        }
        j += 4;
    }

    let mut dv = unsafe { vmaxq_f64(dv0, dv1) };
    let mut pv = unsafe { vmaxq_f64(pv0, pv1) };

    if j + 2 <= ELEM {
        unsafe {
            let prev_v = vld1q_f64(prev.ptr(j));
            let next_v = vld1q_f64(next.ptr(j));
            dv = vmaxq_f64(dv, vabdq_f64(next_v, prev_v));
            pv = vmaxq_f64(pv, vabsq_f64(prev_v));
        }
        j += 2;
    }

    let mut delta_norm = unsafe { vmaxvq_f64(dv) };
    let mut prev_norm = unsafe { vmaxvq_f64(pv) };

    if j < ELEM {
        let p = prev[j];
        let d = p - next[j];
        delta_norm = delta_norm.max(d.abs());
        prev_norm = prev_norm.max(p.abs());
    }

    delta_norm < ABS_TOL + REL_TOL * prev_norm
}
