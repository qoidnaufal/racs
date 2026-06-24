#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;

// ==========================================================================
// TriodeModel
// ==========================================================================

#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum TriodeModel {
    #[default]
    Rsd1 = 0,
    Rsd2 = 1,
    Ehx = 2,
}

impl From<u8> for TriodeModel {
    fn from(value: u8) -> Self {
        match value {
            1 => Self::Rsd2,
            2 => Self::Ehx,
            _ => Self::Rsd1,
        }
    }
}

impl From<f32> for TriodeModel {
    fn from(value: f32) -> Self {
        match value {
            1.0 => Self::Rsd2,
            2.0 => Self::Ehx,
            _ => Self::Rsd1,
        }
    }
}

impl From<TriodeModel> for f32 {
    fn from(value: TriodeModel) -> Self {
        value as u32 as f32
    }
}

impl core::fmt::Display for TriodeModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let txt = match self {
            TriodeModel::Rsd1 => "RSD new",
            TriodeModel::Rsd2 => "RSD old",
            TriodeModel::Ehx => "EHX",
        };
        write!(f, "{txt}")
    }
}

impl TriodeModel {
    pub const fn params<'a>(self) -> &'a Params {
        match self {
            Self::Rsd1 => &RSD1,
            Self::Rsd2 => &RSD2,
            Self::Ehx => &EHX,
        }
    }

    pub fn calc(self, v_p: f64, v_g: f64) -> TriodeOutput {
        match self {
            Self::Rsd1 => RSD1.calc(v_p, v_g),
            Self::Rsd2 => RSD2.calc(v_p, v_g),
            Self::Ehx => EHX.calc(v_p, v_g),
        }
    }
}

// ==========================================================================
// Params
// ==========================================================================

/// grid-cathode parasitic capacitances
pub const CGK: f64 = 2.3e-12;
/// plate-grid parasitic capacitances
pub const CAG: f64 = 2.4e-12;
/// plate-cathode parasitic capacitances
pub const CAK: f64 = 0.9e-12;

pub struct Params {
    /// cathode perveance
    g: f64,
    /// amplification factor
    mu: f64,
    /// cathode exponent (γ)
    y: f64,
    /// cathode adaptation factor
    c: f64,
    /// grid perveance
    gg: f64,
    /// grid exponent (ξ)
    e: f64,
    /// grid adaptation factor
    cg: f64,
    /// grid offset current
    ig0: f64,
}

/// Sovtek 12AX7 (RSD-1)
pub const RSD1: Params = Params {
    g: 2.242e-3,
    mu: 103.2,
    y: 1.26,
    c: 3.4,
    gg: 6.177e-4,
    e: 1.314,
    cg: 9.901,
    ig0: 8.025e-8,
};

/// Sovtek 12AX7 (RSD-2)
pub const RSD2: Params = Params {
    g: 2.173e-3,
    mu: 100.2,
    y: 1.28,
    c: 3.19,
    gg: 5.911e-4,
    e: 1.358,
    cg: 11.76,
    ig0: 4.527e-8,
};

/// Electro-Harmonix 12AX7
pub const EHX: Params = Params {
    g: 1.371e-3,
    mu: 86.9,
    y: 1.349,
    c: 4.56,
    gg: 3.263e-4,
    e: 1.156,
    cg: 11.99,
    ig0: 3.917e-8,
};

// ==========================================================================
// Dempwolf-Zolzer's model
// ==========================================================================

pub struct TriodeOutput {
    /// Grid current
    pub ig: f64,
    /// Plate current
    pub ip: f64,
    /// Grid conductance (dIg / dVgk)
    pub g_grid: f64,
    /// Plate conductance (dIp / dVpk)
    pub g_plate: f64,
    /// Transconductance (dIp / dVgk)
    pub g_m: f64,
}

impl Params {
    fn calc(&self, v_p: f64, v_g: f64) -> TriodeOutput {
        let vk_eff_arg = self.c * (v_p / self.mu + v_g);
        let ln1p_exp_k = softplus(vk_eff_arg);
        let vk_eff = (ln1p_exp_k / self.c).powf(self.y);

        let vg_eff_arg = self.cg * v_g;
        let ln1p_exp_g = softplus(vg_eff_arg);
        let vg_eff = (ln1p_exp_g / self.cg).powf(self.e);

        let ik = self.g * vk_eff;
        let ig = self.gg * vg_eff + self.ig0;
        let ip = ik - ig;

        let sigma_k = sigmoid(vk_eff_arg);
        let sigma_g = sigmoid(vg_eff_arg);

        let dik_dvk = self.g * self.y * self.c * (vk_eff / ln1p_exp_k) * sigma_k;
        let dig_dvg = self.gg * self.e * self.cg * (vg_eff / ln1p_exp_g) * sigma_g;

        let g_plate = (dik_dvk / self.mu).max(1e-12);
        let g_grid = dig_dvg.max(1e-12);
        let g_m = dik_dvk - dig_dvg;

        TriodeOutput { ig, ip, g_grid, g_plate, g_m }
    }
}

