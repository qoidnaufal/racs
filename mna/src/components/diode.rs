use core::cell::Cell;
#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;
use core::f64::consts::SQRT_2;

#[cfg(target_feature = "neon")]
use math::simd::NeonContainer;

pub(crate) const EXP_LIMIT: f64 = 80.0;

pub (crate) const VT: f64 = {
    const BOLTZMANN: f64 = 1.380649e-23;
    const CHARGE: f64 = 1.602176634e-19;
    const TEMPERATURE: f64 = 300.0;
    BOLTZMANN * TEMPERATURE / CHARGE
};

pub struct Diode {
    pub model: DiodeModel,
    pub v_crit: f64,
    pub prev_v: Cell<f64>,
}

impl Diode {
    pub fn new(model: DiodeModel) -> Self {
        let params = model.params();
        Self {
            model,
            v_crit: v_crit(params.n_vt, params.i_s),
            prev_v: Cell::new(0.0),
        }
    }

    pub fn calc(&self, v_a: f64, v_c: f64) -> DiodeOutput {
        let params = self.model.params();
        let v_lim = pnjlim(v_a - v_c, self.prev_v.get(), self.v_crit, params.n_vt);
        self.prev_v.set(v_lim);
        let (i, g) = calc_i_g(v_lim, params.n_vt, params.i_s);
        let i_eq = i - g * v_lim;

        DiodeOutput { i_eq, g }
    }
}

// =========================================================================
// Diode Models
// =========================================================================

#[derive(Clone, Copy)]
pub enum DiodeModel {
    /// small signal diode
    D1N4149,
    /// rectifier diode
    D1N4006,
    /// rectifier diode
    D1N4007,
    /// to model grid current on pentode
    DX1,
    /// to model grid current on pentode
    DX2,
}

impl DiodeModel {
    pub fn params<'a>(self) -> &'a Params {
        match self {
            Self::D1N4149 => &Params::D1N4149,
            Self::D1N4006 => &Params::D1N4006,
            Self::D1N4007 => &Params::D1N4007,
            Self::DX1 => &Params::DX1,
            Self::DX2 => &Params::DX2,
        }
    }
}

pub struct Params {
    pub i_s: f64,
    pub rs: f64,
    pub n_vt: f64,
    // pub bv: f64,
    // pub ibv: f64,
    // pub cjo: f64,
    // pub vj: f64,
    // pub m: f64,
    // pub tt: f64,
}

impl Params {
    // *1N4149 MCE 3-13-97
    // *Ref: National Discrete Products Databook, 1996
    // *75V 10mA Si Computer Diode pkg:DIODE0.4 1,2
    // .MODEL 1N4149 D (IS=14.2P RS=4.2 N=1.7 BV=75 IBV=5U
    // + CJO=1.74P VJ=0.75 M=0.333 TT=4.32N)
    pub const D1N4149: Self = Self {
        i_s: 14.2e-12,
        rs: 4.2,
        n_vt: 1.7 * VT,
        // bv: 75.0,
        // ibv: 5e-6,
        // cjo: 1.74e-12,
        // vj: 0.75,
        // m: 0.333,
        // tt: 4.32e-9,
    };

    // *1N4006 MCE 8-16-95
    // *800V 1A Si GenPurpose Diode pkg:DIODE0.4 1,2
    // .MODEL 1N4006 D(IS=2.55E-9 RS=0.042 N=1.75 TT=5.76E-6 CJO=1.85E-11 
    // + VJ=0.75 M=0.333 BV=800 IBV=7.89E-5 )
    pub const D1N4006: Self = Self {
        i_s: 2.55e-9,
        n_vt: 1.75 * VT,
        rs: 0.042,
        // bv: 800.0,
        // ibv: 7.89e-5,
        // cjo: 1.85e-11,
        // vj: 0.75,
        // m: 0.333,
        // tt: 5.76e-6,
    };

