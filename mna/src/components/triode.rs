#[cfg(target_feature = "neon")]
use {
    core::arch::aarch64::*,
    math::simd::NeonContainer,
};
use super::diode::EXP_LIMIT;

pub struct TubeDevices<const N: usize> {
    pub models: [TriodeModel; N],
    params: DZMultiParams<N>,
}

impl<const N: usize> TubeDevices<N> {
    pub fn new(models: [TriodeModel; N]) -> Self {
        Self {
            models,
            params: DZMultiParams::new(models),
        }
    }

    pub fn update(&mut self, model: TriodeModel, idx: usize) {
        self.models[idx] = model;
        self.params.update(model, idx);
    }

    #[inline]
    pub fn calc(&self, v_g: f64, v_p: f64, v_k: f64, idx: usize) -> TriodeOutput {
        self.models[idx].dempwolf_zolzer(v_g - v_k, v_p - v_k)
    }
}

// ==========================================================================
// TriodeOutput
// ==========================================================================

/// jacobian:
///  │ dig_dvgk  dig_dvpk │
///  │ dip_dvgk  dip_dvpk │
pub struct TriodeOutput {
    /// Grid current
    pub ig_eq: f64,
    /// Plate current
    pub ip_eq: f64,
    /// Grid conductance (dIg / dVgk)
    pub g_grid: f64,
    /// Reverse transfer conductance (dIg / dVpk)
    pub g_gp: f64,
    /// Transconductance (dIp / dVgk)
    pub g_m: f64,
    /// Plate conductance (dIp / dVpk)
    pub g_plate: f64,
    /// 1.0 / (dIg/dVgk * dIp/dVpk - dIp/dVgk * dIg/dVpk)
    pub det_inv: f64,
}

// /// no det_inv provided
// pub struct TriodeOutput2 {
//     /// Grid current
//     pub ig_eq: f64,
//     /// Plate current
//     pub ip_eq: f64,
//     /// Grid conductance (dIg / dVgk)
//     pub g_grid: f64,
//     /// Reverse transfer conductance (dIg / dVpk)
//     pub g_gp: f64,
//     /// Transconductance (dIp / dVgk)
//     pub g_m: f64,
//     /// Plate conductance (dIp / dVpk)
//     pub g_plate: f64,
// }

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
    pub const fn params<'a>(self) -> &'a DZSingleParams {
        match self {
            Self::Rsd1 => &RSD1,
            Self::Rsd2 => &RSD2,
            Self::Ehx => &EHX,
        }
    }

    pub fn dempwolf_zolzer(self, v_gk: f64, v_pk: f64) -> TriodeOutput {
        match self {
            Self::Rsd1 => RSD1.dempwolf_zolzer(v_gk, v_pk),
            Self::Rsd2 => RSD2.dempwolf_zolzer(v_gk, v_pk),
            Self::Ehx => EHX.dempwolf_zolzer(v_gk, v_pk),
        }
    }
}

// ==========================================================================
// Parasitic Capacitances
// ==========================================================================

/// grid-cathode parasitic capacitances
pub const CGK: f64 = 2.3e-12;
/// plate-grid parasitic capacitances
pub const CAG: f64 = 2.4e-12;
/// plate-cathode parasitic capacitances
pub const CAK: f64 = 0.9e-12;

// ==========================================================================
// Params
// ==========================================================================

