//! # Model
//! The triode being modeled is the 12ax7, using Dempwolf-Zolzer's model
//! based on the following equations:
//!
//! ### Smoothing function
//! h(x) = ln(1 + e^(C*x)) * 1/C
//!
//! ### Cathode & Grid current
//! Ik = GK * (ln (1 + exp(Vk_eff_arg)) / C)^Y;
//! Ig = GG * (ln (1 + exp(Vg_eff_arg)) / CG)^E + IG0
//! 
//! ### Final equations
//! Vk_eff_arg = C * (Vp/mu + Vg);
//! Vg_eff_arg = CG * Vg
//! 
//! Ik = GK * (ln (1 + exp(C * (Vp/MU + Vg))) * 1/CK)^Y
//! Ig = GG * (ln (1 + exp(CG * Vg)) * 1/CG)^E + IG0
//! 
//! Ia = Ik - Ig

use core::arch::aarch64::*;
use math::Sample;

// ==========================================================================
// State
// ==========================================================================

pub struct State {
    /// Grid current
    pub ig:   Sample,
    /// Plate current
    pub ip:   Sample,
    /// Grid conductance (dIg / dVg)
    pub g_grid: Sample,
    /// Plate conductance (dIp / dVp)
    pub g_plate:  Sample,
    /// Transconductance (dIp / dVg)
    pub g_m:  Sample,
}

pub struct SimdState<const N: usize> {
    pub ig: [Sample; N],
    pub ip: [Sample; N],
    pub g_grid: [Sample; N],
    pub g_plate: [Sample; N],
    pub g_m: [Sample; N],
}

impl State {
    pub const INIT: Self = Self {
        ig: 0.0,
        ip: 0.0,
        g_grid: 1e-12,
        g_plate: 1e-12,
        g_m: 1e-12,
    };
}

// ==========================================================================
// TriodeModel
// ==========================================================================

#[derive(Default, Clone, Copy)]
pub enum TriodeModel {
    #[default]
    Rsd1,
    Rsd2,
    Ehx,
    /// use [`Triode::koren`] or [`Triode::koren_simd_2`] or [`Triode::koren_simd_4`]
    Koren,
}

impl TriodeModel {
    #[inline(always)]
    /// only use this on Dempwold-Zolzer's models: Rsd1, Rsd2, Ehx
    pub const fn params<'a>(self) -> &'a Triode {
        match self {
            TriodeModel::Rsd1 => &RSD1,
            TriodeModel::Rsd2 => &RSD2,
            TriodeModel::Ehx => &EHX,
            TriodeModel::Koren => unreachable!(),
        }
    }

    #[inline(always)]
    pub fn calc(self, v_p: Sample, v_g: Sample) -> State {
        match self {
            TriodeModel::Rsd1 => RSD1.calc(v_p, v_g),
            TriodeModel::Rsd2 => RSD2.calc(v_p, v_g),
            TriodeModel::Ehx => EHX.calc(v_p, v_g),
            TriodeModel::Koren => Triode::koren(v_p, v_g),
        }
    }

    #[inline(always)]
    pub fn solve_newton_raphson(self, v_p: Sample, v_g: Sample) -> State {
        match self {
            TriodeModel::Rsd1 => RSD1.newton_raphson(v_p, v_g),
            TriodeModel::Rsd2 => RSD2.newton_raphson(v_p, v_g),
            TriodeModel::Ehx => EHX.newton_raphson(v_p, v_g),
            TriodeModel::Koren => todo!(),
        }
    }

    #[inline(always)]
    /// only use this if the models are same,
    /// otherwise use [`Triode::calc_simd_2`] or [`Triode::koren_simd_2`]
    pub fn calc_simd_2(self, v_p: [Sample; 2], v_g: [Sample; 2]) -> SimdState<2> {
        match self {
            TriodeModel::Rsd1 => Triode::calc_simd_2_inner(&RSD1, &RSD1, v_p, v_g),
            TriodeModel::Rsd2 => Triode::calc_simd_2_inner(&RSD2, &RSD2, v_p, v_g),
            TriodeModel::Ehx => Triode::calc_simd_2_inner(&EHX, &EHX, v_p, v_g),
            TriodeModel::Koren => Triode::koren_simd_2(v_p, v_g),
        }
    }

    #[inline(always)]
    /// only use this if the models are same,
    /// otherwise use [`Triode::koren_simd_4`]
    pub fn calc_simd_4(self, v_p: [Sample; 4], v_g: [Sample; 4]) -> SimdState<4> {
        match self {
            TriodeModel::Rsd1 => todo!(),
            TriodeModel::Rsd2 => todo!(),
            TriodeModel::Ehx => todo!(),
            TriodeModel::Koren => Triode::koren_simd_4(v_p, v_g),
        }
    }
}

// ==========================================================================
// Triode
// ==========================================================================

const EXP_LIMIT: Sample = 80.0;

/// grid-cathode parasitic capacitances
pub const CGK: Sample = 2.3e-12;
/// plate-grid parasitic capacitances
pub const CAG: Sample = 2.4e-12;
/// plate-cathode parasitic capacitances
pub const CAK: Sample = 0.9e-12;

pub struct Triode {
    /// cathode perveance
    g: Sample,
    /// amplification factor
    mu: Sample,
    /// cathode exponent (γ)
    y: Sample,
    /// cathode adaptation factor -> Thermal voltage
    c: Sample,
    /// grid perveance
    gg: Sample,
    /// grid exponent (ξ)
    e: Sample,
    /// grid adaptation factor
    cg: Sample,
    /// grid offset current
    ig0: Sample,
}

/// Sovtek 12AX7 (RSD-1)
pub const RSD1: Triode = Triode {
    g:   2.242e-3,
    mu:  103.2,
    y:   1.26,
    c:   3.4,
    gg:  6.177e-4,
    e:   1.314,
    cg:  9.901,
    ig0: 8.025e-8,
};

/// Sovtek 12AX7 (RSD-2)
pub const RSD2: Triode = Triode {
    g:   2.173e-3,
    mu:  100.2,
    y:   1.28,
    c:   3.19,
    gg:  5.911e-4,
    e:   1.358,
    cg:  11.76,
    ig0: 4.527e-8,
};

/// Electro-Harmonix 12AX7
pub const EHX: Triode = Triode {
    g:   1.371e-3,
    mu:  86.9,
    y:   1.349,
    c:   4.56,
    gg:  3.263e-4,
    e:   1.156,
    cg:  11.99,
    ig0: 3.917e-8,
};

// ==========================================================================
// Dempwolf-Zolzer's model
// ==========================================================================

