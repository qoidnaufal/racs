use core::cell::Cell;
#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;
use core::f64::consts::SQRT_2;

pub(crate) const EXP_LIMIT: f64 = 80.0;

pub (crate) const VT: f64 = {
    const BOLTZMANN: f64 = 1.380649e-23;
    const CHARGE: f64 = 1.602176634e-19;
    const TEMPERATURE: f64 = 300.15;
    BOLTZMANN * TEMPERATURE / CHARGE
};

pub struct Diode {
    pub model: DiodeModel,
    pub v_crit: f64,
    pub prev_v: Cell<f64>,
}

impl Diode {
    pub fn new_1n4148() -> Self {
        let model = DiodeModel::D1N4148;
        let params = model.params();
        Self {
            model: DiodeModel::D1N4148,
            v_crit: v_crit(VT, params.i_s),
            prev_v: Cell::new(0.0),
        }
    }
}

#[derive(Clone, Copy)]
pub enum DiodeModel {
    /// small signal diode
    D1N4148,
    /// rectifier diode
    D1N4007,
    /// to model grid current on pentode
    PentodeGrid,
}

impl DiodeModel {
    pub fn params<'a>(self) -> &'a DiodeParams {
        match self {
            DiodeModel::D1N4148 => &DiodeParams::D1N4148,
            DiodeModel::D1N4007 => &DiodeParams::D1N4007,
            DiodeModel::PentodeGrid => &DiodeParams::GRID_PENTODE,
        }
    }
}

pub struct DiodeParams {
    pub i_s: f64,
    pub n: f64,
    pub rs: f64,
    pub cjo: f64,
    pub m: f64,
    pub tt: f64,
    pub bv: f64,
    pub ibv: f64,
}

impl DiodeParams {
    pub const D1N4148: Self = Self {
        i_s: 2.52e-9,
        n: 1.752,
        rs: 0.568,
        cjo: 4e-12,
        m: 0.4,
        tt: 20e-9,
        bv: 75.0,
        ibv: 5e-6,
    };

    pub const D1N4007: Self = Self {
        i_s: 4.352e-9,
        n: 1.906,
        rs: 0.6458,
        cjo: 26.08e-12,
        m: 0.3294,
        tt: 5.7e-6,
        bv: 1e3,
        ibv: 5e-6,
    };

    pub const GRID_PENTODE: Self = Self {
        i_s: 1e-9,
        n: 0.0,
        rs: 1.0,
        cjo: 10e-12,
        m: 0.0,
        tt: 1e-9,
        bv: 0.0,
        ibv: 0.0,
    };
}

pub struct DiodeOutput {
    pub i_eq: f64,
    pub g: f64,
    pub v_lim: f64,
}

impl DiodeOutput {
    #[inline]
    pub fn calc(v: f64, v_prev: f64, i_s: f64) -> DiodeOutput {
        let v_lim = pnjlim(v, v_prev, VT, i_s);
        let (i, g) = calc_i_g(v_lim, VT, i_s);
        let i_eq = i - g * v_lim;

        DiodeOutput {
            i_eq,
            g,
            v_lim,
        }
    }
}

pub struct SimdDiodeOutput<const N: usize> {
    pub i_eq: [f64; N],
    pub g: [f64; N],
    pub v_lim: [f64; N],
}

#[cfg(target_feature = "neon")]
impl SimdDiodeOutput<4> {
    pub fn calc(v: [f64; 4], v_prev: [f64; 4], i_s: [f64; 4]) -> Self {
        let v = unsafe { vld1q_f64_x2(v.as_ptr()) };
        let v_prev = unsafe { vld1q_f64_x2(v_prev.as_ptr()) };
        let i_s = unsafe { vld1q_f64_x2(i_s.as_ptr()) };
        let vt = math::simd::vdupq_n_f64x4(VT);

        let v_lim = simd_pnjlim_x4(v, v_prev, vt, i_s);
        let (i, g) = simd_calc_i_g_x4(v_lim, vt, i_s);
        let i_eq = math::simd::vfmsq_f64x4(i, g, v_lim);

        Self {
            i_eq: math::simd::transmute_f64x4(i_eq),
            g: math::simd::transmute_f64x4(g),
            v_lim: math::simd::transmute_f64x4(v_lim),
        }
    }
}

// =========================================================================
// utils
// =========================================================================

pub(crate) fn v_crit(n_vt: f64, i_s: f64) -> f64 {
    n_vt * (n_vt/(SQRT_2 * i_s)).ln()
}

#[inline]
pub(crate) fn pnjlim(v_new: f64, v_old: f64, v_crit: f64, n_vt: f64) -> f64 {
    if v_new > v_crit && (v_new - v_old).abs() > (n_vt + n_vt) {
        if v_old > 0.0 {
            let arg = 1.0 + (v_new - v_old) / n_vt;
            if arg > 0.0 {
                v_old + n_vt * arg.ln()
            } else {
                v_crit
            }
        } else {
            n_vt * (v_new / n_vt).ln()
        }
    } else {
        v_new
    }
}