    // *1N4007 MCE 8-16-95
    // *1000V 1A Si GenPurpose Diode pkg:DIODE0.4 1,2
    // .MODEL 1N4007 D(IS=2.55E-9 RS=0.042 N=1.75 TT=5.76E-6 CJO=1.85E-11 
    // + VJ=0.75 M=0.333 BV=1000 IBV=9.86E-5 )
    pub const D1N4007: Self = Self {
        i_s: 2.55e-9,
        n_vt: 1.75 * VT,
        rs: 0.042,
        // cjo: 1.85e-11,
        // m: 0.333,
        // tt: 5.76e-6,
        // bv: 1e3,
        // ibv: 9.86e-5,
        // vj: 0.75,
    };

    pub const DX1: Self = Self {
        i_s: 1e-9,
        n_vt: VT,
        rs: 1.0,
        // cjo: 10e-12,
        // m: 0.0,
        // tt: 1e-9,
        // bv: 0.0,
        // ibv: 0.0,
        // vj: 0.7,
    };

    pub const DX2: Self = Self {
        i_s: 1e-12,
        n_vt: VT,
        rs: 1.0,
        // cjo: 10e-12,
        // m: 0.0,
        // tt: 1e-9,
        // bv: 0.0,
        // ibv: 0.0,
        // vj: 0.0,
    };
}

pub struct DiodeOutput {
    pub i_eq: f64,
    pub g: f64,
}

// =========================================================================
// Multi & Simd params
// =========================================================================

pub struct DiodeParams<const N: usize> {
    i_s: [f64; N],
    n_vt: [f64; N],
}

#[cfg(target_feature = "neon")]
struct NeonParams<T: NeonContainer> {
    i_s: T,
    n_vt: T
}

impl<const N: usize> DiodeParams<N> {
    pub fn new(models: [DiodeModel; N]) -> Self {
        let mut this = Self {
            i_s: [0f64; N],
            n_vt: [0f64; N],
        };

        models.iter().enumerate().for_each(|(i, m)| {
            let params = m.params();
            this.i_s[i] = params.i_s;
            this.n_vt[i] = params.n_vt;
        });

        this
    }

    fn get_v_crit(&self) -> [f64; N] {
        core::array::from_fn(|idx| {
            v_crit(self.n_vt[idx], self.i_s[idx])
        })
    }

    #[cfg(target_feature = "neon")]
    fn as_neon_params<T: NeonContainer>(&self) -> NeonParams<T> {
        NeonParams {
            i_s: T::load_slice(&self.i_s),
            n_vt: T::load_slice(&self.n_vt),
        }
    }
}

// =========================================================================
// Multi devices
// =========================================================================

pub struct DiodeDevices<const N: usize> {
    pub models: [DiodeModel; N],
    params: DiodeParams<N>,
    pub v_crit: [f64; N],
    pub v_prev: Cell<[f64; N]>,
}

impl<const N: usize> DiodeDevices<N> {
    pub fn new(models: [DiodeModel; N]) -> Self {
        let params = DiodeParams::new(models);
        let v_crit = params.get_v_crit();

        Self {
            models,
            params,
            v_crit,
            v_prev: Cell::new([0f64; N]),
        }
    }

    pub fn dx1() -> Self {
        Self::new([DiodeModel::DX1; N])
    }

    pub fn dx2() -> Self {
        Self::new([DiodeModel::DX2; N])
    }

    #[inline]
    fn get_v_prev(&self, idx: usize) -> f64 {
        unsafe {
            let ptr = self.v_prev.as_ptr() as *mut f64;
            *ptr.add(idx)
        }
    }

    #[inline]
    fn store_v_lim(&self, v: f64, idx: usize) {
        unsafe {
            let ptr = self.v_prev.as_ptr() as *mut f64;
            *ptr.add(idx) = v;
        }
    }