pub struct DZSingleParams {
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
pub const RSD1: DZSingleParams = DZSingleParams {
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
pub const RSD2: DZSingleParams = DZSingleParams {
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
pub const EHX: DZSingleParams = DZSingleParams {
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

impl DZSingleParams {
    #[inline]
    fn dempwolf_zolzer(&self, v_gk: f64, v_pk: f64) -> TriodeOutput {
        let vk_eff_arg = self.c * (v_pk / self.mu + v_gk);
        let vg_eff_arg = self.cg * v_gk;

        let (ln1p_exp_k, sig_k) = math::softplus_sigmoid(vk_eff_arg, EXP_LIMIT);
        let (ln1p_exp_g, sig_g) = math::softplus_sigmoid(vg_eff_arg, EXP_LIMIT);

        let vk_eff = (ln1p_exp_k / self.c).powf(self.y);
        let vg_eff = (ln1p_exp_g / self.cg).powf(self.e);

        let ik = self.g * vk_eff;
        let ig = self.gg * vg_eff + self.ig0;
        let ip = ik - ig;

        let dik_dvk = self.g * self.y * self.c * (vk_eff / ln1p_exp_k) * sig_k;
        let dig_dvg = self.gg * self.e * self.cg * (vg_eff / ln1p_exp_g) * sig_g;

        let g_plate = (dik_dvk / self.mu).max(1e-12);
        let g_grid = dig_dvg.max(1e-12);
        let g_m = dik_dvk - dig_dvg;

        let ig_eq = ig - g_grid * v_gk;
        let ip_eq = ip - g_plate.mul_add(v_pk, g_m * v_gk);
        let det_inv = 1.0 / (g_grid * g_plate);

        TriodeOutput { ig_eq, ip_eq, g_grid, g_gp: 0.0, g_m, g_plate, det_inv }
    }
}

// ==========================================================================
// Simd Params
// ==========================================================================

pub struct DZMultiParams<const N: usize> {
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

impl<const N: usize> DZMultiParams<N> {
    pub fn new(models: [TriodeModel; N]) -> Self {
        let mut this = Self {
            g: [0f64; N],
            mu: [0f64; N],
            y: [0f64; N],
            c: [0f64; N],
            gg: [0f64; N],
            e: [0f64; N],
            cg: [0f64; N],
            ig0: [0f64; N],
        };
        models.iter().enumerate().for_each(|(idx, model)| {
            let params = model.params();
            this.g[idx] = params.g;
            this.mu[idx] = params.mu;
            this.y[idx] = params.y;
            this.c[idx] = params.c;
            this.gg[idx] = params.gg;
            this.e[idx] = params.e;
            this.cg[idx] = params.cg;
            this.ig0[idx] = params.ig0;
        });
        this
    }

    #[cfg(target_feature = "neon")]
    fn as_neon_params<T: NeonContainer>(&self) -> NeonParams<T> {
        NeonParams {
            g: T::load_slice(&self.g),
            mu: T::load_slice(&self.mu),
            y: T::load_slice(&self.y),
            c: T::load_slice(&self.c),
            gg: T::load_slice(&self.gg),
            e: T::load_slice(&self.e),
            cg: T::load_slice(&self.cg),
            ig0: T::load_slice(&self.ig0),
        }
    }

    #[cold]
    pub fn update(&mut self, model: TriodeModel, idx: usize) {
        if idx < N {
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
}

#[cfg(target_feature = "neon")]
struct NeonParams<T: NeonContainer> {
    g: T,
    mu: T,
    y: T,
    c: T,
    gg: T,
    e: T,
    cg: T,
    ig0: T,
}

// ==========================================================================
// Simd Calc
// ==========================================================================

pub struct TriodeSimdOutput<const N: usize> {
    pub ig_eq: [f64; N],
    pub ip_eq: [f64; N],
    /// Grid conductance (dIg / dVgk)
    pub g_grid: [f64; N],
    /// Reverse transfer conductance (dIg / dVpk)
    pub g_gp: [f64; N],
    /// Transconductance (dIp / dVgk)
    pub g_m: [f64; N],
    /// Plate conductance (dIp / dVpk)
    pub g_plate: [f64; N],
    /// 1.0 / (dIg/dVgk * dIp/dVpk - dIp/dVgk * dIg/dVpk)
    pub det_inv: [f64; N],
}

impl TriodeSimdOutput<2> {
    #[inline(always)]
    #[cfg(target_feature = "neon")]
    pub fn dempwolf_zolzer_x2(
        params: &DZMultiParams<2>,
        v_g: [f64; 2],
        v_p: [f64; 2],
        v_k: [f64; 2],
    ) -> Self {
        unsafe {
            let v_g = vld1q_f64(v_g.as_ptr());
            let v_p = vld1q_f64(v_p.as_ptr());
            let v_k = vld1q_f64(v_k.as_ptr());
            dempwolf_zolzer_x2_inner(
                params.as_neon_params(),
                vsubq_f64(v_g, v_k),
                vsubq_f64(v_p, v_k),
            )
        }
    }
}

#[inline(always)]
#[cfg(target_feature = "neon")]
fn dempwolf_zolzer_x2_inner(
    params: NeonParams<float64x2_t>,
    v_gk: float64x2_t,
    v_pk: float64x2_t,
) -> TriodeSimdOutput<2> {
    unsafe {
        let guard = vdupq_n_f64(1e-12);

        let vp_mu = vdivq_f64(v_pk, params.mu);
        let vpk_eff_arg = vmulq_f64(params.c, vaddq_f64(vp_mu, v_gk));
        let vgk_eff_arg = vmulq_f64(params.cg, v_gk);

        let (ln1p_k, sig_k) = math::simd::softplus_sigmoid_x2(vpk_eff_arg, guard, EXP_LIMIT);
        let (ln1p_g, sig_g) = math::simd::softplus_sigmoid_x2(vgk_eff_arg, guard, EXP_LIMIT);

        let vk_eff = math::simd::powf_x2(
            vdivq_f64(ln1p_k, params.c),
            params.y
        );
        let vg_eff = math::simd::powf_x2(
            vdivq_f64(ln1p_g, params.cg),
            params.e
        );

        let ik = vmulq_f64(params.g, vk_eff);
        let ig = vfmaq_f64(params.ig0, params.gg, vg_eff);
        let ip = vsubq_f64(ik, ig);

        let gyc = vmulq_f64(vmulq_f64(params.g, params.y), params.c);
        let dik_dvk = vmulq_f64(vmulq_f64(gyc, vdivq_f64(vk_eff, ln1p_k)), sig_k);

        let ggecg = vmulq_f64(vmulq_f64(params.gg, params.e), params.cg);
        let dig_dvg_raw = vmulq_f64(vmulq_f64(ggecg, vdivq_f64(vg_eff, ln1p_g)), sig_g);
        let dig_dvg = vmaxq_f64(guard, dig_dvg_raw);
        let g_plate = vmaxq_f64(vdivq_f64(dik_dvk, params.mu), guard);
        let g_m = vsubq_f64(dik_dvk, dig_dvg_raw);

        let ig_eq = vfmsq_f64(ig, dig_dvg, v_gk);
        let ip_eq = vsubq_f64(vfmsq_f64(ip, g_plate, v_pk), vmulq_f64(g_m, v_gk));
        let det_inv = vdivq_f64(vdupq_n_f64(1.0), vmulq_f64(dig_dvg, g_plate));

        TriodeSimdOutput {
            ig_eq: math::simd::transmute_f64x2(ig_eq),
            ip_eq: math::simd::transmute_f64x2(ip_eq),
            g_grid: math::simd::transmute_f64x2(dig_dvg),
            g_gp: [0f64; 2],
            g_m: math::simd::transmute_f64x2(g_m),
            g_plate: math::simd::transmute_f64x2(g_plate),
            det_inv: math::simd::transmute_f64x2(det_inv),
        }
    }
}

impl TriodeSimdOutput<4> {
    #[cfg(target_feature = "neon")]
    pub fn dempwolf_zolzer_x4(
        params: &DZMultiParams<4>,
        v_g: [f64; 4],
        v_p: [f64; 4],
        v_k: [f64; 4],
    ) -> Self {
        unsafe {
            let v_g = vld1q_f64_x2(v_g.as_ptr());
            let v_p = vld1q_f64_x2(v_p.as_ptr());
            let v_k = vld1q_f64_x2(v_k.as_ptr());
            dempwolf_zolzer_x4_inner(
                params.as_neon_params(),
                math::simd::vsubq_f64x4(v_g, v_k),
                math::simd::vsubq_f64x4(v_p, v_k),
            )
        }
    }
}

#[inline(always)]
#[cfg(target_feature = "neon")]
fn dempwolf_zolzer_x4_inner(
    params: NeonParams<float64x2x2_t>,
    v_gk: float64x2x2_t,
    v_pk: float64x2x2_t,
) -> TriodeSimdOutput<4> {
    unsafe {
        let guard = vdupq_n_f64(1e-12);

        let vp_mu = math::simd::vdivq_f64x4(v_pk, params.mu);
        let vk_eff_arg = math::simd::vmulq_f64x4(params.c, math::simd::vaddq_f64x4(vp_mu, v_gk));
        let vg_eff_arg = math::simd::vmulq_f64x4(params.cg, v_gk);

        let (ln1p_k, sig_k) = math::simd::softplus_sigmoid_x4(vk_eff_arg, guard, EXP_LIMIT);
        let (ln1p_g, sig_g) = math::simd::softplus_sigmoid_x4(vg_eff_arg, guard, EXP_LIMIT);

        let vk_eff = {
            let vk_eff_0 = math::simd::vdivq_f64x4(ln1p_k, params.c);
            math::simd::powf_x4(vk_eff_0, params.y)
        };

        let vg_eff = {
            let vg_eff_0 = math::simd::vdivq_f64x4(ln1p_g, params.cg);
            math::simd::powf_x4(vg_eff_0, params.e)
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
        let dig_dvg = math::simd::vmaxq_f64x4x2(dig_dvg_raw, guard);
        let g_plate = math::simd::vmaxq_f64x4x2(math::simd::vdivq_f64x4(dik_dvk, params.mu), guard);
        let g_m = math::simd::vsubq_f64x4(dik_dvk, dig_dvg_raw);

        let ig_eq = math::simd::vfmsq_f64x4(ig, dig_dvg, v_gk);
        let ip_eq = math::simd::vsubq_f64x4(
            math::simd::vfmsq_f64x4(ip, g_plate, v_pk),
            math::simd::vmulq_f64x4(g_m, v_gk)
        );
        let det_inv = math::simd::vdivq_f64x2x4(
            vdupq_n_f64(1.0),
            math::simd::vmulq_f64x4(dig_dvg, g_plate)
        );

        TriodeSimdOutput {
            ig_eq: math::simd::transmute_f64x4(ig_eq),
            ip_eq: math::simd::transmute_f64x4(ip_eq),
            g_grid: math::simd::transmute_f64x4(dig_dvg),
            g_gp: [0f64; 4],
            g_m: math::simd::transmute_f64x4(g_m),
            g_plate: math::simd::transmute_f64x4(g_plate),
            det_inv: math::simd::transmute_f64x4(det_inv),
        }
    }
}

impl TriodeSimdOutput<6> {
    #[cfg(target_feature = "neon")]
    pub fn dempwolf_zolzer_x6(
        tubes: &TubeDevices<6>,
        v_g: [f64; 6],
        v_p: [f64; 6],
        v_k: [f64; 6],
    ) -> Self {
        unsafe {
            let v_g = vld1q_f64_x3(v_g.as_ptr());
            let v_p = vld1q_f64_x3(v_p.as_ptr());
            let v_k = vld1q_f64_x3(v_k.as_ptr());
            dempwolf_zolzer_x6_inner(
                tubes.params.as_neon_params(),
                math::simd::vsubq_f64x6(v_g, v_k),
                math::simd::vsubq_f64x6(v_p, v_k),
            )
        }
    }
}

#[inline(always)]
#[cfg(target_feature = "neon")]
fn dempwolf_zolzer_x6_inner(
    params: NeonParams<float64x2x3_t>,
    v_gk: float64x2x3_t,
    v_pk: float64x2x3_t,
) -> TriodeSimdOutput<6> {
    unsafe {
        let guard = vdupq_n_f64(1e-12);

        let vp_mu = math::simd::vdivq_f64x6(v_pk, params.mu);
        let vk_eff_arg = math::simd::vmulq_f64x6(params.c, math::simd::vaddq_f64x6(vp_mu, v_gk));
        let vg_eff_arg = math::simd::vmulq_f64x6(params.cg, v_gk);

        let (ln1p_k, sig_k) = math::simd::softplus_sigmoid_x6(vk_eff_arg, guard, EXP_LIMIT);
        let (ln1p_g, sig_g) = math::simd::softplus_sigmoid_x6(vg_eff_arg, guard, EXP_LIMIT);

        let vk_eff = {
            let vk_eff_0 = math::simd::vdivq_f64x6(ln1p_k, params.c);
            math::simd::powf_x6(vk_eff_0, params.y)
        };

        let vg_eff = {
            let vg_eff_0 = math::simd::vdivq_f64x6(ln1p_g, params.cg);
            math::simd::powf_x6(vg_eff_0, params.e)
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
        let dig_dvg = math::simd::vmaxq_f64x6x2(dig_dvg_raw, guard);
        let g_plate = math::simd::vmaxq_f64x6x2(math::simd::vdivq_f64x6(dik_dvk, params.mu), guard);
        let g_m = math::simd::vsubq_f64x6(dik_dvk, dig_dvg_raw);

        let ig_eq = math::simd::vfmsq_f64x6(ig, dig_dvg, v_gk);
        let ip_eq = math::simd::vsubq_f64x6(
            math::simd::vfmsq_f64x6(ip, g_plate, v_pk),
            math::simd::vmulq_f64x6(g_m, v_gk)
        );
        let det_inv = math::simd::vdivq_f64x2x6(
            vdupq_n_f64(1.0),
            math::simd::vmulq_f64x6(dig_dvg, g_plate)
        );

        TriodeSimdOutput {
            ig_eq: math::simd::transmute_f64x6(ig_eq),
            ip_eq: math::simd::transmute_f64x6(ip_eq),
            g_grid: math::simd::transmute_f64x6(dig_dvg),
            g_gp: [0f64; 6],
            g_m: math::simd::transmute_f64x6(g_m),
            g_plate: math::simd::transmute_f64x6(g_plate),
            det_inv: math::simd::transmute_f64x6(det_inv),
        }
    }
}

// ==========================================================================
// Cardarilli Params
// ==========================================================================

const G0: f64 = 0.001101619007573;
const G1: f64 = 1.512376135073021e-5;
const G2: f64 = -3.155955520344564e-5;
const G3: f64 = -3.286231900854539e-6;
const MU0: f64 = 99.704829344364796;
const MU1: f64 = -0.022980852114950;
const MU2: f64 = -0.448893261889592;
const MU3: f64 = -0.022265711331488;

const THREE_G3: f64 = 3.0 * G3;
const TWO_G2: f64 = 2.0 * G2;
const THREE_MU3: f64 = 3.0 * MU3;
const TWO_MU2: f64 = 2.0 * MU2;

const D1: f64 = 0.12;
const K1: f64 = 1.1;
const V_OFF: f64 = -0.2;
const H: f64 = 0.6;
const I_SAT: f64 = 1.5e-2;
const SF: f64 = 0.7;

// ==========================================================================
// Cardarilli's model
// ==========================================================================

/// ((g₃ * v_gk + g₂) * v_gk + g₁) * v_gk + g₀
///
/// derivative:
/// v_gk(3g₃v_gk + 2g₂) + g₁
#[inline]
fn g_polynomial(v: f64) -> (f64, f64) {
    let g = G3.mul_add(v, G2).mul_add(v, G1).mul_add(v, G0);
    let dg_dv = v.mul_add(THREE_G3.mul_add(v, TWO_G2), G1);

    (g, dg_dv)
}

/// ((mu3 * v_gk + mu2) * v_gk + mu1) * v_gk + mu0
///
/// derivative:
/// 3mu₃v_gk² + 2mu₂v_gk + mu₁
#[inline]
fn mu_polynomial(v: f64) -> (f64, f64) {
    let mu = MU3.mul_add(v, MU2).mul_add(v, MU1).mul_add(v, MU0);
    let dmu_dv = v.mul_add(THREE_MU3.mul_add(v, TWO_MU2), MU1);

    (mu, dmu_dv)
}

#[inline]
fn g_polynomial_ext(v_gk: f64) -> (f64, f64) {
    if v_gk < -5.0 {
        let (g_b, dg_b) = g_polynomial(-5.0);
        let k = dg_b / g_b;
        let g = g_b * (k * (v_gk + 5.0)).exp();
        (g, k * g)
    } else if v_gk > 0.0 {
        let (g_b, dg_b) = g_polynomial(0.0);
        let k = dg_b / g_b;
        let g = g_b * (k * v_gk).exp();
        (g, k * g)
    } else {
        g_polynomial(v_gk)
    }
}

#[inline]
fn mu_polynomial_ext(v_gk: f64) -> (f64, f64) {
    if v_gk < -5.0 {
        let (mu_b, dmu_b) = mu_polynomial(-5.0);
        let k = dmu_b / mu_b;
        let mu = mu_b * (k * (v_gk + 5.0)).exp();
        (mu, k * mu)
    } else if v_gk > 0.0 {
        let (mu_b, dmu_b) = mu_polynomial(0.0);
        let k = dmu_b / mu_b;
        let mu = mu_b * (k * v_gk).exp();
        (mu, k * mu)
    } else {
        mu_polynomial(v_gk)
    }
}

#[inline]
fn pwr(x: f64, y: f64) -> f64 {
    x.abs().powf(y)
}

#[inline]
fn pwrs(x: f64, y: f64) -> f64 {
    let sign = x.signum();
    sign * pwr(x, y)
}

const ONE_MIN_SF: f64 = 1.0 - SF;
const ONE_MIN_2_SF: f64 = 1.0 - 2.0 * SF;

impl TriodeOutput {
    pub fn cardarilli(v_g: f64, v_p: f64, v_k: f64) -> Self {
        let v_gk = v_g - v_k;
        let v_pk = v_p - v_k;

        // let e1 = v_gk.clamp(-5.0, 0.0);
        // let (g, dg_de1) = g_polynomial(e1);
        // let (mu, dmu_de1) = mu_polynomial(e1);

        // let de1_dvgk = ((v_gk >= -5.0) & (v_gk <= 0.0)) as u8 as f64;
        // let dg_dvgk = dg_de1 * de1_dvgk;
        // let dmu_dvgk = dmu_de1 * de1_dvgk;

        let (g, dg_dvgk) = g_polynomial_ext(v_gk);
        let (mu, dmu_dvgk) = mu_polynomial_ext(v_gk);

        let e = v_gk + (v_pk / mu) + H;
        let arg = if e > 0.0 { 1.5 * g * e.sqrt() } else { 0.0 };

        let term = (pwr(e, 1.5) + pwrs(e, 1.5)) / 2.0;
        let frac = g * term / I_SAT;

        let dis_dvgk = dg_dvgk.mul_add(term, arg * (1.0 - v_pk * dmu_dvgk / (mu * mu)));
        let dis_dvpk = arg / mu;

        let (i_s, dis_dvgk, dis_dvpk) = if frac < SF {
            (frac * I_SAT, dis_dvgk, dis_dvpk)
        } else {
            let numerator = (frac - SF) * ONE_MIN_SF;
            let denom = ONE_MIN_2_SF + frac;
            let norm_sat = numerator / denom;

            let i_s = (SF + norm_sat) * I_SAT; 
            let dis_dfrac = (ONE_MIN_SF - norm_sat) / denom;

            (i_s, dis_dvgk * dis_dfrac, dis_dvpk * dis_dfrac)
        };

        let (i_g, dig_dvgk, dig_dvpk, i_p, dip_dvgk, dip_dvpk) = if v_gk >= V_OFF {
            let v_delta = (v_gk - V_OFF).max(1e-12);
            let v_pk_safe = v_pk.max(1e-12);

            let v_pow_k = (v_pk_safe / v_delta).powf(K1);
            let u = D1 * v_pow_k;
            let u_1p = 1.0 + u;

            let s = 1.0 / u_1p;
            let p = 1.0 - s;
            // let p = u * s;

            let i_g = i_s * s;
            let i_p = i_s - i_g;

            let ds_dvgk = (K1 * u) / (v_delta * u_1p * u_1p);
            let ds_dvpk = -(K1 * u) / (v_pk_safe * u_1p * u_1p);

            let is_ds_dvgk = i_s * ds_dvgk;
            let is_ds_dvpk = i_s * ds_dvpk;

            let dig_dvgk = (dis_dvgk * s) + is_ds_dvgk;
            let dig_dvpk = (dis_dvpk * s) + is_ds_dvpk;

            let dip_dvgk = (dis_dvgk * p) - is_ds_dvgk;
            let dip_dvpk = (dis_dvpk * p) - is_ds_dvpk;

            (i_g, dig_dvgk, dig_dvpk, i_p, dip_dvgk, dip_dvpk)
        } else {
            (0.0, 0.0, 0.0, i_s, dis_dvgk, dis_dvpk) 
        };

        let g_grid = dig_dvgk.max(1e-12);
        let g_plate = dip_dvpk.max(1e-12);
        let ig_eq = i_g - dig_dvgk.mul_add(v_gk, dig_dvpk * v_pk);
        let ip_eq = i_p - dip_dvpk.mul_add(v_pk, dip_dvgk * v_gk);

        let det_inv = 1.0 / (g_grid * g_plate - dip_dvgk * dig_dvpk);

        Self {
            ig_eq,
            ip_eq,
            g_grid,
            g_gp: dig_dvpk,
            g_m: dip_dvgk,
            g_plate,
            det_inv,
        }
    }
}

// ==========================================================================
// Cardarilli's Neon
// ==========================================================================

#[cfg(target_feature = "neon")]
struct NeonCardarilli<T: NeonContainer> {
    pub d1: T,
    pub k1: T,
    pub v_off: T,
    pub h: T,
    pub i_sat: T,
    pub sf: T,
}

impl<T: NeonContainer> NeonCardarilli<T> {
    fn new() -> Self {
        Self {
            d1: T::dup_f64(D1),
            k1: T::dup_f64(K1),
            v_off: T::dup_f64(V_OFF),
            h: T::dup_f64(H),
            i_sat: T::dup_f64(I_SAT),
            sf: T::dup_f64(SF),
        }
    }
}

#[inline]
#[cfg(target_feature = "neon")]
fn g_polynomial_x2(v: float64x2_t) -> (float64x2_t, float64x2_t) {
    unsafe {
        let g3 = vdupq_n_f64(G3);
        let g2 = vdupq_n_f64(G2);
        let g1 = vdupq_n_f64(G1);
        let g0 = vdupq_n_f64(G0);
        let three_g3 = vdupq_n_f64(THREE_G3);
        let two_g2 = vdupq_n_f64(TWO_G2);

        let mut g = vfmaq_f64(g2, g3, v);
        g = vfmaq_f64(g1, g, v);
        g = vfmaq_f64(g0, g, v);

        let mut dg_dv = vfmaq_f64(two_g2, three_g3, v);
        dg_dv = vfmaq_f64(g1, dg_dv, v);

        (g, dg_dv)
    }
}

#[inline]
#[cfg(target_feature = "neon")]
fn g_polynomial_ext_x2(v: float64x2_t) -> (float64x2_t, float64x2_t) {
    unsafe {
        let min = vdupq_n_f64(-5.0);
        let max = vdupq_n_f64(0.0);

        let less = vcltq_f64(v, min);
        let more = vcgtq_f64(v, max);
        let neither = vorrq_u64(less, more);

        let e_select = vbslq_f64(less, min, v);
        let e = vbslq_f64(more, max, e_select);

        let (g_base, dg_dv_base) = g_polynomial_x2(e);
        let k = vdivq_f64(dg_dv_base, g_base);
        let v_select = vbslq_f64(less, vaddq_f64(v, vdupq_n_f64(5.0)), v);

        let g_select = vmulq_f64(g_base, math::simd::exp_x2(vmulq_f64(k, v_select)));
        let dg_dv_select = vmulq_f64(k, g_select);

        let g = vbslq_f64(neither, g_select, g_base);
        let dg_dv = vbslq_f64(neither, dg_dv_select, dg_dv_base);

        (g, dg_dv)
    }
}

#[inline]
#[cfg(target_feature = "neon")]
fn g_polynomial_x6(v: float64x2x3_t) -> (float64x2x3_t, float64x2x3_t) {
    let (g0, dg0_dv) = g_polynomial_ext_x2(v.0);
    let (g1, dg1_dv) = g_polynomial_ext_x2(v.1);
    let (g2, dg2_dv) = g_polynomial_ext_x2(v.2);

    (float64x2x3_t(g0, g1, g2), float64x2x3_t(dg0_dv, dg1_dv, dg2_dv))
}

#[inline]
#[cfg(target_feature = "neon")]
fn mu_polynomial_x2(v: float64x2_t) -> (float64x2_t, float64x2_t) {
    unsafe {
        let mu3 = vdupq_n_f64(MU3);
        let mu2 = vdupq_n_f64(MU2);
        let mu1 = vdupq_n_f64(MU1);
        let mu0 = vdupq_n_f64(MU0);
        let three_mu3 = vdupq_n_f64(THREE_MU3);
        let two_mu2 = vdupq_n_f64(TWO_MU2);

        let mut mu = vfmaq_f64(mu2, mu3, v);
        mu = vfmaq_f64(mu1, mu, v);
        mu = vfmaq_f64(mu0, mu, v);

        let mut dmu_dv = vfmaq_f64(two_mu2, three_mu3, v);
        dmu_dv = vfmaq_f64(mu1, dmu_dv, v);

        (mu, dmu_dv)
    }
}

#[inline]
#[cfg(target_feature = "neon")]
fn mu_polynomial_ext_x2(v: float64x2_t) -> (float64x2_t, float64x2_t) {
    unsafe {
        let min = vdupq_n_f64(-5.0);
        let max = vdupq_n_f64(0.0);

        let less = vcltq_f64(v, min);
        let more = vcgtq_f64(v, max);
        let neither = vorrq_u64(less, more);

        let e_select = vbslq_f64(less, min, v);
        let e = vbslq_f64(more, max, e_select);

        let (mu_base, dmu_dv_base) = mu_polynomial_x2(e);
        let k = vdivq_f64(dmu_dv_base, mu_base);
        let v_select = vbslq_f64(less, vaddq_f64(v, vdupq_n_f64(5.0)), v);

        let mu_select = vmulq_f64(mu_base, math::simd::exp_x2(vmulq_f64(k, v_select)));
        let dmu_dv_select = vmulq_f64(k, mu_select);

        let mu = vbslq_f64(neither, mu_select, mu_base);
        let dmu_dv = vbslq_f64(neither, dmu_dv_select, dmu_dv_base);

        (mu, dmu_dv)
    }
}

#[inline]
#[cfg(target_feature = "neon")]
fn mu_polynomial_x6(v: float64x2x3_t) -> (float64x2x3_t, float64x2x3_t) {
    let (mu0, dmu0_dv) = mu_polynomial_ext_x2(v.0);
    let (mu1, dmu1_dv) = mu_polynomial_ext_x2(v.1);
    let (mu2, dmu2_dv) = mu_polynomial_ext_x2(v.2);

    (float64x2x3_t(mu0, mu1, mu2), float64x2x3_t(dmu0_dv, dmu1_dv, dmu2_dv))
}

#[inline]
#[cfg(target_feature = "neon")]
fn pwr_x6x2(x: float64x2x3_t, y: float64x2_t) -> float64x2x3_t {
    math::simd::powf_x6x2(math::simd::vabsq_f64x6(x), y)
}

#[inline]
#[cfg(target_feature = "neon")]
fn pwr_x6x2_interp(x: float64x2x3_t, y: float64x2_t) -> float64x2x3_t {
    let two = unsafe { vdupq_n_f64(2.0) };
    let sign = math::simd::vsignq_f64x6(x);
    let a = pwr_x6x2(x, y);
    let b = math::simd::vmulq_f64x6(sign, a);
    math::simd::vdivq_f64x6x2(math::simd::vaddq_f64x6(a, b), two)
}

#[cfg(target_feature = "neon")]
impl TriodeSimdOutput<6> {
    pub fn cardarilli_x6(v_g: [f64; 6], v_p: [f64; 6], v_k: [f64; 6]) -> Self {
        let v_g = unsafe { vld1q_f64_x3(v_g.as_ptr()) };
        let v_p = unsafe { vld1q_f64_x3(v_p.as_ptr()) };
        let v_k = unsafe { vld1q_f64_x3(v_k.as_ptr()) };

        Self::cardarilli_x6_inner(
            math::simd::vsubq_f64x6(v_g, v_k),
            math::simd::vsubq_f64x6(v_p, v_k),
        )
    }

    #[inline]
    fn cardarilli_x6_inner(v_gk: float64x2x3_t, v_pk: float64x2x3_t) -> Self {
        let params = NeonCardarilli::<float64x2_t>::new();

        // let min = unsafe { vdupq_n_f64(-5.0) };
        let zero = unsafe { vdupq_n_f64(0.0) };
        let one = unsafe { vdupq_n_f64(1.0) };
        let two_third = unsafe { vdupq_n_f64(1.5) };

        // let e1 = math::simd::vclamp_f64x6x2x2(v_gk, min, zero);
        // let (g, dg_de1) = g_polynomial_x6(e1);
        // let (mu, dmu_de1) = mu_polynomial_x6(e1);

        // let de1_dvgk = math::simd::vbslq_f64x6x2x2(
        //     math::simd::vandq_u64x6(
        //         math::simd::vcgeq_f64x6x2(v_gk, min),
        //         math::simd::vcleq_f64x6x2(v_gk, zero),
        //     ),
        //     one,
        //     zero,
        // );
        // let dg_dvgk = math::simd::vmulq_f64x6(dg_de1, de1_dvgk);
        // let dmu_dvgk = math::simd::vmulq_f64x6(dmu_de1, de1_dvgk);

        let (g, dg_dvgk) = g_polynomial_x6(v_gk);
        let (mu, dmu_dvgk) = mu_polynomial_x6(v_gk);

        let e = math::simd::vaddq_f64x6x2(
            math::simd::vaddq_f64x6(v_gk, math::simd::vdivq_f64x6(v_pk, mu)),
            params.h
        );
        let mask_e = math::simd::vcgtq_f64x6x2(e, zero);
        let arg = math::simd::vbslq_f64x6x2(
            mask_e,
            math::simd::vmulq_f64x6x2(
                math::simd::vmulq_f64x6(g, math::simd::vsqrtq_f64x6(e)),
                two_third
            ),
            zero
        );

        let term = pwr_x6x2_interp(e, two_third);
        let frac = math::simd::vdivq_f64x6x2(math::simd::vmulq_f64x6(g, term), params.i_sat);

        let mu_sq = math::simd::vmulq_f64x6(mu, mu);
        let dis_dvgk_inner = math::simd::vfmsq_f64x2x6(
            one,
            v_pk,
            math::simd::vdivq_f64x6(dmu_dvgk, mu_sq)
        );
        let dis_dvgk = math::simd::vfmaq_f64x6(
            math::simd::vmulq_f64x6(arg, dis_dvgk_inner),
            dg_dvgk,
            term
        );
        let dis_dvpk = math::simd::vdivq_f64x6(arg, mu);

        let mask_frac = math::simd::vcltq_f64x6x2(frac, params.sf);

        let one_min_sf = unsafe { vdupq_n_f64(ONE_MIN_SF) };
        let numerator = math::simd::vmulq_f64x6x2(
            math::simd::vsubq_f64x6x2(frac, params.sf),
            one_min_sf
        );
        let denom = math::simd::vaddq_f64x6x2(frac, unsafe { vdupq_n_f64(ONE_MIN_2_SF) });

        let norm_sat = math::simd::vdivq_f64x6(numerator, denom);
        let sat_branch = math::simd::vmulq_f64x6x2(
            math::simd::vaddq_f64x6x2(norm_sat, params.sf),
            params.i_sat
        );

        let i_s = math::simd::vbslq_f64x6(
            mask_frac,
            math::simd::vmulq_f64x6x2(frac, params.i_sat),
            sat_branch
        );

        let dis_dfrac = math::simd::vdivq_f64x6(
            math::simd::vsubq_f64x2x6(one_min_sf, norm_sat),
            denom
        );

        let scale = math::simd::vbslq_f64x2x6(
            mask_frac,
            one,
            dis_dfrac
        );

        let dis_dvgk = math::simd::vmulq_f64x6(dis_dvgk, scale);
        let dis_dvpk = math::simd::vmulq_f64x6(dis_dvpk, scale);

        let mask_vgk = math::simd::vcgeq_f64x6x2(v_gk, params.v_off);

        let guard = unsafe { vdupq_n_f64(1e-12) };
        let v_delta = math::simd::vmaxq_f64x6x2(
            math::simd::vsubq_f64x6x2(v_gk, params.v_off),
            guard
        );
        let v_pk_safe = math::simd::vmaxq_f64x6x2(v_pk, guard);
        let v_pow_k = math::simd::powf_x6x2(math::simd::vdivq_f64x6(v_pk_safe, v_delta), params.k1);
        let u = math::simd::vmulq_f64x6x2(v_pow_k, params.d1);
        let u_1p = math::simd::vaddq_f64x6x2(u, one);
        let s = math::simd::vdivq_f64x2x6(one, u_1p);
        let p = math::simd::vsubq_f64x2x6(one, s);
        // let p = math::simd::vmulq_f64x6(u, s);

        let i_g = math::simd::vbslq_f64x6x2(
            mask_vgk,
            math::simd::vmulq_f64x6(i_s, s),
            zero
        );
        let i_p = math::simd::vbslq_f64x6(
            mask_vgk,
            math::simd::vsubq_f64x6(i_s, i_g),
            i_s
        );

        let k1_u = math::simd::vmulq_f64x6x2(u, params.k1);
        let u_1p_sq = math::simd::vmulq_f64x6(u_1p, u_1p);
        let ds_dvgk = math::simd::vdivq_f64x6(
            k1_u,
            math::simd::vmulq_f64x6(v_delta, u_1p_sq)
        );
        let ds_dvpk = math::simd::vdivq_f64x6(
            math::simd::vnegq_f64x6(k1_u),
            math::simd::vmulq_f64x6(v_pk_safe, u_1p_sq)
        );

        let is_ds_dvgk = math::simd::vmulq_f64x6(i_s, ds_dvgk);
        let is_ds_dvpk = math::simd::vmulq_f64x6(i_s, ds_dvpk);

        let dig_dvgk = math::simd::vbslq_f64x6x2(
            mask_vgk,
            math::simd::vfmaq_f64x6(is_ds_dvgk, dis_dvgk, s),
            zero
        );
        let dig_dvpk = math::simd::vbslq_f64x6x2(
            mask_vgk,
            math::simd::vfmaq_f64x6(is_ds_dvpk, dis_dvpk, s),
            zero
        );

        let dip_dvgk = math::simd::vbslq_f64x6(
            mask_vgk,
            math::simd::vsubq_f64x6(math::simd::vmulq_f64x6(dis_dvgk, p), is_ds_dvgk),
            dis_dvgk
        );
        let dip_dvpk = math::simd::vbslq_f64x6(
            mask_vgk,
            math::simd::vsubq_f64x6(math::simd::vmulq_f64x6(dis_dvpk, p), is_ds_dvpk),
            dis_dvpk
        );

        let g_grid = math::simd::vmaxq_f64x6x2(dig_dvgk, guard);
        let g_plate = math::simd::vmaxq_f64x6x2(dip_dvpk, guard);
        let ig_eq = math::simd::vsubq_f64x6(
            i_g,
            math::simd::vfmaq_f64x6(
                math::simd::vmulq_f64x6(dig_dvpk, v_pk),
                dig_dvgk,
                v_gk
            )
        );
        let ip_eq = math::simd::vsubq_f64x6(
            i_p,
            math::simd::vfmaq_f64x6(
                math::simd::vmulq_f64x6(dip_dvgk, v_gk),
                dip_dvpk,
                v_pk
            )
        );

        let det_inv = math::simd::vdivq_f64x2x6(
            one,
            math::simd::vsubq_f64x6(
                math::simd::vmulq_f64x6(g_grid, g_plate),
                math::simd::vmulq_f64x6(dip_dvgk, dig_dvpk),
            )
        );

        Self {
            ig_eq: math::simd::transmute_f64x6(ig_eq),
            ip_eq: math::simd::transmute_f64x6(ip_eq),
            g_grid: math::simd::transmute_f64x6(g_grid),
            g_gp: math::simd::transmute_f64x6(dig_dvpk),
            g_m: math::simd::transmute_f64x6(dip_dvgk),
            g_plate: math::simd::transmute_f64x6(g_plate),
            det_inv: math::simd::transmute_f64x6(det_inv),
        }
    }
}

// /// h0 = 0.6; h1..3 = 0
// fn h_polynomial(x: f64) -> f64 {
//     let mut acc = 0f64;
//     acc = acc.mul_add(x, 0.0); // h3
//     acc = acc.mul_add(x, 0.0); // h2
//     acc = acc.mul_add(x, 0.0); // h1
//     acc = acc.mul_add(x, 0.6); // h0
//     acc
// }

// // pub const CARDARILLI: CardarilliParams = CardarilliParams {
// //     d1: 0.12,
// //     k1: 1.1,
// //     v_off: -0.2,
// //     h: 0.6,
// //     i_sat: 1.5e-2,
// //     sf: 0.7,
// //     g0: 0.001101619007573,
// //     g1: 1.512376135073021e-5,
// //     g2: -3.155955520344564e-5,
// //     g3: -3.286231900854539e-6,
// //     mu0: 99.704829344364796,
// //     mu1: -0.022980852114950,
// //     mu2: -0.448893261889592,
// //     mu3: -0.022265711331488,
// // };