// ==========================================================================
// Calc
// ==========================================================================

pub struct TriodeSimdOutput<const N: usize> {
    pub ig: [f64; N],
    pub ip: [f64; N],
    /// Grid conductance (dIg / dVgk)
    pub g_grid: [f64; N],
    /// Plate conductance (dIp / dVpk)
    pub g_plate: [f64; N],
    /// Transconductance (dIp / dVgk)
    pub g_m: [f64; N],
}

impl TriodeSimdOutput<2> {
    #[cfg(target_feature = "neon")]
    pub fn calc_simd_2(
        model1: TriodeModel,
        model2: TriodeModel,
        v_p: [f64; 2],
        v_g: [f64; 2]
    ) -> Self {
        let param1 = model1.params();
        let param2 = model2.params();

        calc_simd_2_inner(param1, param2, v_p, v_g)
    }
}

#[inline(always)]
#[cfg(target_feature = "neon")]
fn calc_simd_2_inner(
    param1: &Params,
    param2: &Params,
    v_p: [f64; 2],
    v_g: [f64; 2],
) -> TriodeSimdOutput<2> {
    let c_arr = [param1.c, param2.c];
    let cg_arr = [param1.cg, param2.cg];

    unsafe {
        let mu_recip_vec = vld1q_f64([1.0 / param1.mu, 1.0 / param2.mu].as_ptr());
        let g_vec = vld1q_f64([param1.g, param2.g].as_ptr());
        let y_vec = vld1q_f64([param1.y, param2.y].as_ptr());
        let c_vec = vld1q_f64(c_arr.as_ptr());
        let gg_vec = vld1q_f64([param1.gg, param2.gg].as_ptr());
        let e_vec = vld1q_f64([param1.e, param2.e].as_ptr());
        let cg_vec = vld1q_f64(cg_arr.as_ptr());
        let ig0_vec = vld1q_f64([param1.ig0, param2.ig0].as_ptr());

        let v_p_vec = vld1q_f64(v_p.as_ptr());
        let v_g_vec = vld1q_f64(v_g.as_ptr());

        let vp_mu = vmulq_f64(v_p_vec, mu_recip_vec);
        let vk_eff_arg = vmulq_f64(c_vec, vaddq_f64(vp_mu, v_g_vec));
        let vg_eff_arg = vmulq_f64(cg_vec, v_g_vec);

        let ln1p_k = softplus_simd2(vk_eff_arg);
        let ln1p_g = softplus_simd2(vg_eff_arg);
        let sig_k = sigmoid_simd2(vk_eff_arg);
        let sig_g = sigmoid_simd2(vg_eff_arg);

        let vk_eff_0 = vdivq_f64(ln1p_k, c_vec);
        let vg_eff_0 = vdivq_f64(ln1p_g, cg_vec);

        let vk_eff_arr = core::mem::transmute::<_, [f64; 2]>(vk_eff_0);
        let vg_eff_arr = core::mem::transmute::<_, [f64; 2]>(vg_eff_0);

        let vk_eff = [
            (vk_eff_arr[0]).powf(param1.y),
            (vk_eff_arr[1]).powf(param2.y)
        ];
        let vg_eff = [
            (vg_eff_arr[0]).powf(param1.e),
            (vg_eff_arr[1]).powf(param2.e)
        ];

        let vk_eff_vec = vld1q_f64(vk_eff.as_ptr());
        let vg_eff_vec = vld1q_f64(vg_eff.as_ptr());

        let ik_vec = vmulq_f64(g_vec, vk_eff_vec);
        let ig_vec = vfmaq_f64(ig0_vec, gg_vec, vg_eff_vec);
        let ip_vec = vsubq_f64(ik_vec, ig_vec);

        let gyc = vmulq_f64(vmulq_f64(g_vec, y_vec), c_vec);
        let dik_vec = vmulq_f64(
            vmulq_f64(gyc, vdivq_f64(vk_eff_vec, ln1p_k)),
            sig_k
        );

        let ggecg = vmulq_f64(vmulq_f64(gg_vec, e_vec), cg_vec);

        let dig_vec = vmulq_f64(
            vmulq_f64(ggecg, vdivq_f64(vg_eff_vec, ln1p_g)),
            sig_g
        );
        let g_plate_vec = vmulq_f64(dik_vec, mu_recip_vec);

        let guard = vdupq_n_f64(1e-12);
        let dig_vec = vmaxq_f64(dig_vec, guard);
        let g_plate_vec = vmaxq_f64(g_plate_vec, guard);
        let g_m_vec = vsubq_f64(dik_vec, dig_vec);

        TriodeSimdOutput {
            ig: core::mem::transmute(ig_vec),
            ip: core::mem::transmute(ip_vec),
            g_grid: core::mem::transmute(dig_vec),
            g_plate: core::mem::transmute(g_plate_vec),
            g_m: core::mem::transmute(g_m_vec),
        }
    }
}