impl Triode {
    #[inline(always)]
    fn calc(&self, v_p: Sample, v_g: Sample) -> State {
        let vk_eff_arg = self.c * (v_p / self.mu + v_g);
        let ln1p_exp_k = softplus(vk_eff_arg);
        let vk_eff = (ln1p_exp_k / self.c).powf(self.y);

        let vg_eff_arg = self.cg * v_g;
        let ln1p_exp_g = softplus(vg_eff_arg);
        let vg_eff = (ln1p_exp_g / self.cg).powf(self.e);

        let ik = self.g * vk_eff;
        let ig = self.gg * vg_eff + self.ig0;
        let ip = ik - ig;

        // ==================================================================
        // Derivatives
        // ==================================================================

        let sigma_k = sigmoid(vk_eff_arg);
        let sigma_g = sigmoid(vg_eff_arg);

        let dik_dvk = self.g * self.y * self.c * (vk_eff / ln1p_exp_k) * sigma_k;
        let dig_dvg = self.gg * self.e * self.cg * (vg_eff / ln1p_exp_g) * sigma_g;

        let g_plate = dik_dvk / self.mu;
        let g_m = dik_dvk - dig_dvg;
        let g_grid = dig_dvg;

        State { ig, ip, g_grid, g_plate, g_m }
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn calc_simd_2(
        model1: TriodeModel,
        model2: TriodeModel,
        v_p: [Sample; 2],
        v_g: [Sample; 2]
    ) -> SimdState<2> {
        let param1 = model1.params();
        let param2 = model2.params();

        Self::calc_simd_2_inner(param1, param2, v_p, v_g)
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    #[cfg(not(feature = "f32"))]
    fn calc_simd_2_inner(param1: &Self, param2: &Self, v_p: [Sample; 2], v_g: [Sample; 2]) -> SimdState<2> {
        let c_ = [param1.c, param2.c];
        let cg_ = [param1.cg, param2.cg];

        unsafe {
            let mu_recip_vec = vld1q_f64([1.0 / param1.mu, 1.0 / param2.mu].as_ptr());
            let g_vec = vld1q_f64([param1.g, param2.g].as_ptr());
            let y_vec = vld1q_f64([param1.y, param2.y].as_ptr());
            let c_vec = vld1q_f64(c_.as_ptr());
            let gg_vec = vld1q_f64([param1.g, param2.g].as_ptr());
            let e_vec = vld1q_f64([param1.e, param2.e].as_ptr());
            let cg_vec = vld1q_f64(cg_.as_ptr());
            let ig0_vec = vld1q_f64([param1.ig0, param2.ig0].as_ptr());

            let v_p_vec = vld1q_f64(v_p.as_ptr());
            let v_g_vec = vld1q_f64(v_g.as_ptr());

            let vp_mu = vmulq_f64(v_p_vec, mu_recip_vec);
            let vk_eff_arg = vmulq_f64(c_vec, vaddq_f64(vp_mu, v_g_vec));
            let vg_eff_arg = vmulq_f64(cg_vec, v_g_vec);

            let vk_eff_arg_ = core::mem::transmute::<_, [Sample; 2]>(vk_eff_arg);
            let vg_eff_arg_ = core::mem::transmute::<_, [Sample; 2]>(vg_eff_arg);

            let ln1p_k = [softplus(vk_eff_arg_[0]), softplus(vk_eff_arg_[1])];
            let ln1p_g = [softplus(vg_eff_arg_[0]), softplus(vg_eff_arg_[1])];
            let sig_k = [sigmoid(vk_eff_arg_[0]), sigmoid(vk_eff_arg_[1])];
            let sig_g = [sigmoid(vg_eff_arg_[0]), sigmoid(vg_eff_arg_[1])];

            let vk_eff = [
                (ln1p_k[0] / c_[0]).powf(param1.y),
                (ln1p_k[1] / c_[1]).powf(param2.y)
            ];
            let vg_eff = [
                (ln1p_g[0] / cg_[0]).powf(param1.e),
                (ln1p_g[1] / cg_[1]).powf(param2.e)
            ];

            let ln1p_k_vec = vld1q_f64(ln1p_k.as_ptr());
            let ln1p_g_vec = vld1q_f64(ln1p_g.as_ptr());
            let sig_k_vec = vld1q_f64(sig_k.as_ptr());
            let sig_g_vec = vld1q_f64(sig_g.as_ptr());
            let vk_eff_vec = vld1q_f64(vk_eff.as_ptr());
            let vg_eff_vec = vld1q_f64(vg_eff.as_ptr());

            let ik_vec = vmulq_f64(g_vec, vk_eff_vec);
            let ig_vec = vfmaq_f64(ig0_vec, gg_vec, vg_eff_vec);
            let ip_vec = vsubq_f64(ik_vec, ig_vec);

            let gyc = vmulq_f64(vmulq_f64(g_vec, y_vec), c_vec);
            let dik_vec = vmulq_f64(
                vmulq_f64(gyc, vdivq_f64(vk_eff_vec, ln1p_k_vec)),
                sig_k_vec
            );

            let ggecg = vmulq_f64(vmulq_f64(gg_vec, e_vec), cg_vec);
            let dig_vec = vmulq_f64(
                vmulq_f64(ggecg, vdivq_f64(vg_eff_vec, ln1p_g_vec)),
                sig_g_vec
            );

            let g_plate_vec = vmulq_f64(dik_vec, mu_recip_vec);
            let g_m_vec = vsubq_f64(dik_vec, dig_vec);

            SimdState {
                ig: core::mem::transmute(ig_vec),
                ip: core::mem::transmute(ip_vec),
                g_grid: core::mem::transmute(dig_vec),
                g_plate: core::mem::transmute(g_plate_vec),
                g_m: core::mem::transmute(g_m_vec),
            }
        }
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    #[cfg(feature = "f32")]
    fn calc_simd_2_inner(param1: &Self, param2: &Self, v_p: [Sample; 2], v_g: [Sample; 2]) -> SimdState<2> {
        let c_ = [param1.c, param2.c];
        let cg_ = [param1.cg, param2.cg];

        unsafe {
            let mu_recip_vec = vld1_f32([1.0 / param1.mu, 1.0 / param2.mu].as_ptr());
            let g_vec = vld1_f32([param1.g, param2.g].as_ptr());
            let y_vec = vld1_f32([param1.y, param2.y].as_ptr());
            let c_vec = vld1_f32(c_.as_ptr());
            let gg_vec = vld1_f32([param1.g, param2.g].as_ptr());
            let e_vec = vld1_f32([param1.e, param2.e].as_ptr());
            let cg_vec = vld1_f32(cg_.as_ptr());
            let ig0_vec = vld1_f32([param1.ig0, param2.ig0].as_ptr());

            let v_p_vec = vld1_f32(v_p.as_ptr());
            let v_g_vec = vld1_f32(v_g.as_ptr());

            let vp_mu = vmul_f32(v_p_vec, mu_recip_vec);
            let vk_eff_arg = vmul_f32(c_vec, vadd_f32(vp_mu, v_g_vec));
            let vg_eff_arg = vmul_f32(cg_vec, v_g_vec);

            let vk_eff_arg_ = core::mem::transmute::<_, [Sample; 2]>(vk_eff_arg);
            let vg_eff_arg_ = core::mem::transmute::<_, [Sample; 2]>(vg_eff_arg);

            let ln1p_k = [softplus(vk_eff_arg_[0]), softplus(vk_eff_arg_[1])];
            let ln1p_g = [softplus(vg_eff_arg_[0]), softplus(vg_eff_arg_[1])];
            let sig_k = [sigmoid(vk_eff_arg_[0]), sigmoid(vk_eff_arg_[1])];
            let sig_g = [sigmoid(vg_eff_arg_[0]), sigmoid(vg_eff_arg_[1])];

            let vk_eff = [
                (ln1p_k[0] / c_[0]).powf(param1.y),
                (ln1p_k[1] / c_[1]).powf(param2.y)
            ];
            let vg_eff = [
                (ln1p_g[0] / cg_[0]).powf(param1.e),
                (ln1p_g[1] / cg_[1]).powf(param2.e)
            ];

            let ln1p_k_vec = vld1_f32(ln1p_k.as_ptr());
            let ln1p_g_vec = vld1_f32(ln1p_g.as_ptr());
            let sig_k_vec = vld1_f32(sig_k.as_ptr());
            let sig_g_vec = vld1_f32(sig_g.as_ptr());
            let vk_eff_vec = vld1_f32(vk_eff.as_ptr());
            let vg_eff_vec = vld1_f32(vg_eff.as_ptr());

            let ik_vec = vmul_f32(g_vec, vk_eff_vec);
            let ig_vec = vfma_f32(ig0_vec, gg_vec, vg_eff_vec);
            let ip_vec = vsub_f32(ik_vec, ig_vec);

            let gyc = vmul_f32(vmul_f32(g_vec, y_vec), c_vec);
            let dik_vec = vmul_f32(
                vmul_f32(gyc, vdiv_f32(vk_eff_vec, ln1p_k_vec)),
                sig_k_vec
            );

            let ggecg = vmul_f32(vmul_f32(gg_vec, e_vec), cg_vec);
            let dig_vec = vmul_f32(
                vmul_f32(ggecg, vdiv_f32(vg_eff_vec, ln1p_g_vec)),
                sig_g_vec
            );

            let g_plate_vec = vmul_f32(dik_vec, mu_recip_vec);
            let g_m_vec = vsub_f32(dik_vec, dig_vec);

            let ig = core::mem::transmute::<_, [Sample; 2]>(ig_vec);
            let ip = core::mem::transmute::<_, [Sample; 2]>(ip_vec);
            let g_grid = core::mem::transmute::<_, [Sample; 2]>(dig_vec);
            let g_plate = core::mem::transmute::<_, [Sample; 2]>(g_plate_vec);
            let g_m = core::mem::transmute::<_, [Sample; 2]>(g_m_vec);

            SimdState {
                ig,
                ip,
                g_grid,
                g_plate,
                g_m,
            }
        }
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn calc_simd_4(
        model1: TriodeModel,
        model2: TriodeModel,
        model3: TriodeModel,
        model4: TriodeModel,
        v_p: [Sample; 4],
        v_g: [Sample; 4]
    ) -> SimdState<4> {
        let param1 = model1.params();
        let param2 = model2.params();
        let param3 = model3.params();
        let param4 = model4.params();

        Self::calc_simd_4_inner(param1, param2, param3, param4, v_p, v_g)
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    #[cfg(not(feature = "f32"))]
    fn calc_simd_4_inner(
        param1: &Self, param2: &Self,
        param3: &Self, param4: &Self,
        v_p: [Sample; 4], v_g: [Sample; 4]
    ) -> SimdState<4> {
        let c_ = [param1.c, param2.c, param3.c, param4.c];
        let cg_ = [param1.cg, param2.cg, param3.cg, param4.cg];

        unsafe {
            let mu_recip_vec = vld1q_f64_x2([
                1.0 / param1.mu, 1.0 / param2.mu,
                1.0 / param3.mu, 1.0 / param4.mu,
            ].as_ptr());
            let g_vec = vld1q_f64_x2([param1.g, param2.g, param3.g, param4.g].as_ptr());
            let y_vec = vld1q_f64_x2([param1.y, param2.y, param3.y, param4.y].as_ptr());
            let c_vec = vld1q_f64_x2(c_.as_ptr());
            let gg_vec = vld1q_f64_x2([param1.g, param2.g, param3.g, param4.g].as_ptr());
            let e_vec = vld1q_f64_x2([param1.e, param2.e, param3.e, param4.e].as_ptr());
            let cg_vec = vld1q_f64_x2(cg_.as_ptr());
            let ig0_vec = vld1q_f64_x2([param1.ig0, param2.ig0, param3.ig0, param4.ig0].as_ptr());

            let v_p_vec = vld1q_f64_x2(v_p.as_ptr());
            let v_g_vec = vld1q_f64_x2(v_g.as_ptr());

            let vp_mu = float64x2x2_t(
                vmulq_f64(v_p_vec.0, mu_recip_vec.0),
                vmulq_f64(v_p_vec.1, mu_recip_vec.1),
            );
            let vk_eff_arg = float64x2x2_t(
                vmulq_f64(c_vec.0, vaddq_f64(vp_mu.0, v_g_vec.0)),
                vmulq_f64(c_vec.1, vaddq_f64(vp_mu.1, v_g_vec.1)),
            );
            let vg_eff_arg = float64x2x2_t(
                vmulq_f64(cg_vec.0, v_g_vec.0),
                vmulq_f64(cg_vec.1, v_g_vec.1),
            );

            let vk_eff_arg_ = core::mem::transmute::<_, [Sample; 4]>(vk_eff_arg);
            let vg_eff_arg_ = core::mem::transmute::<_, [Sample; 4]>(vg_eff_arg);

            let ln1p_k = [softplus(vk_eff_arg_[0]), softplus(vk_eff_arg_[1]), softplus(vk_eff_arg_[2]), softplus(vk_eff_arg_[3])];
            let ln1p_g = [softplus(vg_eff_arg_[0]), softplus(vg_eff_arg_[1]), softplus(vg_eff_arg_[2]), softplus(vg_eff_arg_[3])];
            let sig_k = [sigmoid(vk_eff_arg_[0]), sigmoid(vk_eff_arg_[1]), sigmoid(vk_eff_arg_[2]), sigmoid(vk_eff_arg_[3])];
            let sig_g = [sigmoid(vg_eff_arg_[0]), sigmoid(vg_eff_arg_[1]), sigmoid(vg_eff_arg_[2]), sigmoid(vg_eff_arg_[3])];

            let vk_eff = [
                (ln1p_k[0] / c_[0]).powf(param1.y),
                (ln1p_k[1] / c_[1]).powf(param2.y),
                (ln1p_k[2] / c_[2]).powf(param3.y),
                (ln1p_k[3] / c_[3]).powf(param4.y),
            ];
            let vg_eff = [
                (ln1p_g[0] / cg_[0]).powf(param1.e),
                (ln1p_g[1] / cg_[1]).powf(param2.e),
                (ln1p_g[2] / cg_[2]).powf(param3.e),
                (ln1p_g[3] / cg_[3]).powf(param4.e),
            ];

            let ln1p_k_vec = vld1q_f64_x2(ln1p_k.as_ptr());
            let ln1p_g_vec = vld1q_f64_x2(ln1p_g.as_ptr());
            let sig_k_vec = vld1q_f64_x2(sig_k.as_ptr());
            let sig_g_vec = vld1q_f64_x2(sig_g.as_ptr());
            let vk_eff_vec = vld1q_f64_x2(vk_eff.as_ptr());
            let vg_eff_vec = vld1q_f64_x2(vg_eff.as_ptr());

            let ik_vec = float64x2x2_t(
                vmulq_f64(g_vec.0, vk_eff_vec.0),
                vmulq_f64(g_vec.1, vk_eff_vec.1),
            );
            let ig_vec = float64x2x2_t(
                vfmaq_f64(ig0_vec.0, gg_vec.0, vg_eff_vec.0),
                vfmaq_f64(ig0_vec.1, gg_vec.1, vg_eff_vec.1),
            );
            let ip_vec = float64x2x2_t(
                vsubq_f64(ik_vec.0, ig_vec.0),
                vsubq_f64(ik_vec.1, ig_vec.1),
            );

            let gyc = float64x2x2_t(
                vmulq_f64(vmulq_f64(g_vec.0, y_vec.0), c_vec.0),
                vmulq_f64(vmulq_f64(g_vec.1, y_vec.1), c_vec.1),
            );
            let dik_inner = float64x2x2_t(
                vmulq_f64(gyc.0, vdivq_f64(vk_eff_vec.0, ln1p_k_vec.0)),
                vmulq_f64(gyc.1, vdivq_f64(vk_eff_vec.1, ln1p_k_vec.1)),
            );
            let dik_vec = float64x2x2_t(
                vmulq_f64(dik_inner.0, sig_k_vec.0),
                vmulq_f64(dik_inner.1, sig_k_vec.1),
            );

            let ggecg = float64x2x2_t(
                vmulq_f64(vmulq_f64(gg_vec.0, e_vec.0), cg_vec.0),
                vmulq_f64(vmulq_f64(gg_vec.1, e_vec.1), cg_vec.1),
            );
            let dig_inner = float64x2x2_t(
                vmulq_f64(ggecg.0, vdivq_f64(vg_eff_vec.0, ln1p_g_vec.0)),
                vmulq_f64(ggecg.1, vdivq_f64(vg_eff_vec.1, ln1p_g_vec.1)),
            );
            let dig_vec = float64x2x2_t(
                vmulq_f64(dig_inner.0, sig_g_vec.0),
                vmulq_f64(dig_inner.1, sig_g_vec.1),
            );

            let g_plate_vec = float64x2x2_t(
                vmulq_f64(dik_vec.0, mu_recip_vec.0),
                vmulq_f64(dik_vec.1, mu_recip_vec.1),
            );
            let g_m_vec = float64x2x2_t(
                vsubq_f64(dik_vec.0, dig_vec.1),
                vsubq_f64(dik_vec.0, dig_vec.1),
            );

            SimdState {
                ig: core::mem::transmute(ig_vec),
                ip: core::mem::transmute(ip_vec),
                g_grid: core::mem::transmute(dig_vec),
                g_plate: core::mem::transmute(g_plate_vec),
                g_m: core::mem::transmute(g_m_vec),
            }
        }
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    #[cfg(feature = "f32")]
    fn calc_simd_4_inner(
        param1: &Self, param2: &Self,
        param3: &Self, param4: &Self,
        v_p: [Sample; 4], v_g: [Sample; 4]
    ) -> SimdState<4> {
        let c_ = [param1.c, param2.c, param3.c, param4.c];
        let cg_ = [param1.cg, param2.cg, param3.cg, param4.cg];

        unsafe {
            let mu_recip_vec = vld1q_f32([
                1.0 / param1.mu, 1.0 / param2.mu,
                1.0 / param3.mu, 1.0 / param4.mu,
            ].as_ptr());
            let g_vec = vld1q_f32([param1.g, param2.g, param3.g, param4.g].as_ptr());
            let y_vec = vld1q_f32([param1.y, param2.y, param3.y, param4.y].as_ptr());
            let c_vec = vld1q_f32(c_.as_ptr());
            let gg_vec = vld1q_f32([param1.g, param2.g, param3.g, param4.g].as_ptr());
            let e_vec = vld1q_f32([param1.e, param2.e, param3.e, param4.e].as_ptr());
            let cg_vec = vld1q_f32(cg_.as_ptr());
            let ig0_vec = vld1q_f32([param1.ig0, param2.ig0, param3.ig0, param4.ig0].as_ptr());

            let v_p_vec = vld1q_f32(v_p.as_ptr());
            let v_g_vec = vld1q_f32(v_g.as_ptr());

            let vp_mu = vmulq_f32(v_p_vec, mu_recip_vec);
            let vk_eff_arg = vmulq_f32(c_vec, vaddq_f32(vp_mu, v_g_vec));
            let vg_eff_arg = vmulq_f32(cg_vec, v_g_vec);

            let vk_eff_arg_ = core::mem::transmute::<_, [Sample; 4]>(vk_eff_arg);
            let vg_eff_arg_ = core::mem::transmute::<_, [Sample; 4]>(vg_eff_arg);

            let ln1p_k = [softplus(vk_eff_arg_[0]), softplus(vk_eff_arg_[1]), softplus(vk_eff_arg_[2]), softplus(vk_eff_arg_[3])];
            let ln1p_g = [softplus(vg_eff_arg_[0]), softplus(vg_eff_arg_[1]), softplus(vg_eff_arg_[2]), softplus(vg_eff_arg_[3])];
            let sig_k = [sigmoid(vk_eff_arg_[0]), sigmoid(vk_eff_arg_[1]), sigmoid(vk_eff_arg_[2]), sigmoid(vk_eff_arg_[3])];
            let sig_g = [sigmoid(vg_eff_arg_[0]), sigmoid(vg_eff_arg_[1]), sigmoid(vg_eff_arg_[2]), sigmoid(vg_eff_arg_[3])];

            let vk_eff = [
                (ln1p_k[0] / c_[0]).powf(param1.y),
                (ln1p_k[1] / c_[1]).powf(param2.y),
                (ln1p_k[2] / c_[2]).powf(param3.y),
                (ln1p_k[3] / c_[3]).powf(param4.y),
            ];
            let vg_eff = [
                (ln1p_g[0] / cg_[0]).powf(param1.e),
                (ln1p_g[1] / cg_[1]).powf(param2.e),
                (ln1p_g[2] / cg_[2]).powf(param3.e),
                (ln1p_g[3] / cg_[3]).powf(param4.e),
            ];

            let ln1p_k_vec = vld1q_f32(ln1p_k.as_ptr());
            let ln1p_g_vec = vld1q_f32(ln1p_g.as_ptr());
            let sig_k_vec = vld1q_f32(sig_k.as_ptr());
            let sig_g_vec = vld1q_f32(sig_g.as_ptr());
            let vk_eff_vec = vld1q_f32(vk_eff.as_ptr());
            let vg_eff_vec = vld1q_f32(vg_eff.as_ptr());

            let ik_vec = vmulq_f32(g_vec, vk_eff_vec);
            let ig_vec = vfmaq_f32(ig0_vec, gg_vec, vg_eff_vec);
            let ip_vec = vsubq_f32(ik_vec, ig_vec);

            let gyc = vmulq_f32(vmulq_f32(g_vec, y_vec), c_vec);
            let dik_inner = vmulq_f32(gyc, vdivq_f32(vk_eff_vec, ln1p_k_vec));
            let dik_vec = vmulq_f32(dik_inner, sig_k_vec);

            let ggecg = vmulq_f32(vmulq_f32(gg_vec, e_vec), cg_vec);
            let dig_inner = vmulq_f32(ggecg, vdivq_f32(vg_eff_vec, ln1p_g_vec));
            let dig_vec = vmulq_f32(dig_inner, sig_g_vec);

            let g_plate_vec = vmulq_f32(dik_vec, mu_recip_vec);
            let g_m_vec = vsubq_f32(dik_vec, dig_vec);

            SimdState {
                ig: core::mem::transmute(ig_vec),
                ip: core::mem::transmute(ip_vec),
                g_grid: core::mem::transmute(dig_vec),
                g_plate: core::mem::transmute(g_plate_vec),
                g_m: core::mem::transmute(g_m_vec),
            }
        }
    }
}

/// `ln(1 + exp(x))` -> clamped to avoid overflow / underflow
#[inline(always)]
fn softplus(x: Sample) -> Sample {
    if x > EXP_LIMIT {
        x
    } else if x < -EXP_LIMIT {
        1e-12
    } else {
        x.exp().ln_1p()
    }
}

/// `σ(x) = exp(x) / (1 + exp(x))` -> clamped for efficiency
#[inline(always)]
fn sigmoid(x: Sample) -> Sample {
    if x > EXP_LIMIT {
        1.0
    } else if x < -EXP_LIMIT {
        1e-12
    } else {
        let e = x.exp();
        e / (1.0 + e)
    }
}

// ==========================================================================
// Koren's model
// ==========================================================================

const MU: Sample = 96.20;
const MU_RECIP: Sample = MU.recip();
const EX: Sample = 1.437;
const KG1: Sample = 613.4;
const KP: Sample = 740.3;
const KVB: Sample = 1672.0;
const RGI: Sample = 2000.0;

impl Triode {
    #[inline(always)]
    pub fn koren(v_p: Sample, v_g: Sample) -> State {
        let v_p = v_p.max(1e-6);

        let mut state = State {
            ig: 0.0,
            ip: 0.0,
            g_grid: 1e-12,
            g_plate: 1e-12,
            g_m: 1e-12,
        };

        let e1_den_sqrt = (KVB + v_p * v_p).sqrt();
        let e1_den = v_g / e1_den_sqrt;

        let e1_exp_arg = KP * (MU_RECIP + e1_den);
        let softplus = if e1_exp_arg < EXP_LIMIT {
            e1_exp_arg.exp().ln_1p()
        } else {
            e1_exp_arg
        };
        let e1 = ((v_p / KP) * softplus).max(0.0);
        state.ip = (EX * e1.ln()).exp() / KG1;

        if state.ip > 1e-12 {
            let exp_val = e1_exp_arg.exp();
            let log_val = exp_val.ln_1p();
            let common_term1 = exp_val / (1.0 + exp_val);

            let pow3 = e1_den_sqrt * e1_den_sqrt * e1_den_sqrt;
            let de1_dvp = KP.recip() * log_val - (v_p * v_g * common_term1) / pow3;
            let de1_dvg = (v_p / e1_den_sqrt) * common_term1;
            let common_term2 = EX * ((1.0 - EX) * e1.ln()).exp() / KG1;

            state.g_plate = common_term2 * de1_dvp;
            state.g_m = common_term2 * de1_dvg;
        }

        if v_g > 0.6 {
            state.ig = (v_g - 0.6) / RGI;
            state.g_grid = 1.0 / RGI;
        }

        state.g_plate = state.g_plate.max(1e-12);
        state.g_m = state.g_m.max(1e-12);
        state.g_grid = state.g_grid.max(1e-12);

        state
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    #[cfg(not(feature = "f32"))]
    fn koren_simd_2(v_p: [Sample; 2], v_g: [Sample; 2]) -> SimdState<2> {
        let v_p = v_p.map(|val| val.max(1e-6));
        let v_p_vec = unsafe { vld1q_f64(v_p.as_ptr()) };
        let v_g_vec = unsafe { vld1q_f64(v_g.as_ptr()) };

        let mut state = SimdState {
            ig: [0f64; 2],
            ip: [0f64; 2],
            g_grid: [0f64; 2],
            g_plate: [0f64; 2],
            g_m: [0f64; 2],
        };

        // let guard = unsafe { vdupq_n_f64(1e-6) };
        // let v_p_safe = unsafe { vmaxnmq_f64(v_p_vec, guard) };
        let kvb = unsafe { vdupq_n_f64(KVB) };
        let e1_den_sqrt = unsafe {
            let v1 = vfmaq_f64(kvb, v_p_vec, v_p_vec);
            vsqrtq_f64(v1)
        };
        let e1_den = unsafe { vdivq_f64(v_g_vec, e1_den_sqrt) };
        let mu_recip = unsafe { vdupq_n_f64(MU_RECIP) };
        let kp = unsafe { vdupq_n_f64(KP) };
        let e1_exp_arg = unsafe {
            let sum = vaddq_f64(mu_recip, e1_den);
            vmulq_f64(kp, sum)
        };

        let e1_exp_arg = unsafe { core::mem::transmute::<_, [Sample; 2]>(e1_exp_arg) };
        let softplus = e1_exp_arg.map(|val| {
            if val < EXP_LIMIT { val.exp().ln_1p() } else { val }
        });

        let softplus = unsafe { vld1q_f64(softplus.as_ptr()) };

        let e1 = unsafe {
            let zero = vdupq_n_f64(0.0);
            let mul = vmulq_f64(vdivq_f64(v_p_vec, kp), softplus);
            let mask = vcgtq_f64(mul, zero);
            vbslq_f64(mask, mul, zero)
        };

        let e1 = unsafe { core::mem::transmute::<_, [Sample; 2]>(e1) };
        state.ip.iter_mut().zip(&e1).for_each(|(ip, e1_val)| {
            *ip = (EX * e1_val.ln()).exp() / KG1;
        });

        let e1_den_sqrt = unsafe { core::mem::transmute::<_, [Sample; 2]>(e1_den_sqrt) };
        let v_p_safe = unsafe { core::mem::transmute::<_, [Sample; 2]>(v_p_vec) };

        let mut g_plate_arr = [1e-12_f64; 2];
        let mut g_m_arr = [1e-12_f64; 2];

        for i in 0..4 {
            if state.ip[i] > 1e-12 {
                let exp_val = e1_exp_arg[i].exp();
                let log_val = exp_val.ln_1p();
                let common_term1 = exp_val / (1.0 + exp_val);

                let pow3 = e1_den_sqrt[i] * e1_den_sqrt[i] * e1_den_sqrt[i];
                let de1_dvp = KP.recip() * log_val - (v_p_safe[i] * v_g[i] * common_term1) / pow3;
                let de1_dvg = (v_p_safe[i] / e1_den_sqrt[i]) * common_term1;
                let common_term2 = EX * ((1.0 - EX) * e1[i].ln()).exp() / KG1;

                g_plate_arr[i] = common_term2 * de1_dvp;
                g_m_arr[i] = common_term2 * de1_dvg;
            }
        }

        let (ig_vec, g_grid_vec) = unsafe {
            let threshold = vdupq_n_f64(0.6);
            let rgi_recip = vdupq_n_f64(1.0 / RGI);
            let min_val = vdupq_n_f64(1e-12);
            let zero = vdupq_n_f64(0.0);

            let mask = vcgtq_f64(v_g_vec, threshold);

            let ig = vbslq_f64(mask, vmulq_f64(vsubq_f64(v_g_vec, threshold), rgi_recip), zero);
            let gg = vbslq_f64(mask, rgi_recip, min_val);

            (ig, gg)
        };

        let (g_plate_vec, g_m_vec) = unsafe {
            let min_val = vdupq_n_f64(1e-12);

            let gp = vld1q_f64(g_plate_arr.as_ptr());
            let gm = vld1q_f64(g_m_arr.as_ptr());

            (vmaxnmq_f64(gp, min_val), vmaxnmq_f64(gm, min_val))
        };

        unsafe {
            vst1q_f64(state.ig.as_mut_ptr(), ig_vec);
            vst1q_f64(state.g_grid.as_mut_ptr(), g_grid_vec);
            vst1q_f64(state.g_plate.as_mut_ptr(), g_plate_vec);
            vst1q_f64(state.g_m.as_mut_ptr(), g_m_vec);
        }

        state
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    #[cfg(feature = "f32")]
    fn koren_simd_2(v_p: [Sample; 2], v_g: [Sample; 2]) -> SimdState<2> {
        let v_p = v_p.map(|val| val.max(1e-6));
        let v_p_vec = unsafe { vld1_f32(v_p.as_ptr()) };
        let v_g_vec = unsafe { vld1_f32(v_g.as_ptr()) };

        let mut state = SimdState {
            ig: [0.0; 2],
            ip: [0.0; 2],
            g_grid: [0.0; 2],
            g_plate: [0.0; 2],
            g_m: [0.0; 2],
        };

        // let guard = unsafe { vdupq_n_f64(1e-6) };
        // let v_p_safe = unsafe { vmaxnmq_f64(v_p_vec, guard) };
        let kvb = unsafe { vdup_n_f32(KVB) };
        let e1_den_sqrt = unsafe {
            let v1 = vfma_f32(kvb, v_p_vec, v_p_vec);
            vsqrt_f32(v1)
        };
        let e1_den = unsafe { vdiv_f32(v_g_vec, e1_den_sqrt) };
        let mu_recip = unsafe { vdup_n_f32(MU_RECIP) };
        let kp = unsafe { vdup_n_f32(KP) };
        let e1_exp_arg = unsafe {
            let sum = vadd_f32(mu_recip, e1_den);
            vmul_f32(kp, sum)
        };

        let e1_exp_arg = unsafe { core::mem::transmute::<_, [Sample; 2]>(e1_exp_arg) };
        let softplus = e1_exp_arg.map(|val| {
            if val < EXP_LIMIT { val.exp().ln_1p() } else { val }
        });

        let softplus = unsafe { vld1_f32(softplus.as_ptr()) };

        let e1 = unsafe {
            let zero = vdup_n_f32(0.0);
            let mul = vmul_f32(vdiv_f32(v_p_vec, kp), softplus);
            let mask = vcgt_f32(mul, zero);
            vbsl_f32(mask, mul, zero)
        };

        let e1 = unsafe { core::mem::transmute::<_, [Sample; 2]>(e1) };
        state.ip.iter_mut().zip(&e1).for_each(|(ip, e1_val)| {
            *ip = (EX * e1_val.ln()).exp() / KG1;
        });

        let e1_den_sqrt = unsafe { core::mem::transmute::<_, [Sample; 2]>(e1_den_sqrt) };
        let v_p_safe = unsafe { core::mem::transmute::<_, [Sample; 2]>(v_p_vec) };

        let mut g_plate_arr = [1e-12; 2];
        let mut g_m_arr = [1e-12; 2];

        for i in 0..4 {
            if state.ip[i] > 1e-12 {
                let exp_val = e1_exp_arg[i].exp();
                let log_val = exp_val.ln_1p();
                let common_term1 = exp_val / (1.0 + exp_val);

                let pow3 = e1_den_sqrt[i] * e1_den_sqrt[i] * e1_den_sqrt[i];
                let de1_dvp = KP.recip() * log_val - (v_p_safe[i] * v_g[i] * common_term1) / pow3;
                let de1_dvg = (v_p_safe[i] / e1_den_sqrt[i]) * common_term1;
                let common_term2 = EX * ((1.0 - EX) * e1[i].ln()).exp() / KG1;

                g_plate_arr[i] = common_term2 * de1_dvp;
                g_m_arr[i] = common_term2 * de1_dvg;
            }
        }

        let (ig_vec, g_grid_vec) = unsafe {
            let threshold = vdup_n_f32(0.6);
            let rgi_recip = vdup_n_f32(1.0 / RGI);
            let min_val = vdup_n_f32(1e-12);
            let zero = vdup_n_f32(0.0);

            let mask = vcgt_f32(v_g_vec, threshold);

            let ig = vbsl_f32(mask, vmul_f32(vsub_f32(v_g_vec, threshold), rgi_recip), zero);
            let gg = vbsl_f32(mask, rgi_recip, min_val);

            (ig, gg)
        };

        let (g_plate_vec, g_m_vec) = unsafe {
            let min_val = vdup_n_f32(1e-12);

            let gp = vld1_f32(g_plate_arr.as_ptr());
            let gm = vld1_f32(g_m_arr.as_ptr());

            (vmaxnm_f32(gp, min_val), vmaxnm_f32(gm, min_val))
        };

        unsafe {
            vst1_f32(state.ig.as_mut_ptr(), ig_vec);
            vst1_f32(state.g_grid.as_mut_ptr(), g_grid_vec);
            vst1_f32(state.g_plate.as_mut_ptr(), g_plate_vec);
            vst1_f32(state.g_m.as_mut_ptr(), g_m_vec);
        }

        state
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    #[cfg(not(feature = "f32"))]
    pub fn koren_simd_4(v_p: [Sample; 4], v_g: [Sample; 4]) -> SimdState<4> {
        let v_p = v_p.map(|val| val.max(1e-6));
        let v_p_vec = unsafe { vld1q_f64_x2(v_p.as_ptr()) };
        let v_g_vec = unsafe { vld1q_f64_x2(v_g.as_ptr()) };

        let mut state = SimdState {
            ig: [0f64; 4],
            ip: [0f64; 4],
            g_grid: [0f64; 4],
            g_plate: [0f64; 4],
            g_m: [0f64; 4],
        };

        let kvb = unsafe { vdupq_n_f64(KVB) };
        let e1_den_sqrt = unsafe {
            let v1 = vfmaq_f64(kvb, v_p_vec.0, v_p_vec.0);
            let v2 = vfmaq_f64(kvb, v_p_vec.1, v_p_vec.1);
            float64x2x2_t(vsqrtq_f64(v1), vsqrtq_f64(v2))
        };
        let e1_den = unsafe {
            float64x2x2_t(
                vdivq_f64(v_g_vec.0, e1_den_sqrt.0),
                vdivq_f64(v_g_vec.1, e1_den_sqrt.1)
            )
        };
        let mu_recip = unsafe { vdupq_n_f64(MU_RECIP) };
        let kp = unsafe { vdupq_n_f64(KP) };
        let e1_exp_arg = unsafe {
            let sum1 = vaddq_f64(mu_recip, e1_den.0);
            let sum2 = vaddq_f64(mu_recip, e1_den.1);
            float64x2x2_t(vmulq_f64(kp, sum1), vmulq_f64(kp, sum2))
        };

        let e1_exp_arg = unsafe { core::mem::transmute::<_, [Sample; 4]>(e1_exp_arg) };
        let softplus = e1_exp_arg.map(|val| {
            if val < EXP_LIMIT { val.exp().ln_1p() } else { val }
        });

        let softplus = unsafe {
            float64x2x2_t(
                vld1q_f64(softplus.as_ptr()),
                vld1q_f64(softplus.as_ptr().add(2)),
            )
        };

        let e1 = unsafe {
            let mul1 = vmulq_f64(vdivq_f64(v_p_vec.0, kp), softplus.0);
            let mul2 = vmulq_f64(vdivq_f64(v_p_vec.1, kp), softplus.1);
            let zero = vdupq_n_f64(0.0);
            let mask1 = vcgtq_f64(mul1, zero);
            let mask2 = vcgtq_f64(mul2, zero);
            float64x2x2_t(
                vbslq_f64(mask1, mul1, zero),
                vbslq_f64(mask2, mul2, zero),
            )
        };

        let e1 = unsafe { core::mem::transmute::<_, [Sample; 4]>(e1) };
        state.ip.iter_mut().zip(&e1).for_each(|(ip, e1_val)| {
            *ip = (EX * e1_val.ln()).exp() / KG1;
        });

        let e1_den_sqrt = unsafe { core::mem::transmute::<_, [Sample; 4]>(e1_den_sqrt) };
        let v_p_vec = unsafe { core::mem::transmute::<_, [Sample; 4]>(v_p_vec) };

        let mut g_plate_arr = [1e-12f64; 4];
        let mut g_m_arr = [1e-12f64; 4];

        for i in 0..4 {
            if state.ip[i] > 1e-12 {
                let exp_val = e1_exp_arg[i].exp();
                let log_val = exp_val.ln_1p();
                let common_term1 = exp_val / (1.0 + exp_val);

                let pow3 = e1_den_sqrt[i] * e1_den_sqrt[i] * e1_den_sqrt[i];
                let de1_dvp = KP.recip() * log_val - (v_p_vec[i] * v_g[i] * common_term1) / pow3;
                let de1_dvg = (v_p_vec[i] / e1_den_sqrt[i]) * common_term1;
                let common_term2 = EX * ((1.0 - EX) * e1[i].ln()).exp() / KG1;

                g_plate_arr[i] = common_term2 * de1_dvp;
                g_m_arr[i] = common_term2 * de1_dvg;
            }
        }

        let (ig_vec, g_grid_vec) = unsafe {
            let threshold = vdupq_n_f64(0.6);
            let rgi_recip = vdupq_n_f64(1.0 / RGI);
            let min_val = vdupq_n_f64(1e-12);
            let zero = vdupq_n_f64(0.0);

            let mask0 = vcgtq_f64(v_g_vec.0, threshold);
            let mask1 = vcgtq_f64(v_g_vec.1, threshold);

            let ig0 = vbslq_f64(mask0, vmulq_f64(vsubq_f64(v_g_vec.0, threshold), rgi_recip), zero);
            let ig1 = vbslq_f64(mask1, vmulq_f64(vsubq_f64(v_g_vec.1, threshold), rgi_recip), zero);

            let gg0 = vbslq_f64(mask0, rgi_recip, min_val);
            let gg1 = vbslq_f64(mask1, rgi_recip, min_val);

            (float64x2x2_t(ig0, ig1), float64x2x2_t(gg0, gg1))
        };

        let (g_plate_vec, g_m_vec) = unsafe {
            let min_val = vdupq_n_f64(1e-12);

            let gp = float64x2x2_t(
                vld1q_f64(g_plate_arr.as_ptr()),
                vld1q_f64(g_plate_arr.as_ptr().add(2)),
            );
            let gm = float64x2x2_t(
                vld1q_f64(g_m_arr.as_ptr()),
                vld1q_f64(g_m_arr.as_ptr().add(2)),
            );

            (
                float64x2x2_t(vmaxnmq_f64(gp.0, min_val), vmaxnmq_f64(gp.1, min_val)),
                float64x2x2_t(vmaxnmq_f64(gm.0, min_val), vmaxnmq_f64(gm.1, min_val)),
            )
        };

        unsafe {
            vst1q_f64(state.ig.as_mut_ptr(), ig_vec.0);
            vst1q_f64(state.ig.as_mut_ptr().add(2), ig_vec.1);

            vst1q_f64(state.g_grid.as_mut_ptr(), g_grid_vec.0);
            vst1q_f64(state.g_grid.as_mut_ptr().add(2), g_grid_vec.1);

            vst1q_f64(state.g_plate.as_mut_ptr(), g_plate_vec.0);
            vst1q_f64(state.g_plate.as_mut_ptr().add(2), g_plate_vec.1);

            vst1q_f64(state.g_m.as_mut_ptr(), g_m_vec.0);
            vst1q_f64(state.g_m.as_mut_ptr().add(2), g_m_vec.1);
        }

        state
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    #[cfg(feature = "f32")]
    pub fn koren_simd_4(v_p: [Sample; 4], v_g: [Sample; 4]) -> SimdState<4> {
        let v_p = v_p.map(|val| val.max(1e-6));
        let v_p_vec = unsafe { vld1q_f32(v_p.as_ptr()) };
        let v_g_vec = unsafe { vld1q_f32(v_g.as_ptr()) };

        let mut state = SimdState {
            ig: [0.0; 4],
            ip: [0.0; 4],
            g_grid: [0.0; 4],
            g_plate: [0.0; 4],
            g_m: [0.0; 4],
        };

        let kvb = unsafe { vdupq_n_f32(KVB) };
        let e1_den_sqrt = unsafe {
            let v1 = vfmaq_f32(kvb, v_p_vec, v_p_vec);
            vsqrtq_f32(v1)
        };
        let e1_den = unsafe { vdivq_f32(v_g_vec, e1_den_sqrt) };
        let mu_recip = unsafe { vdupq_n_f32(MU_RECIP) };
        let kp = unsafe { vdupq_n_f32(KP) };
        let e1_exp_arg = unsafe {
            let sum = vaddq_f32(mu_recip, e1_den);
            vmulq_f32(kp, sum)
        };

        let e1_exp_arg = unsafe { core::mem::transmute::<_, [Sample; 4]>(e1_exp_arg) };
        let softplus = e1_exp_arg.map(|val| {
            if val < EXP_LIMIT { val.exp().ln_1p() } else { val }
        });

        let softplus = unsafe { vld1q_f32(softplus.as_ptr()) };

        let e1 = unsafe {
            let mul = vmulq_f32(vdivq_f32(v_p_vec, kp), softplus);
            let zero = vdupq_n_f32(0.0);
            let mask = vcgtq_f32(mul, zero);
            vbslq_f32(mask, mul, zero)
        };

        let e1 = unsafe { core::mem::transmute::<_, [Sample; 4]>(e1) };
        state.ip.iter_mut().zip(&e1).for_each(|(ip, e1_val)| {
            *ip = (EX * e1_val.ln()).exp() / KG1;
        });

        let e1_den_sqrt = unsafe { core::mem::transmute::<_, [Sample; 4]>(e1_den_sqrt) };
        let v_p_vec = unsafe { core::mem::transmute::<_, [Sample; 4]>(v_p_vec) };

        let mut g_plate_arr = [1e-12; 4];
        let mut g_m_arr = [1e-12; 4];

        for i in 0..4 {
            if state.ip[i] > 1e-12 {
                let exp_val = e1_exp_arg[i].exp();
                let log_val = exp_val.ln_1p();
                let common_term1 = exp_val / (1.0 + exp_val);

                let pow3 = e1_den_sqrt[i] * e1_den_sqrt[i] * e1_den_sqrt[i];
                let de1_dvp = KP.recip() * log_val - (v_p_vec[i] * v_g[i] * common_term1) / pow3;
                let de1_dvg = (v_p_vec[i] / e1_den_sqrt[i]) * common_term1;
                let common_term2 = EX * ((1.0 - EX) * e1[i].ln()).exp() / KG1;

                g_plate_arr[i] = common_term2 * de1_dvp;
                g_m_arr[i] = common_term2 * de1_dvg;
            }
        }

        let (ig_vec, g_grid_vec) = unsafe {
            let threshold = vdupq_n_f32(0.6);
            let rgi_recip = vdupq_n_f32(1.0 / RGI);
            let min_val = vdupq_n_f32(1e-12);
            let zero = vdupq_n_f32(0.0);

            let mask = vcgtq_f32(v_g_vec, threshold);

            let ig = vbslq_f32(mask, vmulq_f32(vsubq_f32(v_g_vec, threshold), rgi_recip), zero);
            let gg = vbslq_f32(mask, rgi_recip, min_val);

            (ig, gg)
        };

        let (g_plate_vec, g_m_vec) = unsafe {
            let min_val = vdupq_n_f32(1e-12);

            let gp = vld1q_f32(g_plate_arr.as_ptr());
            let gm = vld1q_f32(g_m_arr.as_ptr());

            (vmaxnmq_f32(gp, min_val), vmaxnmq_f32(gm, min_val))
        };

        unsafe {
            vst1q_f32(state.ig.as_mut_ptr(), ig_vec);
            vst1q_f32(state.g_grid.as_mut_ptr(), g_grid_vec);
            vst1q_f32(state.g_plate.as_mut_ptr(), g_plate_vec);
            vst1q_f32(state.g_m.as_mut_ptr(), g_m_vec);
        }

        state
    }
}

// ==========================================================================
// Newton-Raphson method
// ==========================================================================

impl Triode {
    #[inline(always)]
    fn newton_raphson(&self, _v_p: Sample, _v_g: Sample) -> State {
        todo!()
    }
}
