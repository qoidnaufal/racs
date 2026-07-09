//! # Linearized plate Current
//! Ia-linear = Ia0 + gm1(Vg1(1) - Vg1(0)) + gds(Va(1) - Va(0)) + gm2(Vg2(1) - Vg2(0))
//! I-offset = Ia(0) - (gm * Vg1(0)) - (gds * Va(0)) - (gm2 * Vg2(0))
//!
//! # Transformer Equations
//! Vprimary - (n * Vsecondary) = 0 => (VN021 - VN013) - (n * (VN014 - VGND)) = 0

use core::f64::consts::FRAC_2_PI;

#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;

const EXP_LIMIT: f64 = 80.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PentodeModel {
    GC6L6,
    EL34
}

impl PentodeModel {
    pub const fn cgk(self) -> f64 {
        match self {
            PentodeModel::GC6L6 => GC6L6.cgk,
            PentodeModel::EL34 => EL34.cgk,
        }
    }

    pub const fn cag1(self) -> f64 {
        match self {
            PentodeModel::GC6L6 => GC6L6.cag1,
            PentodeModel::EL34 => EL34.cag1,
        }
    }

    pub const fn cak(self) -> f64 {
        match self {
            PentodeModel::GC6L6 => GC6L6.cak,
            PentodeModel::EL34 => EL34.cak,
        }
    }
}

// pub const CAG_PENTODE: f64 = 0.4e-12;
// pub const CAK_PENTODE: f64 = 12e-12;
// pub const CGK_PENTODE: f64 = 10e-12;

pub struct Params {
    pub mu: f64,
    pub ex: f64,
    pub kg1: f64,
    pub kg2: f64,
    pub kp: f64,
    pub kvb: f64,
    pub rgi: f64,
    pub vct: f64,
    pub cgk: f64,
    pub cag1: f64,
    pub cak: f64,
}

// .subckt 6L6GC_model 1 2 3 4
// .param mu=8.7
// .param ex=1.35
// .param kg1=1460
// .param kg2=4500
// .param kp=48
// .param kvb=12
// .param  rgi=1000
// .param vct=0.0
// .param  ccg=14P
// .param  cpg1=0.85p
// .param  ccp=12p
// re1  7 0  1G
// e1   7 0  value={v(4,3)/kp*log(1+exp((1/mu+v(2,3)/sqrt(kvb+v(4,3)*v(4,3)))*kp))}
// b1   1 3  I='max(pwr(v(7),ex)/kg1*atan(v(1,3)/kvb),0)'
// b2   4 3  I='max(pwr(v(4,3)/mu+v(2,3),ex)/kg2,0)'
// rcp  1 3  1G
// c1   2 3  {ccg}
// c2   1 2  {cpg1}
// c3   1 3  {ccp}
// r1   2 5  {rgi}
// d3   5 3  dx
// .model dx d(is=1n rs=1 cjo=10pf tt=1n)
pub const GC6L6: Params = Params {
    mu: 8.7,
    ex: 1.35,
    kg1: 1460.0, // 1060.0
    kg2: 4500.0,
    kp: 48.0,
    kvb: 12.0,
    rgi: 1e3,
    vct: 0.0,
    cgk: 14e-12,
    cag1: 0.85e-12,
    cak: 12e-12,
};

// .subckt EL34_model 1 2 3 4
// .param mu=11
// .param ex=1.35
// .param kg1=650
// .param kg2=4200
// .param kp=60
// .param kvb=24
// .param  rgi=1000
// .param vct=0.0
// .param  ccg=15p
// .param  cpg1=1p
// .param  ccp=8p
// re1  7 0  1G
// e1   7 0  value={v(4,3)/kp*log(1+exp((1/mu+v(2,3)/sqrt(kvb+v(4,3)*v(4,3)))*kp))}
// b1   1 3  I='max(pwr(v(7),ex)/kg1*atan(v(1,3)/kvb),0)'
// b2   4 3  I='max(pwr(v(4,3)/mu+v(2,3),ex)/kg2,0)'
// rcp  1 3  1G
// c1   2 3  {ccg}
// c2   1 2  {cpg1}
// c3   1 3  {ccp}
// r1   2 5  {rgi}
// d3   5 3  dx
// .model dx d(is=1n rs=1 cjo=10pf tt=1n)
pub const EL34: Params = Params {
    mu: 11.0,
    ex: 1.35,
    kg1: 650.0,
    kg2: 4500.0,
    kp: 48.0,
    kvb: 12.0,
    rgi: 1e3,
    vct: 0.0,
    cgk: 15e-12,
    cag1: 1e-12,
    cak: 8e-12,
};

pub struct PentodeOuput {
    /// Grid current
    pub ig_eq: f64,
    /// Plate current
    pub ip_eq: f64,
    /// dIg/dVg
    pub g_grid: f64,
    /// dIp/dVp
    pub g_plate: f64,
    /// dIp/dVg1
    pub g_m1: f64,
    /// dIp/dVg2
    pub g_m2: f64,
}