impl TriodeSimdOutput<4> {
    #[cfg(target_feature = "neon")]
    pub fn calc_simd_4(
        model1: TriodeModel,
        model2: TriodeModel,
        model3: TriodeModel,
        model4: TriodeModel,
        v_p: [f64; 4],
        v_g: [f64; 4]
    ) -> Self {
        let param1 = model1.params();
        let param2 = model2.params();
        let param3 = model3.params();
        let param4 = model4.params();

        calc_simd_4_inner(param1, param2, param3, param4, v_p, v_g)
    }
}

#[inline(always)]
#[cfg(target_feature = "neon")]
fn calc_simd_4_inner(
    param1: &Params, param2: &Params,
    param3: &Params, param4: &Params,
    v_p: [f64; 4], v_g: [f64; 4]
) -> TriodeSimdOutput<4> {
    let c_arr = [param1.c, param2.c, param3.c, param4.c];
    let cg_arr = [param1.cg, param2.cg, param3.cg, param4.cg];

    unsafe {
        let mu_recip_vec = vld1q_f64_x2([
            1.0 / param1.mu, 1.0 / param2.mu,
            1.0 / param3.mu, 1.0 / param4.mu,
        ].as_ptr());
        let g_vec = vld1q_f64_x2([param1.g, param2.g, param3.g, param4.g].as_ptr());
        let y_vec = vld1q_f64_x2([param1.y, param2.y, param3.y, param4.y].as_ptr());
        let c_vec = vld1q_f64_x2(c_arr.as_ptr());
        let gg_vec = vld1q_f64_x2([param1.gg, param2.gg, param3.gg, param4.gg].as_ptr());
        let e_vec = vld1q_f64_x2([param1.e, param2.e, param3.e, param4.e].as_ptr());
        let cg_vec = vld1q_f64_x2(cg_arr.as_ptr());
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

        let ln1p_k = float64x2x2_t(
            softplus_simd2(vk_eff_arg.0),
            softplus_simd2(vk_eff_arg.1),
        );
        let ln1p_g = float64x2x2_t(
            softplus_simd2(vg_eff_arg.0),
            softplus_simd2(vg_eff_arg.1),
        );
        let sig_k = float64x2x2_t(
            sigmoid_simd2(vk_eff_arg.0),
            sigmoid_simd2(vk_eff_arg.0),
        );
        let sig_g = float64x2x2_t(
            sigmoid_simd2(vg_eff_arg.0),
            sigmoid_simd2(vg_eff_arg.1),
        );

        let vk_eff_0 = float64x2x2_t(
            vdivq_f64(ln1p_k.0, c_vec.0),
            vdivq_f64(ln1p_k.1, c_vec.1),
        );
        let vg_eff_0 = float64x2x2_t(
            vdivq_f64(ln1p_g.0, cg_vec.0),
            vdivq_f64(ln1p_g.1, cg_vec.1),
        );

        let vk_eff_arr = core::mem::transmute::<_, [f64; 4]>(vk_eff_0);
        let vg_eff_arr = core::mem::transmute::<_, [f64; 4]>(vg_eff_0);

        let vk_eff = [
            (vk_eff_arr[0]).powf(param1.y),
            (vk_eff_arr[1]).powf(param2.y),
            (vk_eff_arr[2]).powf(param3.y),
            (vk_eff_arr[3]).powf(param4.y),
        ];
        let vg_eff = [
            (vg_eff_arr[0]).powf(param1.e),
            (vg_eff_arr[1]).powf(param2.e),
            (vg_eff_arr[2]).powf(param3.e),
            (vg_eff_arr[3]).powf(param4.e),
        ];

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
            vmulq_f64(gyc.0, vdivq_f64(vk_eff_vec.0, ln1p_k.0)),
            vmulq_f64(gyc.1, vdivq_f64(vk_eff_vec.1, ln1p_k.1)),
        );
        let dik_vec = float64x2x2_t(
            vmulq_f64(dik_inner.0, sig_k.0),
            vmulq_f64(dik_inner.1, sig_k.1),
        );

        let ggecg = float64x2x2_t(
            vmulq_f64(vmulq_f64(gg_vec.0, e_vec.0), cg_vec.0),
            vmulq_f64(vmulq_f64(gg_vec.1, e_vec.1), cg_vec.1),
        );
        let dig_inner = float64x2x2_t(
            vmulq_f64(ggecg.0, vdivq_f64(vg_eff_vec.0, ln1p_g.0)),
            vmulq_f64(ggecg.1, vdivq_f64(vg_eff_vec.1, ln1p_g.1)),
        );

        let guard = vdupq_n_f64(1e-12);
        let dig_vec = float64x2x2_t(
            vmaxq_f64(vmulq_f64(dig_inner.0, sig_g.0), guard),
            vmaxq_f64(vmulq_f64(dig_inner.1, sig_g.1), guard),
        );
        let g_plate_vec = float64x2x2_t(
            vmaxq_f64(vmulq_f64(dik_vec.0, mu_recip_vec.0), guard),
            vmaxq_f64(vmulq_f64(dik_vec.1, mu_recip_vec.1), guard),
        );
        let g_m_vec = float64x2x2_t(
            vsubq_f64(dik_vec.0, dig_vec.0),
            vsubq_f64(dik_vec.0, dig_vec.1),
        );

        TriodeSimdOutput {
            ig: core::mem::transmute(ig_vec),
            ip: core::mem::transmute(ip_vec),
            g_grid: core::mem::transmute(dig_vec),
            g_plate: core::mem::transmute(g_plate_vec),
            g_m: core::mem::transmute(g_m_vec),
        }
    }
}