    #[inline]
    pub fn calc(&self, v_a: f64, v_c: f64, idx: usize) -> DiodeOutput {
        let v_d = v_a - v_c;
        let v_prev = self.get_v_prev(idx);
        let params = self.models[idx].params();
        let v = pnjlim(v_d, v_prev, self.v_crit[idx], params.n_vt);
        self.store_v_lim(v, idx);

        let (i, g) = calc_i_g(v, params.n_vt, params.i_s);
        let i_eq = i - g * v;

        DiodeOutput { i_eq, g }
    }
}

// =========================================================================
// Neon Simd
// =========================================================================

pub struct SimdDiodeOutput<const N: usize> {
    pub i_eq: [f64; N],
    pub g: [f64; N],
}

#[cfg(target_feature = "neon")]
impl SimdDiodeOutput<4> {
    #[inline]
    pub fn calc_x4(
        devices: &DiodeDevices<4>,
        v_a: [f64; 4],
        v_c: [f64; 4],
    ) -> Self {
        unsafe {
            let v_a = vld1q_f64_x2(v_a.as_ptr());
            let v_c = vld1q_f64_x2(v_c.as_ptr());
            let v_d = math::simd::fsub64_4x4(v_a, v_c);

            let v_prev_ptr = devices.v_prev.as_ptr() as *mut f64;
            let v_crit = vld1q_f64_x2(devices.v_crit.as_ptr());
            let v_prev = vld1q_f64_x2(v_prev_ptr);

            let params = devices.params.as_neon_params();
            let v = simd_pnjlim_x4(v_d, v_prev, v_crit, params.n_vt);
            vst1q_f64_x2(v_prev_ptr, v);

            Self::neon_x4_inner(params, v)
        }
    }