impl PentodeModel {
    pub fn calc(self, v_p: f64, v_g1: f64, v_g2: f64) -> PentodeOuput {
        match self {
            PentodeModel::GC6L6 => GC6L6.calc(v_p, v_g1, v_g2),
            PentodeModel::EL34 => EL34.calc(v_p, v_g1, v_g2),
        }
    }
}

impl Params {
    pub fn calc(&self, v_p: f64, v_g1: f64, v_g2: f64) -> PentodeOuput {
        let v_g2 = v_g2.max(1e-6);

        let arg = self.kp * (self.mu.recip() + v_g1 / v_g2);
        let (softplus, sigmoid) = math::softplus_sigmoid(arg, EXP_LIMIT);
        let e1 = ((v_g2 / self.kp) * softplus).max(0.0);

        let atan_term = (v_p / self.kvb).atan();
        let e1px_kg1 = e1.powf(self.ex) / self.kg1;
        let ip_arg = e1px_kg1 * FRAC_2_PI;
        let ip = (ip_arg * atan_term).max(0.0);
        let ig = v_g2.powf(self.ex) / self.kg2;

        let de1_dvg1 = sigmoid;
        let de1_dvg2 = softplus / self.kp - (v_g1 / v_g2) * de1_dvg1;

        let mask = e1 > 1e-12;
        let ex_ip = self.ex * ip;
        let g_m1 = if mask { ex_ip / e1 * de1_dvg1 } else { 0.0 };
        let g_m2 = if mask { ex_ip / e1 * de1_dvg2 } else { 0.0 };
        let g_plate = (ip_arg * self.kvb / (self.kvb * self.kvb + v_p * v_p)).max(1e-12);

        let g_grid = self.ex * ig / v_g2;

        let ip_eq = ip - g_plate * v_p - g_m1 * v_g1 - g_m2 * v_g2;
        let ig_eq = ig - g_grid * v_g2;

        PentodeOuput {
            ig_eq,
            ip_eq,
            g_grid,
            g_plate,
            g_m1,
            g_m2,
        }
    }
}

pub struct SimdParams<const N: usize> {
    pub mu: [f64; N],
    pub ex: [f64; N],
    pub kg1: [f64; N],
    pub kg2: [f64; N],
    pub kp: [f64; N],
    pub kvb: [f64; N],
    pub rgi: [f64; N],
    pub vct: [f64; N],
}

impl<const N: usize> SimdParams<N> {
    const INIT: Self = Self {
        mu: [0f64; N],
        ex: [0f64; N],
        kg1: [0f64; N],
        kg2: [0f64; N],
        kp: [0f64; N],
        kvb: [0f64; N],
        rgi: [0f64; N],
        vct: [0f64; N],
    };

    pub fn new(models: [PentodeModel; N]) -> Self {
        let mut this = Self::INIT;
        models.iter().enumerate().for_each(|(i, model)| {
            let params = match model {
                PentodeModel::GC6L6 => &GC6L6,
                PentodeModel::EL34 => &EL34,
            };
            this.mu[i] = params.mu;
            this.ex[i] = params.ex;
            this.kg1[i] = params.kg1;
            this.kg2[i] = params.kg2;
            this.kp[i] = params.kp;
            this.kvb[i] = params.kvb;
            this.rgi[i] = params.rgi;
            this.vct[i] = params.vct;
        });
        this
    }
}

#[cfg(target_feature = "neon")]
pub struct NeonParamsx4 {
    pub mu: float64x2x2_t,
    pub ex: float64x2x2_t,
    pub kg1: float64x2x2_t,
    pub kg2: float64x2x2_t,
    pub kp: float64x2x2_t,
    pub kvb: float64x2x2_t,
    pub rgi: float64x2x2_t,
    pub vct: float64x2x2_t,
}

#[cfg(target_feature = "neon")]
impl SimdParams<4> {
    fn as_neon_params(&self) -> NeonParamsx4 {
        unsafe {
            NeonParamsx4 {
                mu: vld1q_f64_x2(self.mu.as_ptr()),
                ex: vld1q_f64_x2(self.ex.as_ptr()),
                kg1: vld1q_f64_x2(self.kg1.as_ptr()),
                kg2: vld1q_f64_x2(self.kg2.as_ptr()),
                kp: vld1q_f64_x2(self.kp.as_ptr()),
                kvb: vld1q_f64_x2(self.kvb.as_ptr()),
                rgi: vld1q_f64_x2(self.rgi.as_ptr()),
                vct: vld1q_f64_x2(self.vct.as_ptr()),
            }
        }
    }
}

