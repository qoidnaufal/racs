#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;

use math::vector::VecF;

use crate::circuit::Mna;
use crate::state::{LinearState, NonLinearState};

// ================================================================
// Solve linear
// ================================================================

impl<const NODES: usize, const ELEM: usize, const LEN: usize>
LinearState<NODES, ELEM, LEN> {
    pub fn solve<T: Mna<State = Self>>(&mut self, circuit: &T) {
        if self.is_dirty {
            self.a.matrix = self.resistors;
            circuit.stamp_linear(self);

            if !self.a.factorize() {
                self.x = math::vecf!();
                #[cfg(feature = "stats")] self.stats.failed1();
                return;
            }

            self.is_dirty = false;
        }

        self.a.solve_vec_into(&self.b, &mut self.x);

        #[cfg(feature = "stats")] self.stats.converged();
    }
}

// ================================================================
// Solve non-linear with proper convergence check
// ================================================================

const MAX_ITER: usize = 30;
const ABS_TOL: f64 = 1e-6;
const REL_TOL: f64 = 1e-3;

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

#[inline(always)]
#[cfg(not(target_feature = "neon"))]
pub fn convergence_check<const ELEM: usize>(prev: &VecF<ELEM>, next: &VecF<ELEM>) -> bool {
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
pub fn convergence_check<const ELEM: usize>(prev: &VecF<ELEM>, next: &VecF<ELEM>) -> bool {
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

// #[inline(always)]
// #[cfg(target_feature = "neon")]
// pub fn convergence_check3<const ELEM: usize>(prev: &VecF<ELEM>, next: &VecF<ELEM>) -> bool {
//     let abs_tol = unsafe { vdupq_n_f64(ABS_TOL) };
//     let rel_tol = unsafe { vdupq_n_f64(REL_TOL) };

//     let mut bv0 = unsafe { vdupq_n_u64(1) };
//     let mut bv1 = unsafe { vdupq_n_u64(1) };

//     let mut j = 0;
//     while j + 4 <= ELEM {
//         unsafe {
//             let prev_v = vld1q_f64_x2(prev.ptr(j));
//             let next_v = vld1q_f64_x2(next.ptr(j));

//             let dv = math::simd::vabdq_f64x4(next_v, prev_v);
//             let pv = math::simd::vmulq_f64x4x2(prev_v, rel_tol);
//             let cv = math::simd::vaddq_f64x4x2(pv, abs_tol);
//             bv0 = vandq_u64(bv0, vcltq_f64(dv.0, cv.0));
//             bv1 = vandq_u64(bv1, vcltq_f64(dv.1, cv.1));
//         }
//         j += 4;
//     }

//     let mut bv = unsafe { vandq_u64(bv0, bv1) };

//     if j + 2 <= ELEM {
//         unsafe {
//             let prev_v = vld1q_f64(prev.ptr(j));
//             let next_v = vld1q_f64(next.ptr(j));
//             let dv = vabdq_f64(next_v, prev_v);
//             let pv = vmulq_f64(prev_v, rel_tol);
//             let cv = vaddq_f64(pv, abs_tol);
//             bv = vandq_u64(bv, vcltq_f64(dv, cv));
//         }
//         j += 2;
//     }

//     let mut converged = math::simd::transmute_u64x2(bv).iter().all(|v| *v == 1);

//     if j < ELEM {
//         let p = prev[j];
//         let d = p - next[j];
//         converged &= d.abs() < ABS_TOL + REL_TOL * p.abs();
//     }

//     converged
// }

// ================================================================
// Solve non-linear
// ================================================================

const MAX_ITER_2: usize = 10;
const RELATIVE_TOLERANCE: f64 = 1e-4;
const ABSOLUTE_TOLERANCE: f64 = 1e-6;

impl<const NODES: usize, const ELEM: usize, const LEN: usize>
NonLinearState<NODES, ELEM, LEN> {
    pub fn solve2<T: Mna<State = Self>>(&mut self, circuit: &mut T, nl_start: usize) {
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

        for _i in 0..MAX_ITER_2 {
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

            let converged = convergence_check2(&self.x, &self.next_x);
            self.x = self.next_x;
            if converged {
                #[cfg(feature = "stats")] self.stats.converged();
                return;
            }
        }

        #[cfg(feature = "stats")] self.stats.diverged();
    }
}

#[inline(always)]
#[cfg(not(target_feature = "neon"))]
fn convergence_check2<const ELEM: usize>(prev: &VecF<ELEM>, next: &VecF<ELEM>) -> bool {
    let mut delta_norm_sq = 0.0;
    let mut next_norm_sq = 0.0;

    next
        .iter()
        .zip(prev)
        .for_each(|(nx, px)| {
            let d = nx - px;
            delta_norm_sq += d * d;
            next_norm_sq += nx * nx;
        });

    delta_norm_sq < next_norm_sq * RELATIVE_TOLERANCE || delta_norm_sq < ABSOLUTE_TOLERANCE
}

#[inline(always)]
#[cfg(target_feature = "neon")]
fn convergence_check2<const ELEM: usize>(prev: &VecF<ELEM>, next: &VecF<ELEM>) -> bool {
    let mut dv0 = unsafe { vdupq_n_f64(0.0) };
    let mut dv1 = unsafe { vdupq_n_f64(0.0) };
    let mut nv0 = unsafe { vdupq_n_f64(0.0) };
    let mut nv1 = unsafe { vdupq_n_f64(0.0) };

    let mut j = 0;
    while j + 4 <= ELEM {
        unsafe {
            let prev_v = vld1q_f64_x2(prev.ptr(j));
            let next_v = vld1q_f64_x2(next.ptr(j));
            let dx_v = float64x2x2_t(
                vsubq_f64(next_v.0, prev_v.0),
                vsubq_f64(next_v.1, prev_v.1),
            );

            dv0 = vfmaq_f64(dv0, dx_v.0, dx_v.0);
            dv1 = vfmaq_f64(dv1, dx_v.1, dx_v.1);
            nv0 = vfmaq_f64(nv0, next_v.0, next_v.0);
            nv1 = vfmaq_f64(nv1, next_v.1, next_v.1);
        }
        j += 4;
    }

    let mut dv = unsafe { vaddq_f64(dv0, dv1) };
    let mut nv = unsafe { vaddq_f64(nv0, nv1) };

    while j + 2 <= ELEM {
        unsafe {
            let prev_v = vld1q_f64(prev.ptr(j));
            let next_v = vld1q_f64(next.ptr(j));
            let dx_v = vsubq_f64(next_v, prev_v);

            dv = vfmaq_f64(dv, dx_v, dx_v);
            nv = vfmaq_f64(nv, next_v, next_v);
        }
        j += 2;
    }

    let mut delta_norm_sq = unsafe { vaddvq_f64(dv) };
    let mut next_norm_sq = unsafe { vaddvq_f64(nv) };

    if j < ELEM {
        let nx = next[j];
        let d = nx - prev[j];
        delta_norm_sq = d.mul_add(d, delta_norm_sq);
        next_norm_sq = nx.mul_add(nx, next_norm_sq);
    }

    delta_norm_sq < next_norm_sq * RELATIVE_TOLERANCE || delta_norm_sq < ABSOLUTE_TOLERANCE
}
