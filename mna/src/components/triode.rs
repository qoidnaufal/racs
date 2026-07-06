#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;

const EXP_LIMIT: f64 = 80.0;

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

    pub fn calc(self, v_g: f64, v_p: f64) -> TriodeOutput {
        match self {
            Self::Rsd1 => RSD1.calc(v_g, v_p),
            Self::Rsd2 => RSD2.calc(v_g, v_p),
            Self::Ehx => EHX.calc(v_g, v_p),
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
    pub ig_eq: f64,
    /// Plate current
    pub ip_eq: f64,
    /// Grid conductance (dIg / dVgk)
    pub g_grid: f64,
    /// Plate conductance (dIp / dVpk)
    pub g_plate: f64,
    /// Transconductance (dIp / dVgk)
    pub g_m: f64,
}

impl Params {
    #[inline]
    fn calc(&self, v_g: f64, v_p: f64) -> TriodeOutput {
        let vk_eff_arg = self.c * (v_p / self.mu + v_g);
        let vg_eff_arg = self.cg * v_g;

        let (ln1p_exp_k, sigma_k) = math::softplus_sigmoid(vk_eff_arg, EXP_LIMIT);
        let (ln1p_exp_g, sigma_g) = math::softplus_sigmoid(vg_eff_arg, EXP_LIMIT);

        let vk_eff = (ln1p_exp_k / self.c).powf(self.y);
        let vg_eff = (ln1p_exp_g / self.cg).powf(self.e);

        let ik = self.g * vk_eff;
        let ig = self.gg * vg_eff + self.ig0;
        let ip = ik - ig;

        let dik_dvk = self.g * self.y * self.c * (vk_eff / ln1p_exp_k) * sigma_k;
        let dig_dvg = self.gg * self.e * self.cg * (vg_eff / ln1p_exp_g) * sigma_g;

        let g_plate = (dik_dvk / self.mu).max(1e-12);
        let g_grid = dig_dvg.max(1e-12);
        let g_m = dik_dvk - dig_dvg;

        let ig_eq = dig_dvg.mul_add(v_g, ig);
        let ip_eq = g_plate.mul_add(v_p, ip) - g_m * v_g;

        TriodeOutput { ig_eq, ip_eq, g_grid, g_plate, g_m }
    }
}

// ==========================================================================
// Simd Params
// ==========================================================================

pub struct TriodeParams<const N: usize> {
    /// cathode perveance
    g: [f64; N],
    /// amplification factor
    mu: [f64; N],
    /// cathode exponent (γ)
    y: [f64; N],
    /// cathode adaptation factor
    c: [f64; N],
    /// grid perveance
    gg: [f64; N],
    /// grid exponent (ξ)
    e: [f64; N],
    /// grid adaptation factor
    cg: [f64; N],
    /// grid offset current
    ig0: [f64; N],
}

#[cfg(target_feature = "neon")]
struct NeonParamsx2 {
    g: float64x2_t,
    mu: float64x2_t,
    y: float64x2_t,
    c: float64x2_t,
    gg: float64x2_t,
    e: float64x2_t,
    cg: float64x2_t,
    ig0: float64x2_t,
}

#[cfg(target_feature = "neon")]
struct NeonParamsx4 {
    g: float64x2x2_t,
    mu: float64x2x2_t,
    y: float64x2x2_t,
    c: float64x2x2_t,
    gg: float64x2x2_t,
    e: float64x2x2_t,
    cg: float64x2x2_t,
    ig0: float64x2x2_t,
}

#[cfg(target_feature = "neon")]
struct NeonParamsx6 {
    g: float64x2x3_t,
    mu: float64x2x3_t,
    y: float64x2x3_t,
    c: float64x2x3_t,
    gg: float64x2x3_t,
    e: float64x2x3_t,
    cg: float64x2x3_t,
    ig0: float64x2x3_t,
}

impl<const N: usize> TriodeParams<N> {
    pub fn update(&mut self, model: TriodeModel, idx: usize) {
        debug_assert!(idx < N);
        let param = model.params();
        self.g[idx] = param.g;
        self.mu[idx] = param.mu;
        self.y[idx] = param.y;
        self.c[idx] = param.c;
        self.gg[idx] = param.gg;
        self.e[idx] = param.e;
        self.cg[idx] = param.cg;
        self.ig0[idx] = param.ig0;
    }
}

impl TriodeParams<2> {
    pub const fn new_x2(model1: TriodeModel, model2: TriodeModel) -> Self {
        let param1 = model1.params();
        let param2 = model2.params();

        Self {
            g: [param1.g, param2.g],
            mu: [param1.mu, param2.mu],
            y: [param1.y, param2.y],
            c: [param1.c, param2.c],
            gg: [param1.gg, param2.gg],
            e: [param1.e, param2.e],
            cg: [param1.cg, param2.cg],
            ig0: [param1.ig0, param2.ig0],
        }
    }

    #[inline(always)]
    #[cfg(target_feature = "neon")]
    fn as_neon_params_x2(&self) -> NeonParamsx2 {
        unsafe {
            NeonParamsx2 {
                g: vld1q_f64(self.g.as_ptr()),
                mu: vld1q_f64(self.mu.as_ptr()),
                y: vld1q_f64(self.y.as_ptr()),
                c: vld1q_f64(self.c.as_ptr()),
                gg: vld1q_f64(self.gg.as_ptr()),
                e: vld1q_f64(self.e.as_ptr()),
                cg: vld1q_f64(self.cg.as_ptr()),
                ig0: vld1q_f64(self.ig0.as_ptr()),
            }
        }
    }
}

impl TriodeParams<4> {
    pub const fn new_x4(
        model1: TriodeModel,
        model2: TriodeModel,
        model3: TriodeModel,
        model4: TriodeModel,
    ) -> Self {
        let param1 = model1.params();
        let param2 = model2.params();
        let param3 = model3.params();
        let param4 = model4.params();

        Self {
            g: [param1.g, param2.g, param3.g, param4.g],
            mu: [param1.mu, param2.mu, param3.mu, param4.mu],
            y: [param1.y, param2.y, param3.y, param4.y],
            c: [param1.c, param2.c, param3.c, param4.c],
            gg: [param1.gg, param2.gg, param3.gg, param4.gg],
            e: [param1.e, param2.e, param3.e, param4.e],
            cg: [param1.cg, param2.cg, param3.cg, param4.cg],
            ig0: [param1.ig0, param2.ig0, param3.ig0, param4.ig0],
        }
    }

    #[inline]
    #[cfg(target_feature = "neon")]
    fn as_neon_params_x4(&self) -> NeonParamsx4 {
        unsafe {
            NeonParamsx4 {
                g: vld1q_f64_x2(self.g.as_ptr()),
                mu: vld1q_f64_x2(self.mu.as_ptr()),
                y: vld1q_f64_x2(self.y.as_ptr()),
                c: vld1q_f64_x2(self.c.as_ptr()),
                gg: vld1q_f64_x2(self.gg.as_ptr()),
                e: vld1q_f64_x2(self.e.as_ptr()),
                cg: vld1q_f64_x2(self.cg.as_ptr()),
                ig0: vld1q_f64_x2(self.ig0.as_ptr()),
            }
        }
    }
}

impl TriodeParams<6> {
    pub const fn new_x6(
        model1: TriodeModel,
        model2: TriodeModel,
        model3: TriodeModel,
        model4: TriodeModel,
        model5: TriodeModel,
        model6: TriodeModel,
    ) -> Self {
        let param1 = model1.params();
        let param2 = model2.params();
        let param3 = model3.params();
        let param4 = model4.params();
        let param5 = model5.params();
        let param6 = model6.params();

        Self {
            g: [param1.g, param2.g, param3.g, param4.g, param5.g, param6.g],
            mu: [param1.mu, param2.mu, param3.mu, param4.mu, param5.mu, param6.mu],
            y: [param1.y, param2.y, param3.y, param4.y, param5.y, param6.y],
            c: [param1.c, param2.c, param3.c, param4.c, param5.c, param6.c],
            gg: [param1.gg, param2.gg, param3.gg, param4.gg, param5.gg, param6.gg],
            e: [param1.e, param2.e, param3.e, param4.e, param5.e, param6.e],
            cg: [param1.cg, param2.cg, param3.cg, param4.cg, param5.cg, param6.cg],
            ig0: [param1.ig0, param2.ig0, param3.ig0, param4.ig0, param5.ig0, param6.ig0],
        }
    }

    #[inline]
    #[cfg(target_feature = "neon")]
    fn as_neon_params_x6(&self) -> NeonParamsx6 {
        unsafe {
            NeonParamsx6 {
                g: vld1q_f64_x3(self.g.as_ptr()),
                mu: vld1q_f64_x3(self.mu.as_ptr()),
                y: vld1q_f64_x3(self.y.as_ptr()),
                c: vld1q_f64_x3(self.c.as_ptr()),
                gg: vld1q_f64_x3(self.gg.as_ptr()),
                e: vld1q_f64_x3(self.e.as_ptr()),
                cg: vld1q_f64_x3(self.cg.as_ptr()),
                ig0: vld1q_f64_x3(self.ig0.as_ptr()),
            }
        }
    }
}

// ==========================================================================
// Simd Calc
// ==========================================================================

pub struct TriodeSimdOutput<const N: usize> {
    pub ig_eq: [f64; N],
    pub ip_eq: [f64; N],
    /// Grid conductance (dIg / dVgk)
    pub g_grid: [f64; N],
    /// Plate conductance (dIp / dVpk)
    pub g_plate: [f64; N],
    /// Transconductance (dIp / dVgk)
    pub g_m: [f64; N],
}

impl TriodeSimdOutput<2> {
    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn calc_simd_2(
        params: &TriodeParams<2>,
        v_g: [f64; 2],
        v_p: [f64; 2],
        v_k: [f64; 2],
    ) -> Self {
        unsafe {
            let v_g = vld1q_f64(v_g.as_ptr());
            let v_p = vld1q_f64(v_p.as_ptr());
            let v_k = vld1q_f64(v_k.as_ptr());
            calc_simd_2_inner(
                params.as_neon_params_x2(),
                vsubq_f64(v_g, v_k),
                vsubq_f64(v_p, v_k),
            )
        }
    }
}

#[inline(always)]
#[cfg(target_feature = "neon")]
fn calc_simd_2_inner(
    params: NeonParamsx2,
    v_gk: float64x2_t,
    v_pk: float64x2_t,
) -> TriodeSimdOutput<2> {
    unsafe {
        let guard = vdupq_n_f64(1e-12);

        let vp_mu = vdivq_f64(v_pk, params.mu);
        let vpk_eff_arg = vmulq_f64(params.c, vaddq_f64(vp_mu, v_gk));
        let vgk_eff_arg = vmulq_f64(params.cg, v_gk);

        let (ln1p_k, sig_k) = math::simd::simd_softplus_sigmoid_x2(vpk_eff_arg, guard, EXP_LIMIT);
        let (ln1p_g, sig_g) = math::simd::simd_softplus_sigmoid_x2(vgk_eff_arg, guard, EXP_LIMIT);

        let vk_eff = {
            let vk_eff = math::simd::transmute_f64x2(vdivq_f64(ln1p_k, params.c));
            let y = math::simd::transmute_f64x2(params.y);
            vld1q_f64([vk_eff[0].powf(y[0]), vk_eff[1].powf(y[1])].as_ptr())
        };

        let vg_eff = {
            let vg_eff = math::simd::transmute_f64x2(vdivq_f64(ln1p_g, params.cg));
            let e = math::simd::transmute_f64x2(params.e);
            vld1q_f64([vg_eff[0].powf(e[0]), vg_eff[1].powf(e[1])].as_ptr())
        };

        let ik = vmulq_f64(params.g, vk_eff);
        let ig = vfmaq_f64(params.ig0, params.gg, vg_eff);
        let ip = vsubq_f64(ik, ig);

        let gyc = vmulq_f64(vmulq_f64(params.g, params.y), params.c);
        let dik_dvk = vmulq_f64(vmulq_f64(gyc, vdivq_f64(vk_eff, ln1p_k)), sig_k);

        let ggecg = vmulq_f64(vmulq_f64(params.gg, params.e), params.cg);
        let dig_dvg_raw = vmulq_f64(vmulq_f64(ggecg, vdivq_f64(vg_eff, ln1p_g)), sig_g);
        let dig_dvg_clamped = vmaxq_f64(guard, dig_dvg_raw);
        let g_plate = vmaxq_f64(vdivq_f64(dik_dvk, params.mu), guard);
        let g_m = vsubq_f64(dik_dvk, dig_dvg_raw);

        let ig_eq = vfmsq_f64(ig, dig_dvg_clamped, v_gk);
        let ip_eq = vsubq_f64(vfmsq_f64(ip, g_plate, v_pk), vmulq_f64(g_m, v_gk));

        TriodeSimdOutput {
            ig_eq: math::simd::transmute_f64x2(ig_eq),
            ip_eq: math::simd::transmute_f64x2(ip_eq),
            g_grid: math::simd::transmute_f64x2(dig_dvg_clamped),
            g_plate: math::simd::transmute_f64x2(g_plate),
            g_m: math::simd::transmute_f64x2(g_m),
        }
    }
}

#[inline(always)]
fn array_powf<const N: usize>(a: [f64; N], b: [f64; N]) -> [f64; N] {
    core::array::from_fn(|i| a[i].powf(b[i]))
}

impl TriodeSimdOutput<4> {
    #[cfg(target_feature = "neon")]
    pub fn calc_simd_4(
        params: &TriodeParams<4>,
        v_g: [f64; 4],
        v_p: [f64; 4],
        v_k: [f64; 4],
    ) -> Self {
        unsafe {
            let v_g = vld1q_f64_x2(v_g.as_ptr());
            let v_p = vld1q_f64_x2(v_p.as_ptr());
            let v_k = vld1q_f64_x2(v_k.as_ptr());
            calc_simd_4_inner(
                params.as_neon_params_x4(),
                math::simd::vsubq_f64x4(v_g, v_k),
                math::simd::vsubq_f64x4(v_p, v_k),
            )
        }
    }
}

#[inline(always)]
#[cfg(target_feature = "neon")]
fn calc_simd_4_inner(
    params: NeonParamsx4,
    v_gk: float64x2x2_t,
    v_pk: float64x2x2_t,
) -> TriodeSimdOutput<4> {
    unsafe {
        let guard = vdupq_n_f64(1e-12);

        let vp_mu = math::simd::vdivq_f64x4(v_pk, params.mu);
        let vk_eff_arg = math::simd::vmulq_f64x4(params.c, math::simd::vaddq_f64x4(vp_mu, v_gk));
        let vg_eff_arg = math::simd::vmulq_f64x4(params.cg, v_gk);

        let (ln1p_k, sig_k) = math::simd::simd_softplus_sigmoid_x4(vk_eff_arg, guard, EXP_LIMIT);
        let (ln1p_g, sig_g) = math::simd::simd_softplus_sigmoid_x4(vg_eff_arg, guard, EXP_LIMIT);

        let vk_eff = {
            let vk_eff_0 = math::simd::vdivq_f64x4(ln1p_k, params.c);
            let vk_eff = math::simd::transmute_f64x4(vk_eff_0);
            let y = math::simd::transmute_f64x4(params.y);
            vld1q_f64_x2(array_powf::<4>(vk_eff, y).as_ptr())
        };

        let vg_eff = {
            let vg_eff_0 = math::simd::vdivq_f64x4(ln1p_g, params.cg);
            let vg_eff = math::simd::transmute_f64x4(vg_eff_0);
            let e = math::simd::transmute_f64x4(params.e);
            vld1q_f64_x2(array_powf::<4>(vg_eff, e).as_ptr())
        };

        let ik = math::simd::vmulq_f64x4(params.g, vk_eff);
        let ig = math::simd::vfmaq_f64x4(params.ig0, params.gg, vg_eff);
        let ip = math::simd::vsubq_f64x4(ik, ig);

        let gyc = math::simd::vmulq_f64x4(math::simd::vmulq_f64x4(params.g, params.y), params.c);
        let dik_dvk = math::simd::vmulq_f64x4(
            math::simd::vmulq_f64x4(gyc, math::simd::vdivq_f64x4(vk_eff, ln1p_k)),
            sig_k
        );

        let ggecg = math::simd::vmulq_f64x4(
            math::simd::vmulq_f64x4(params.gg, params.e),
            params.cg
        );
        let dig_dvg_raw =  math::simd::vmulq_f64x4(
            math::simd::vmulq_f64x4(ggecg, math::simd::vdivq_f64x4(vg_eff, ln1p_g)),
            sig_g
        );
        let dig_dvg_clamped = math::simd::vmaxq_f64x4x2(dig_dvg_raw, guard);
        let g_plate = math::simd::vmaxq_f64x4x2(math::simd::vdivq_f64x4(dik_dvk, params.mu), guard);
        let g_m = math::simd::vsubq_f64x4(dik_dvk, dig_dvg_raw);

        let ig_eq = math::simd::vfmsq_f64x4(ig, dig_dvg_clamped, v_gk);
        let ip_eq = math::simd::vsubq_f64x4(
            math::simd::vfmsq_f64x4(ip, g_plate, v_pk),
            math::simd::vmulq_f64x4(g_m, v_gk)
        );

        TriodeSimdOutput {
            ig_eq: math::simd::transmute_f64x4(ig_eq),
            ip_eq: math::simd::transmute_f64x4(ip_eq),
            g_grid: math::simd::transmute_f64x4(dig_dvg_clamped),
            g_plate: math::simd::transmute_f64x4(g_plate),
            g_m: math::simd::transmute_f64x4(g_m),
        }
    }
}

impl TriodeSimdOutput<6> {
    #[cfg(target_feature = "neon")]
    pub fn calc_simd_6(
        params: &TriodeParams<6>,
        v_g: [f64; 6],
        v_p: [f64; 6],
        v_k: [f64; 6],
    ) -> Self {
        unsafe {
            let v_g = vld1q_f64_x3(v_g.as_ptr());
            let v_p = vld1q_f64_x3(v_p.as_ptr());
            let v_k = vld1q_f64_x3(v_k.as_ptr());
            calc_simd_6_inner(
                params.as_neon_params_x6(),
                math::simd::vsubq_f64x6(v_g, v_k),
                math::simd::vsubq_f64x6(v_p, v_k),
            )
        }
    }
}

#[inline(always)]
#[cfg(target_feature = "neon")]
fn calc_simd_6_inner(
    params: NeonParamsx6,
    v_gk: float64x2x3_t,
    v_pk: float64x2x3_t,
) -> TriodeSimdOutput<6> {
    unsafe {
        let guard = vdupq_n_f64(1e-12);

        let vp_mu = math::simd::vdivq_f64x6(v_pk, params.mu);
        let vk_eff_arg = math::simd::vmulq_f64x6(params.c, math::simd::vaddq_f64x6(vp_mu, v_gk));
        let vg_eff_arg = math::simd::vmulq_f64x6(params.cg, v_gk);

        let (ln1p_k, sig_k) = math::simd::simd_softplus_sigmoid_x6(vk_eff_arg, guard, EXP_LIMIT);
        let (ln1p_g, sig_g) = math::simd::simd_softplus_sigmoid_x6(vg_eff_arg, guard, EXP_LIMIT);

        let vk_eff = {
            let vk_eff_0 = math::simd::vdivq_f64x6(ln1p_k, params.c);
            math::simd::simd_powf_x6(vk_eff_0, params.y)
            // let vk_eff = math::simd::transmute_f64x6(vk_eff_0);
            // let y = math::simd::transmute_f64x6(params.y);
            // vld1q_f64_x3(array_powf::<6>(vk_eff, y).as_ptr())
        };

        let vg_eff = {
            let vg_eff_0 = math::simd::vdivq_f64x6(ln1p_g, params.cg);
            math::simd::simd_powf_x6(vg_eff_0, params.e)
            // let vg_eff = math::simd::transmute_f64x6(vg_eff_0);
            // let e = math::simd::transmute_f64x6(params.e);
            // vld1q_f64_x3(array_powf::<6>(vg_eff, e).as_ptr())
        };

        let ik = math::simd::vmulq_f64x6(params.g, vk_eff);
        let ig = math::simd::vfmaq_f64x6(params.ig0, params.gg, vg_eff);
        let ip = math::simd::vsubq_f64x6(ik, ig);

        let gyc = math::simd::vmulq_f64x6(math::simd::vmulq_f64x6(params.g, params.y), params.c);
        let dik_dvk = math::simd::vmulq_f64x6(
            math::simd::vmulq_f64x6(gyc, math::simd::vdivq_f64x6(vk_eff, ln1p_k)),
            sig_k
        );

        let ggecg = math::simd::vmulq_f64x6(math::simd::vmulq_f64x6(params.gg, params.e), params.cg);
        let dig_dvg_raw = math::simd::vmulq_f64x6(
            math::simd::vmulq_f64x6(ggecg, math::simd::vdivq_f64x6(vg_eff, ln1p_g)),
            sig_g
        );
        let dig_dvg_clamped = math::simd::vmaxq_f64x6x2(dig_dvg_raw, guard);
        let g_plate = math::simd::vmaxq_f64x6x2(math::simd::vdivq_f64x6(dik_dvk, params.mu), guard);
        let g_m = math::simd::vsubq_f64x6(dik_dvk, dig_dvg_raw);

        let ig_eq = math::simd::vfmsq_f64x6(ig, dig_dvg_clamped, v_gk);
        let ip_eq = math::simd::vsubq_f64x6(
            math::simd::vfmsq_f64x6(ip, g_plate, v_pk),
            math::simd::vmulq_f64x6(g_m, v_gk)
        );

        TriodeSimdOutput {
            ig_eq: math::simd::transmute_f64x6(ig_eq),
            ip_eq: math::simd::transmute_f64x6(ip_eq),
            g_grid: math::simd::transmute_f64x6(dig_dvg_clamped),
            g_plate: math::simd::transmute_f64x6(g_plate),
            g_m: math::simd::transmute_f64x6(g_m),
        }
    }
}