    #[inline]
    fn neon_x4_inner(params: NeonParams<float64x2x2_t>, v: float64x2x2_t) -> Self {
        let (i, g) = simd_calc_i_g_x4(v, params.n_vt, params.i_s);
        let i_eq = math::simd::fms64_4x4x4(i, g, v);

        Self {
            i_eq: math::simd::ftransmute64_x4(i_eq),
            g: math::simd::ftransmute64_x4(g),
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
pub fn pnjlim(v_new: f64, v_old: f64, v_crit: f64, n_vt: f64) -> f64 {
    if v_new > v_crit && (v_new - v_old).abs() > (n_vt + n_vt) {
        if v_old > 0.0 {
            let arg = 1.0 + (v_new - v_old) / n_vt;
            if arg > 0.0 { v_old + n_vt * arg.ln() } else { v_crit }
        } else {
            n_vt * (v_new / n_vt).ln()
        }
    } else if v_new < 0.0 {
        let arg = if v_old > 0.0 { -v_old - 1.0 } else { 2.0 * v_old - 1.0 };
        if v_new < arg { arg } else { v_new }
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
        let one = vdupq_n_f64(1.0);
        let zero = vdupq_n_f64(0.0);

        let two_vt = vaddq_f64(n_vt, n_vt);
        let diff = vsubq_f64(v_new, v_old);
        let abs_diff = vabsq_f64(diff);

        let v_new_gt = vcgtq_f64(v_new, v_crit);
        let abs_diff_2 = vcgtq_f64(abs_diff, two_vt);
        let needs_limit = vandq_u64(v_new_gt, abs_diff_2);

        let diff_div_nvt = vdivq_f64(diff, n_vt);
        let arg = vaddq_f64(one, diff_div_nvt);
        let arg_positive = vcgtq_f64(arg, zero);
        let ln_arg = math::simd::ln_x2(arg);

        let return_a = vfmaq_f64(v_old, n_vt, ln_arg);
        let return_a = vbslq_f64(arg_positive, return_a, v_crit);
        let v_old_positive = vcgtq_f64(v_old, zero);
        let v_ratio = vdivq_f64(v_new, n_vt);
        let ln_v = math::simd::ln_x2(v_ratio);
        let nvt_ln_v = vmulq_f64(n_vt, ln_v);
        let upper_limited = vbslq_f64(v_old_positive, return_a, nvt_ln_v);

        let neg_v_old = vnegq_f64(v_old);
        let arg_positive = vsubq_f64(neg_v_old, one);
        let two_v_old = vaddq_f64(v_old, v_old);
        let arg_negative = vsubq_f64(two_v_old, one);
        let arg = vbslq_f64(v_old_positive, arg_positive, arg_negative);
        let v_new_lt_arg = vcltq_f64(v_new, arg);
        let lower_limited = vbslq_f64(v_new_lt_arg, arg, v_new);

        vbslq_f64(needs_limit, upper_limited, lower_limited)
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
    unsafe {
        let one = vdupq_n_f64(1.0);
        let zero = vdupq_n_f64(0.0);

        let two_vt = math::simd::fadd64_4x4(n_vt, n_vt);
        let diff = math::simd::fsub64_4x4(v_new, v_old);
        let abs_diff = math::simd::fabs64_x4(diff);

        let v_new_gt = math::simd::fcgt64_4x4(v_new, v_crit);
        let abs_diff_2 = math::simd::fcgt64_4x4(abs_diff, two_vt);
        let needs_limit = math::simd::uand64_4x4(v_new_gt, abs_diff_2);

        let diff_div_nvt = math::simd::fdiv64_4x4(diff, n_vt);
        let arg = math::simd::fadd64_4x2(diff_div_nvt, one);
        let arg_positive = math::simd::fcgt64_4x2(arg, zero);
        let ln_arg = math::simd::ln_x4(arg);

        let return_a = math::simd::fma64_4x4x4(v_old, n_vt, ln_arg);
        let return_a = math::simd::fselect64_4x4x4(arg_positive, return_a, v_crit);
        let v_old_positive = math::simd::fcgt64_4x2(v_old, zero);
        let v_ratio = math::simd::fdiv64_4x4(v_new, n_vt);
        let ln_v = math::simd::ln_x4(v_ratio);
        let nvt_ln_v = math::simd::fmul64_4x4(n_vt, ln_v);
        let upper_limited = math::simd::fselect64_4x4x4(v_old_positive, return_a, nvt_ln_v);

        let neg_v_old = math::simd::fneg64_x4(v_old);
        let arg_positive = math::simd::fsub64_4x2(neg_v_old, one);
        let two_v_old = math::simd::fadd64_4x4(v_old, v_old);
        let arg_negative = math::simd::fsub64_4x2(two_v_old, one);
        let arg = math::simd::fselect64_4x4x4(v_old_positive, arg_positive, arg_negative);
        let v_new_lt_arg = math::simd::fclt64_4x4(v_new, arg);
        let lower_limited = math::simd::fselect64_4x4x4(v_new_lt_arg, arg, v_new);

        math::simd::fselect64_4x4x4(needs_limit, upper_limited, lower_limited)
    }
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
        let one = vdupq_n_f64(1.0);
        let v_nvt = vdivq_f64(v, n_vt);
        let (exp, d_exp) = math::simd::safe_exp_x2(v_nvt, exp_limit);
        let exp_m1 = vsubq_f64(exp, one);
        let dexp_nvt = vdivq_f64(d_exp, n_vt);
        let i = vmulq_f64(i_s, exp_m1);
        let g = vmulq_f64(i_s, dexp_nvt);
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
    let one = unsafe { vdupq_n_f64(1.0) };
    let v_nvt = math::simd::fdiv64_4x4(v, n_vt);
    let (exp, d_exp) = math::simd::safe_exp_x4(v_nvt, exp_limit);
    let exp_m1 = math::simd::fsub64_4x2(exp, one);
    let dexp_nvt = math::simd::fdiv64_4x4(d_exp, n_vt);
    let i = math::simd::fmul64_4x4(i_s, exp_m1);
    let g = math::simd::fmul64_4x4(i_s, dexp_nvt);
    (i, g)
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