const EXP_LIMIT: f64 = 80.0;

fn softplus(x: f64) -> f64 {
    if x > EXP_LIMIT {
        x
    } else if x < -EXP_LIMIT {
        1e-12
    } else {
        x.exp().ln_1p()
    }
}

fn sigmoid(x: f64) -> f64 {
    if x > EXP_LIMIT {
        1.0
    } else if x < -EXP_LIMIT {
        1e-12
    } else {
        let e = x.exp();
        e / (1.0 + e)
    }
}

#[inline]
#[cfg(target_feature = "neon")]
fn softplus_simd2(x: float64x2_t) -> float64x2_t {
    unsafe {
        let exp_limit = vdupq_n_f64(EXP_LIMIT);
        let neg_exp_limit = vdupq_n_f64(-EXP_LIMIT);
        let floor = vdupq_n_f64(1e-12);

        let mask_gt = vcgtq_f64(x, exp_limit);
        let mask_lt = vcltq_f64(x, neg_exp_limit);

        let x_arr: [f64; 2] = core::mem::transmute(x);
        let inner_softplus = [x_arr[0].exp().ln_1p(), x_arr[1].exp().ln_1p()];
        let inner_softplus_vec = vld1q_f64(inner_softplus.as_ptr());
        let lower_select = vbslq_f64(mask_lt, floor, inner_softplus_vec);
        vbslq_f64(mask_gt, x, lower_select)
    }
}

#[inline]
#[cfg(target_feature = "neon")]
fn sigmoid_simd2(x: float64x2_t) -> float64x2_t {
    unsafe {
        let exp_limit = vdupq_n_f64(EXP_LIMIT);
        let neg_exp_limit = vdupq_n_f64(-EXP_LIMIT);
        let ceil = vdupq_n_f64(1.0);
        let floor = vdupq_n_f64(1e-12);

        let mask_gt = vcgtq_f64(x, exp_limit);
        let mask_lt = vcltq_f64(x, neg_exp_limit);

        let x_arr: [f64; 2] = core::mem::transmute(x);
        let inner_sigmoid = [
            { let e = x_arr[0].exp(); e / (1.0 + e) },
            { let e = x_arr[1].exp(); e / (1.0 + e) }
        ];
        let inner_sigmoid_vec = vld1q_f64(inner_sigmoid.as_ptr());
        let lower_select = vbslq_f64(mask_lt, floor, inner_sigmoid_vec);
        vbslq_f64(mask_gt, ceil, lower_select)
    }
}