pub struct SimdPentode<const N: usize> {
    /// Grid current
    pub ig_eq: [f64; N],
    /// Plate current
    pub ip_eq: [f64; N],
    /// dIg/dVg
    pub g_grid: [f64; N],
    /// dIp/dVp
    pub g_plate: [f64; N],
    /// dIp/dVg1
    pub g_m1: [f64; N],
    /// dIp/dVg2
    pub g_m2: [f64; N],
}

#[inline]
#[cfg(target_feature = "neon")]
pub fn calc_4(params: &SimdParams<4>, vp: [f64; 4], vg1: [f64; 4], vg2: [f64; 4]) -> SimdPentode<4> {
    simdx4_inner(
        params.as_neon_params(),
        unsafe { vld1q_f64_x2(vp.as_ptr()) },
        unsafe { vld1q_f64_x2(vg1.as_ptr()) },
        unsafe { vld1q_f64_x2(vg2.as_ptr()) },
    )
}

#[inline]
#[cfg(target_feature = "neon")]
fn simdx4_inner(
    params: NeonParamsx4,
    vp: float64x2x2_t,
    vg1: float64x2x2_t,
    vg2: float64x2x2_t,
) -> SimdPentode<4> {
    let one = unsafe { vdupq_n_f64(1.0) };
    let zero = unsafe { vdupq_n_f64(0.0) };
    let guard = unsafe { vdupq_n_f64(1e-6) };
    let floor = unsafe { vdupq_n_f64(1e-12) };
    let frac_2_pi = unsafe { vdupq_n_f64(FRAC_2_PI) };

    let vg2 = math::simd::vmaxq_f64x4x2(vg2, guard);
    let mu_inv = math::simd::vdivq_f64x2x4(one, params.mu);
    let vg1_div_vg2 = math::simd::vdivq_f64x4(vg1, vg2);

    let arg = math::simd::vmulq_f64x4(params.kp, math::simd::vaddq_f64x4(mu_inv, vg1_div_vg2));
    let (softplus, de1_dvg1) = math::simd::softplus_sigmoid_x4(arg, floor, EXP_LIMIT);
    let e1 = math::simd::vmaxq_f64x4x2(
        math::simd::vmulq_f64x4(math::simd::vdivq_f64x4(vg2, params.kp), softplus),
        zero,
    );

    let e1px_kg1 = math::simd::vdivq_f64x4(
        math::simd::powf_x4(e1, params.ex),
        params.kg1
    );
    let ip_arg = math::simd::vmulq_f64x4x2(e1px_kg1, frac_2_pi);
    let atan_term = math::simd::atan_f64x4(math::simd::vdivq_f64x4(vp, params.kvb));
    let ip = math::simd::vmaxq_f64x4x2(math::simd::vmulq_f64x4(ip_arg, atan_term), zero);
    let ig = math::simd::vdivq_f64x4(math::simd::powf_x4(vg2, params.ex), params.kg2);

    let de1_dvg2 = math::simd::vfmsq_f64x4(
        math::simd::vdivq_f64x4(softplus, params.kp),
        vg1_div_vg2,
        de1_dvg1
    );

    let mask = math::simd::vcgtq_f64x4x2(e1, floor);
    let kvb_sq = math::simd::vmulq_f64x4(params.kvb, params.kvb);

    let g_grid = math::simd::vdivq_f64x4(math::simd::vmulq_f64x4(params.ex, ig), vg2);
    let g_plate = math::simd::vmaxq_f64x4x2(
        math::simd::vdivq_f64x4(
            math::simd::vmulq_f64x4(ip_arg, params.kvb),
            math::simd::vfmaq_f64x4(kvb_sq, vp, vp)
        ),
        floor
    );

    let ex_ip = math::simd::vmulq_f64x4(params.ex, ip);
    let g_m1_arg = math::simd::vmulq_f64x4(ex_ip, de1_dvg1);
    let g_m2_arg = math::simd::vmulq_f64x4(ex_ip, de1_dvg2);

    let g_m1 = math::simd::vbslq_f64x4x2(
        mask,
        math::simd::vdivq_f64x4(g_m1_arg, e1),
        zero,
    );
    let g_m2 = math::simd::vbslq_f64x4x2(
        mask,
        math::simd::vdivq_f64x4(g_m2_arg, e1),
        zero,
    );

    let ig_eq = math::simd::vfmsq_f64x4(ig, g_grid, vg2);
    let ip_eq = math::simd::vfmsq_f64x4(
        math::simd::vfmsq_f64x4(
            math::simd::vfmsq_f64x4(ip, g_plate, vp),
            g_m1,
            vg1,
        ),
        g_m2,
        vg2
    );

    SimdPentode {
        ig_eq: math::simd::transmute_f64x4(ig_eq),
        ip_eq: math::simd::transmute_f64x4(ip_eq),
        g_grid: math::simd::transmute_f64x4(g_grid),
        g_plate: math::simd::transmute_f64x4(g_plate),
        g_m1: math::simd::transmute_f64x4(g_m1),
        g_m2: math::simd::transmute_f64x4(g_m2),
    }
}