#[inline]
pub(crate) fn calc_i_g(v: f64, n_vt: f64, i_s: f64) -> (f64, f64) {
    let (exp, d_exp) = math::safe_exp(v/n_vt, EXP_LIMIT);
    let i = i_s * (exp - 1.0);
    let g = i_s * d_exp / n_vt;
    (i, g)
}

// =========================================================================
// Neon utils
// =========================================================================

#[inline]
#[cfg(target_feature = "neon")]
pub(crate) fn simd_pnjlim_x2(
    v_new: float64x2_t,
    v_old: float64x2_t,
    v_crit: float64x2_t,
    n_vt: float64x2_t,
) -> float64x2_t {
    unsafe {
        let two_vt = vaddq_f64(n_vt, n_vt);
        let diff = vsubq_f64(v_new, v_old);
        let abs_diff = vabsq_f64(diff);

        let needs_limit = vandq_u64(vcgtq_f64(v_new, v_crit), vcgtq_f64(abs_diff, two_vt));

        let zero = vdupq_n_f64(0.0);
        let arg = vaddq_f64(vdupq_n_f64(1.0), vdivq_f64(diff, n_vt));
        let arg_positive = vcgtq_f64(arg, zero);
        let ln_arg = math::simd::ln_x2(arg);

        let inner_select = vbslq_f64(arg_positive, vfmaq_f64(v_old, n_vt, ln_arg), v_crit);

        let v_old_positive = vcgtq_f64(v_old, zero);
        let limited = vbslq_f64(
            v_old_positive,
            inner_select,
            vmulq_f64(n_vt, math::simd::ln_x2(vdivq_f64(v_new, n_vt)))
        );

        vbslq_f64(needs_limit, limited, v_new)
    }
}

#[inline]
#[cfg(target_feature = "neon")]
pub(crate) fn simd_pnjlim_x4(
    v_new: float64x2x2_t,
    v_old: float64x2x2_t,
    v_crit: float64x2x2_t,
    n_vt: float64x2x2_t,
) -> float64x2x2_t {
    float64x2x2_t(
        simd_pnjlim_x2(v_new.0, v_old.0, v_crit.0, n_vt.0),
        simd_pnjlim_x2(v_new.1, v_old.1, v_crit.1, n_vt.1),
    )
}

#[inline]
#[cfg(target_feature = "neon")]
pub(crate) fn simd_pnjlim_x6(
    v_new: float64x2x3_t,
    v_old: float64x2x3_t,
    v_crit: float64x2x3_t,
    n_vt: float64x2x3_t,
) -> float64x2x3_t {
    float64x2x3_t(
        simd_pnjlim_x2(v_new.0, v_old.0, v_crit.0, n_vt.0),
        simd_pnjlim_x2(v_new.1, v_old.1, v_crit.1, n_vt.1),
        simd_pnjlim_x2(v_new.2, v_old.2, v_crit.2, n_vt.2),
    )
}

#[inline]
#[cfg(target_feature = "neon")]
/// use exp_limit = 80.0
pub(crate) fn simd_calc_i_g_x2(
    v: float64x2_t,
    n_vt: float64x2_t,
    i_s: float64x2_t,
    exp_limit: float64x2_t,
) -> (float64x2_t, float64x2_t) {
    unsafe {
        let (exp, d_exp) = math::simd::safe_exp_x2(vdivq_f64(v, n_vt), exp_limit);
        let i = vmulq_f64(i_s, vsubq_f64(exp, vdupq_n_f64(1.0)));
        let g = vmulq_f64(i_s, vdivq_f64(d_exp, n_vt));
        (i, g)
    }
}

#[inline]
#[cfg(target_feature = "neon")]
pub(crate) fn simd_calc_i_g_x4(
    v: float64x2x2_t,
    n_vt: float64x2x2_t,
    i_s: float64x2x2_t,
) -> (float64x2x2_t, float64x2x2_t) {
    let exp_limit = unsafe { vdupq_n_f64(EXP_LIMIT) };
    let (i0, g0) = simd_calc_i_g_x2(v.0, n_vt.0, i_s.0, exp_limit);
    let (i1, g1) = simd_calc_i_g_x2(v.1, n_vt.1, i_s.1, exp_limit);
    (float64x2x2_t(i0, i1), float64x2x2_t(g0, g1))
}

#[inline]
#[cfg(target_feature = "neon")]
pub(crate) fn simd_calc_i_g_x6(
    v: float64x2x3_t,
    n_vt: float64x2x3_t,
    i_s: float64x2x3_t,
) -> (float64x2x3_t, float64x2x3_t) {
    let exp_limit = unsafe { vdupq_n_f64(EXP_LIMIT) };
    let (i0, g0) = simd_calc_i_g_x2(v.0, n_vt.0, i_s.0, exp_limit);
    let (i1, g1) = simd_calc_i_g_x2(v.1, n_vt.1, i_s.1, exp_limit);
    let (i2, g2) = simd_calc_i_g_x2(v.2, n_vt.2, i_s.2, exp_limit);
    (float64x2x3_t(i0, i1, i2), float64x2x3_t(g0, g1, g2))
}
