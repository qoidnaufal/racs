#[cfg(target_feature = "neon")]
use {
    core::arch::aarch64::*,
    math::simd::NeonContainer,
};
use super::diode::EXP_LIMIT;

pub struct TubeDevices<const N: usize> {
    pub models: [TriodeModel; N],
    params: ArrayParams<N>,
}

impl<const N: usize> TubeDevices<N> {
    pub fn new(models: [TriodeModel; N]) -> Self {
        Self {
            models,
            params: ArrayParams::new(models),
        }
    }

    pub fn update(&mut self, model: TriodeModel, idx: usize) {
        self.models[idx] = model;
        self.params.update(model, idx);
    }

    pub fn update_all(&mut self, model: TriodeModel) {
        self.models.iter_mut().for_each(|t| *t = model);
        self.params.update_all(model);
    }

    #[inline]
    pub fn calc(&self, v_g: f64, v_p: f64, v_k: f64, idx: usize) -> TriodeOutput {
        self.models[idx].calc(v_g - v_k, v_p - v_k)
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
    // /// Reverse transfer conductance (dIg / dVpk)
    // pub g_gp: f64,
    /// Transconductance (dIp / dVgk)
    pub g_m: f64,
    /// Plate conductance (dIp / dVpk)
    pub g_plate: f64,
    /// 1.0 / (dIg/dVgk * dIp/dVpk - dIp/dVgk * dIg/dVpk)
    pub det_inv: f64,
}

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

impl From<f64> for TriodeModel {
    fn from(value: f64) -> Self {
        (value as u8).into()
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
            TriodeModel::Rsd1 => "Rsd1",
            TriodeModel::Rsd2 => "Rsd2",
            TriodeModel::Ehx => "Ehx",
        };
        write!(f, "{txt}")
    }
}

impl TriodeModel {
    const fn params<'a>(self) -> &'a Params {
        match self {
            Self::Rsd1 => &RSD1,
            Self::Rsd2 => &RSD2,
            Self::Ehx => &EHX,
        }
    }

    #[inline]
    pub fn calc(self, v_gk: f64, v_pk: f64) -> TriodeOutput {
        match self {
            Self::Rsd1 => RSD1.calc(v_gk, v_pk),
            Self::Rsd2 => RSD2.calc(v_gk, v_pk),
            Self::Ehx => EHX.calc(v_gk, v_pk),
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

struct Params {
    /// cathode perveance
    g: f64,
    /// amplification factor
    mu_inv: f64,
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

    c_inv: f64,
    cg_inv: f64,
    /// precomputed g * y * c
    gyc: f64,
    /// precomputed gg * e * cg
    ggecg: f64,
}

/// Sovtek 12AX7 (RSD-1)
const RSD1: Params = Params {
    g: 2.242e-3,
    mu_inv: 1.0 / 103.2,
    y: 1.26,
    c: 3.4,
    gg: 6.177e-4,
    e: 1.314,
    cg: 9.901,
    ig0: 8.025e-8,

    c_inv: 1.0 / 3.4,
    cg_inv: 1.0 / 9.901,
    gyc: 2.242e-3 * 1.26 * 3.4,
    ggecg: 6.177e-4 * 1.314 * 9.901,
};

/// Sovtek 12AX7 (RSD-2)
const RSD2: Params = Params {
    g: 2.173e-3,
    mu_inv: 1.0 / 100.2,
    y: 1.28,
    c: 3.19,
    gg: 5.911e-4,
    e: 1.358,
    cg: 11.76,
    ig0: 4.527e-8,

    c_inv: 1.0 / 3.19,
    cg_inv: 1.0 / 11.76,
    gyc: 2.173e-3 * 1.28 * 3.19,
    ggecg: 5.911e-4 * 1.358 * 11.76,
};

/// Electro-Harmonix 12AX7
const EHX: Params = Params {
    g: 1.371e-3,
    mu_inv: 1.0 / 86.9,
    y: 1.349,
    c: 4.56,
    gg: 3.263e-4,
    e: 1.156,
    cg: 11.99,
    ig0: 3.917e-8,

    c_inv: 1.0 / 4.56,
    cg_inv: 1.0 / 11.99,
    gyc: 1.371e-3 * 1.349 * 4.56,
    ggecg: 3.263e-4 * 1.156 * 11.99,
};

// ==========================================================================
// Dempwolf-Zolzer's model
// ==========================================================================

impl Params {
    #[inline]
    fn calc(&self, v_gk: f64, v_pk: f64) -> TriodeOutput {
        let vk_eff_arg = self.c * (v_pk * self.mu_inv + v_gk);
        let vg_eff_arg = self.cg * v_gk;

        let (ln1p_exp_k, sig_k) = math::softplus_sigmoid(vk_eff_arg, EXP_LIMIT);
        let (ln1p_exp_g, sig_g) = math::softplus_sigmoid(vg_eff_arg, EXP_LIMIT);

        let vk_eff = (ln1p_exp_k * self.c_inv).powf(self.y);
        let vg_eff = (ln1p_exp_g * self.cg_inv).powf(self.e);

        let ik = self.g * vk_eff;
        let ig = self.gg * vg_eff + self.ig0;
        let ip = ik - ig;

        let dik_dvk = self.gyc * (vk_eff / ln1p_exp_k) * sig_k;
        let dig_dvg = self.ggecg * (vg_eff / ln1p_exp_g) * sig_g;

        let g_plate = (dik_dvk * self.mu_inv).max(1e-12);
        let g_grid = dig_dvg.max(1e-12);
        let g_m = dik_dvk - dig_dvg;

        let ig_eq = ig - g_grid * v_gk;
        let ip_eq = ip - g_plate.mul_add(v_pk, g_m * v_gk);
        let det_inv = 1.0 / (g_grid * g_plate);

        TriodeOutput { ig_eq, ip_eq, g_grid, g_m, g_plate, det_inv }
    }
}

// ==========================================================================
// Simd Params
// ==========================================================================

struct ArrayParams<const N: usize> {
    /// cathode perveance
    g: [f64; N],
    /// amplification factor
    mu_inv: [f64; N],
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
    
    c_inv: [f64; N],
    cg_inv: [f64; N],
    /// precomputed g * y * c
    gyc: [f64; N],
    /// precomputed gg * e * cg
    ggecg: [f64; N],
}

impl<const N: usize> ArrayParams<N> {
    pub fn new(models: [TriodeModel; N]) -> Self {
        let mut this = Self {
            g: [0f64; N],
            mu_inv: [0f64; N],
            y: [0f64; N],
            c: [0f64; N],
            gg: [0f64; N],
            e: [0f64; N],
            cg: [0f64; N],
            ig0: [0f64; N],
            c_inv: [0f64; N],
            cg_inv: [0f64; N],
            gyc: [0f64; N],
            ggecg: [0f64; N],
        };
        models.iter().enumerate().for_each(|(idx, model)| {
            let params = model.params();
            this.g[idx] = params.g;
            this.mu_inv[idx] = params.mu_inv;
            this.y[idx] = params.y;
            this.c[idx] = params.c;
            this.gg[idx] = params.gg;
            this.e[idx] = params.e;
            this.cg[idx] = params.cg;
            this.ig0[idx] = params.ig0;
            this.c_inv[idx] = params.c_inv;
            this.cg_inv[idx] = params.cg_inv;
            this.gyc[idx] = params.gyc;
            this.ggecg[idx] = params.ggecg;
        });
        this
    }

    #[cfg(target_feature = "neon")]
    fn as_neon_params<T: NeonContainer>(&self) -> NeonParams<T> {
        NeonParams {
            g: T::load_slice(&self.g),
            mu_inv: T::load_slice(&self.mu_inv),
            y: T::load_slice(&self.y),
            c: T::load_slice(&self.c),
            gg: T::load_slice(&self.gg),
            e: T::load_slice(&self.e),
            cg: T::load_slice(&self.cg),
            ig0: T::load_slice(&self.ig0),
            c_inv: T::load_slice(&self.c_inv),
            cg_inv: T::load_slice(&self.cg_inv),
            gyc: T::load_slice(&self.gyc),
            ggecg: T::load_slice(&self.ggecg),
        }
    }

    #[cfg(target_feature = "neon")]
    fn as_neon_params_offset<T: NeonContainer>(&self, offset: usize) -> NeonParams<T> {
        NeonParams {
            g: T::load_slice(&self.g[offset..]),
            mu_inv: T::load_slice(&self.mu_inv[offset..]),
            y: T::load_slice(&self.y[offset..]),
            c: T::load_slice(&self.c[offset..]),
            gg: T::load_slice(&self.gg[offset..]),
            e: T::load_slice(&self.e[offset..]),
            cg: T::load_slice(&self.cg[offset..]),
            ig0: T::load_slice(&self.ig0[offset..]),
            c_inv: T::load_slice(&self.c_inv[offset..]),
            cg_inv: T::load_slice(&self.cg_inv[offset..]),
            gyc: T::load_slice(&self.gyc[offset..]),
            ggecg: T::load_slice(&self.ggecg[offset..]),
        }
    }

    #[cold]
    pub fn update(&mut self, model: TriodeModel, idx: usize) {
        if idx < N {
            let param = model.params();
            self.g[idx] = param.g;
            self.mu_inv[idx] = param.mu_inv;
            self.y[idx] = param.y;
            self.c[idx] = param.c;
            self.gg[idx] = param.gg;
            self.e[idx] = param.e;
            self.cg[idx] = param.cg;
            self.ig0[idx] = param.ig0;
            self.c_inv[idx] = param.c_inv;
            self.cg_inv[idx] = param.cg_inv;
            self.gyc[idx] = param.gyc;
            self.ggecg[idx] = param.ggecg;
        }
    }

    #[cold]
    pub fn update_all(&mut self, model: TriodeModel) {
        for idx in 0..N {
            self.update(model, idx);
        }
    }
}

#[cfg(target_feature = "neon")]
struct NeonParams<T: NeonContainer> {
    g: T,
    mu_inv: T,
    y: T,
    c: T,
    gg: T,
    e: T,
    cg: T,
    ig0: T,
    c_inv: T,
    cg_inv: T,
    gyc: T,
    ggecg: T,
}

// ==========================================================================
// Simd Calc
// ==========================================================================

pub struct TriodeSimdOutput<const N: usize> {
    pub ig_eq: [f64; N],
    pub ip_eq: [f64; N],
    /// Grid conductance (dIg / dVgk)
    pub g_grid: [f64; N],
    /// Transconductance (dIp / dVgk)
    pub g_m: [f64; N],
    /// Plate conductance (dIp / dVpk)
    pub g_plate: [f64; N],
    /// 1.0 / (dIg/dVgk * dIp/dVpk - dIp/dVgk * dIg/dVpk)
    pub det_inv: [f64; N],
}

#[cfg(target_feature = "neon")]
impl<const N: usize> TubeDevices<N> {
    pub fn calc_x2(
        &self,
        v_g: *const f64,
        v_p: *const f64,
        v_k: *const f64,
        offset: usize,
    ) -> TriodeSimdOutput<2> {
        unsafe {
            let v_g = vld1q_f64(v_g);
            let v_p = vld1q_f64(v_p);
            let v_k = vld1q_f64(v_k);
            dempwolf_zolzer_x2(
                self.params.as_neon_params_offset(offset),
                vsubq_f64(v_g, v_k),
                vsubq_f64(v_p, v_k),
            )
        }
    }
}

impl TriodeSimdOutput<2> {
    #[cfg(target_feature = "neon")]
    pub fn calc_x2(
        devices: &TubeDevices<2>,
        v_g: [f64; 2],
        v_p: [f64; 2],
        v_k: [f64; 2],
    ) -> Self {
        unsafe {
            let v_g = vld1q_f64(v_g.as_ptr());
            let v_p = vld1q_f64(v_p.as_ptr());
            let v_k = vld1q_f64(v_k.as_ptr());
            dempwolf_zolzer_x2(
                devices.params.as_neon_params(),
                vsubq_f64(v_g, v_k),
                vsubq_f64(v_p, v_k),
            )
        }
    }

    #[cfg(target_feature = "neon")]
    pub fn calc_x2_ptr(
        devices: &TubeDevices<2>,
        v_g: *const f64,
        v_p: *const f64,
        v_k: *const f64,
    ) -> Self {
        unsafe {
            let v_g = vld1q_f64(v_g);
            let v_p = vld1q_f64(v_p);
            let v_k = vld1q_f64(v_k);
            dempwolf_zolzer_x2(
                devices.params.as_neon_params(),
                vsubq_f64(v_g, v_k),
                vsubq_f64(v_p, v_k),
            )
        }
    }
}

#[cfg(target_feature = "neon")]
fn dempwolf_zolzer_x2(
    params: NeonParams<float64x2_t>,
    v_gk: float64x2_t,
    v_pk: float64x2_t,
) -> TriodeSimdOutput<2> {
    unsafe {
        let guard = vdupq_n_f64(1e-12);

        let vp_mu = vmulq_f64(v_pk, params.mu_inv);
        let vpmu_vgk = vaddq_f64(vp_mu, v_gk);
        let vpk_eff_arg = vmulq_f64(params.c, vpmu_vgk);
        let vgk_eff_arg = vmulq_f64(params.cg, v_gk);

        let (ln1p_k, sig_k) = math::simd::softplus_sigmoid_x2(vpk_eff_arg, guard, EXP_LIMIT);
        let (ln1p_g, sig_g) = math::simd::softplus_sigmoid_x2(vgk_eff_arg, guard, EXP_LIMIT);

        let vk_eff0 = vmulq_f64(ln1p_k, params.c_inv);
        let vk_eff = math::simd::powf_x2(vk_eff0, params.y);
        let vg_eff0 = vmulq_f64(ln1p_g, params.cg_inv);
        let vg_eff = math::simd::powf_x2(vg_eff0, params.e);

        let ik = vmulq_f64(params.g, vk_eff);
        let ig = vfmaq_f64(params.ig0, params.gg, vg_eff);
        let ip = vsubq_f64(ik, ig);

        let vkeff_ln1pk = vdivq_f64(vk_eff, ln1p_k);
        let gyc_vkeff_ln1pk = vmulq_f64(params.gyc, vkeff_ln1pk);
        let dik_dvk = vmulq_f64(gyc_vkeff_ln1pk, sig_k);

        let vgeff_ln1pg = vdivq_f64(vg_eff, ln1p_g);
        let ggecg_vgeff_ln1pg = vmulq_f64(params.ggecg, vgeff_ln1pg);
        let dig_dvg_raw = vmulq_f64(ggecg_vgeff_ln1pg, sig_g);
        let dig_dvg = vmaxq_f64(guard, dig_dvg_raw);
        let dikdvk_mu = vmulq_f64(dik_dvk, params.mu_inv);
        let g_plate = vmaxq_f64(dikdvk_mu, guard);
        let g_m = vsubq_f64(dik_dvk, dig_dvg_raw);

        let ig_eq = vfmsq_f64(ig, dig_dvg, v_gk);
        let ip0 = vfmsq_f64(ip, g_plate, v_pk);
        let i_trans = vmulq_f64(g_m, v_gk);
        let ip_eq = vsubq_f64(ip0, i_trans);

        let det = vmulq_f64(dig_dvg, g_plate);
        let det_inv = math::simd::finv64_x2(det);

        TriodeSimdOutput {
            ig_eq: math::simd::ftransmute64_x2(ig_eq),
            ip_eq: math::simd::ftransmute64_x2(ip_eq),
            g_grid: math::simd::ftransmute64_x2(dig_dvg),
            g_m: math::simd::ftransmute64_x2(g_m),
            g_plate: math::simd::ftransmute64_x2(g_plate),
            det_inv: math::simd::ftransmute64_x2(det_inv),
        }
    }
}

impl TriodeSimdOutput<4> {
    #[cfg(target_feature = "neon")]
    pub fn calc_x4(
        devices: &TubeDevices<4>,
        v_g: [f64; 4],
        v_p: [f64; 4],
        v_k: [f64; 4],
    ) -> Self {
        unsafe {
            let v_g = vld1q_f64_x2(v_g.as_ptr());
            let v_p = vld1q_f64_x2(v_p.as_ptr());
            let v_k = vld1q_f64_x2(v_k.as_ptr());
            dempwolf_zolzer_x4(
                devices.params.as_neon_params(),
                math::simd::fsub64_4x4(v_g, v_k),
                math::simd::fsub64_4x4(v_p, v_k),
            )
        }
    }

    #[cfg(target_feature = "neon")]
    pub fn calc_x4_ptr(
        devices: &TubeDevices<4>,
        v_g: *const f64,
        v_p: *const f64,
        v_k: *const f64,
    ) -> Self {
        unsafe {
            let v_g = vld1q_f64_x2(v_g);
            let v_p = vld1q_f64_x2(v_p);
            let v_k = vld1q_f64_x2(v_k);
            dempwolf_zolzer_x4(
                devices.params.as_neon_params(),
                math::simd::fsub64_4x4(v_g, v_k),
                math::simd::fsub64_4x4(v_p, v_k),
            )
        }
    }
}

#[cfg(target_feature = "neon")]
fn dempwolf_zolzer_x4(
    params: NeonParams<float64x2x2_t>,
    v_gk: float64x2x2_t,
    v_pk: float64x2x2_t,
) -> TriodeSimdOutput<4> {
    unsafe {
        let guard = vdupq_n_f64(1e-12);

        let vp_mu = math::simd::fmul64_4x4(v_pk, params.mu_inv);
        let vpmu_vgk = math::simd::fadd64_4x4(vp_mu, v_gk);
        let vk_eff_arg = math::simd::fmul64_4x4(params.c, vpmu_vgk);
        let vg_eff_arg = math::simd::fmul64_4x4(params.cg, v_gk);

        let (ln1p_k, sig_k) = math::simd::softplus_sigmoid_x4(vk_eff_arg, guard, EXP_LIMIT);
        let (ln1p_g, sig_g) = math::simd::softplus_sigmoid_x4(vg_eff_arg, guard, EXP_LIMIT);

        let vk_eff_0 = math::simd::fmul64_4x4(ln1p_k, params.c_inv);
        let vk_eff = math::simd::powf_4x4(vk_eff_0, params.y);

        let vg_eff_0 = math::simd::fmul64_4x4(ln1p_g, params.cg_inv);
        let vg_eff = math::simd::powf_4x4(vg_eff_0, params.e);

        let ik = math::simd::fmul64_4x4(params.g, vk_eff);
        let ig = math::simd::fma64_4x4x4(params.ig0, params.gg, vg_eff);
        let ip = math::simd::fsub64_4x4(ik, ig);

        let vk_ln1pk = math::simd::fdiv64_4x4(vk_eff, ln1p_k);
        let gyc_vk_ln1pk = math::simd::fmul64_4x4(params.gyc, vk_ln1pk);
        let dik_dvk = math::simd::fmul64_4x4(gyc_vk_ln1pk, sig_k);

        let vgeff_ln1pg = math::simd::fdiv64_4x4(vg_eff, ln1p_g);
        let ggecg_vgeff_ln1pg = math::simd::fmul64_4x4(params.ggecg, vgeff_ln1pg);
        let dig_dvg_raw =  math::simd::fmul64_4x4(ggecg_vgeff_ln1pg, sig_g);
        let dig_dvg = math::simd::fmax64_4x2(dig_dvg_raw, guard);
        let dik_dvk_mu = math::simd::fmul64_4x4(dik_dvk, params.mu_inv);
        let g_plate = math::simd::fmax64_4x2(dik_dvk_mu, guard);
        let g_m = math::simd::fsub64_4x4(dik_dvk, dig_dvg_raw);

        let ig_eq = math::simd::fms64_4x4x4(ig, dig_dvg, v_gk);
        let ip0 = math::simd::fms64_4x4x4(ip, g_plate, v_pk);
        let i_trans = math::simd::fmul64_4x4(g_m, v_gk);
        let ip_eq = math::simd::fsub64_4x4(ip0, i_trans);

        let det = math::simd::fmul64_4x4(dig_dvg, g_plate);
        let det_inv = math::simd::finv64_x4(det);

        TriodeSimdOutput {
            ig_eq: math::simd::ftransmute64_x4(ig_eq),
            ip_eq: math::simd::ftransmute64_x4(ip_eq),
            g_grid: math::simd::ftransmute64_x4(dig_dvg),
            g_m: math::simd::ftransmute64_x4(g_m),
            g_plate: math::simd::ftransmute64_x4(g_plate),
            det_inv: math::simd::ftransmute64_x4(det_inv),
        }
    }
}

impl TriodeSimdOutput<6> {
    #[cfg(target_feature = "neon")]
    pub fn calc_x6(
        tubes: &TubeDevices<6>,
        v_g: [f64; 6],
        v_p: [f64; 6],
        v_k: [f64; 6],
    ) -> Self {
        unsafe {
            let v_g = vld1q_f64_x3(v_g.as_ptr());
            let v_p = vld1q_f64_x3(v_p.as_ptr());
            let v_k = vld1q_f64_x3(v_k.as_ptr());
            dempwolf_zolzer_x6(
                tubes.params.as_neon_params(),
                math::simd::fsub64_6x6(v_g, v_k),
                math::simd::fsub64_6x6(v_p, v_k),
            )
        }
    }

    #[cfg(target_feature = "neon")]
    pub fn calc_x6_ptr(
        tubes: &TubeDevices<6>,
        v_g: *const f64,
        v_p: *const f64,
        v_k: *const f64,
    ) -> Self {
        unsafe {
            let v_g = vld1q_f64_x3(v_g);
            let v_p = vld1q_f64_x3(v_p);
            let v_k = vld1q_f64_x3(v_k);
            dempwolf_zolzer_x6(
                tubes.params.as_neon_params(),
                math::simd::fsub64_6x6(v_g, v_k),
                math::simd::fsub64_6x6(v_p, v_k),
            )
        }
    }
}

#[cfg(target_feature = "neon")]
fn dempwolf_zolzer_x6(
    params: NeonParams<float64x2x3_t>,
    v_gk: float64x2x3_t,
    v_pk: float64x2x3_t,
) -> TriodeSimdOutput<6> {
    unsafe {
        let guard = vdupq_n_f64(1e-12);

        let vp_mu = math::simd::fmul64_6x6(v_pk, params.mu_inv);
        let vpmu_vgk = math::simd::fadd64_6x6(vp_mu, v_gk);
        let vk_eff_arg = math::simd::fmul64_6x6(params.c, vpmu_vgk);
        let vg_eff_arg = math::simd::fmul64_6x6(params.cg, v_gk);

        let (ln1p_k, sig_k) = math::simd::softplus_sigmoid_x6(vk_eff_arg, guard, EXP_LIMIT);
        let (ln1p_g, sig_g) = math::simd::softplus_sigmoid_x6(vg_eff_arg, guard, EXP_LIMIT);

        let vk_eff_0 = math::simd::fmul64_6x6(ln1p_k, params.c_inv);
        let vk_eff = math::simd::powf_6x6(vk_eff_0, params.y);

        let vg_eff_0 = math::simd::fmul64_6x6(ln1p_g, params.cg_inv);
        let vg_eff = math::simd::powf_6x6(vg_eff_0, params.e);

        let ik = math::simd::fmul64_6x6(params.g, vk_eff);
        let ig = math::simd::fma64_6x6x6(params.ig0, params.gg, vg_eff);
        let ip = math::simd::fsub64_6x6(ik, ig);

        let vk_ln1p = math::simd::fdiv64_6x6(vk_eff, ln1p_k);
        let gyc_vkln1p = math::simd::fmul64_6x6(params.gyc, vk_ln1p);
        let dik_dvk = math::simd::fmul64_6x6(gyc_vkln1p, sig_k);

        let vg_ln1pg = math::simd::fdiv64_6x6(vg_eff, ln1p_g);
        let ggecg_vgln1pg = math::simd::fmul64_6x6(params.ggecg, vg_ln1pg);
        let dig_dvg_raw = math::simd::fmul64_6x6(ggecg_vgln1pg, sig_g);
        let dig_dvg = math::simd::fmax64_6x2(dig_dvg_raw, guard);
        let dikdvk_mu = math::simd::fmul64_6x6(dik_dvk, params.mu_inv);
        let g_plate = math::simd::fmax64_6x2(dikdvk_mu, guard);
        let g_m = math::simd::fsub64_6x6(dik_dvk, dig_dvg_raw);

        let ig_eq = math::simd::fms64_6x6x6(ig, dig_dvg, v_gk);
        let ip0 = math::simd::fms64_6x6x6(ip, g_plate, v_pk);
        let i_trans = math::simd::fmul64_6x6(g_m, v_gk);
        let ip_eq = math::simd::fsub64_6x6(ip0, i_trans);

        let det = math::simd::fmul64_6x6(dig_dvg, g_plate);
        let det_inv = math::simd::finv64_x6(det);

        TriodeSimdOutput {
            ig_eq: math::simd::ftransmute64_x6(ig_eq),
            ip_eq: math::simd::ftransmute64_x6(ip_eq),
            g_grid: math::simd::ftransmute64_x6(dig_dvg),
            g_m: math::simd::ftransmute64_x6(g_m),
            g_plate: math::simd::ftransmute64_x6(g_plate),
            det_inv: math::simd::ftransmute64_x6(det_inv),
        }
    }
}

// macro_rules! polynomial {
//     ($v:ident => $($coef:literal),* $(,)?) => {{
//         let mut pow: i32 = 0;
//         let mut res: f64 = 0f64;
//         $(
//             res += $coef * $v.powi(pow);
//             pow += 1;
//         )*
//         res
//     }};
// }

// #[macro_export]
// macro_rules! nested {
//     ($v:ident => $($rest:tt),* $(,)?) => {
//         nested!($v x $($rest,)*)
//     };
//     ($v:ident x $p1:expr, $($rest:tt),+ $(,)?) => {
//         $p1 + $v * nested!($v => $($rest),+)
//     };
//     ($v:ident x $p2:expr $(,)?) => {
//         $p2
//     };
// }

// fn maillet(v_g: f64, v_p: f64, v_k: f64) {
//     let v_gk = v_g - v_k;
//     let v_pk = v_p - v_k;

//     let eglog_vpk = v_pk.ln();

//     let eg0 = polynomial!(v_gk => -3.7694,     1.9947,     5.9432e-2);
//     let eg1 = polynomial!(v_gk => -3.2024e-2, -4.1443e-2, -4.8236e-3);
//     let eg2 = polynomial!(v_gk =>  1.9127e-2, -1.2189e-2, -1.5526e-3);
//     let eg3 = polynomial!(v_gk => -1.1354e-2,  4.9339e-3,  6.1016e-4);

//     // let gg = (eg0 + eglog_vpk * (eg1 + eglog_vpk * (eg2 + eglog_vpk * eg3))).exp() / 170.0;
//     let gg = nested!(eglog_vpk => eg0, eg1, eg2, eg3);

//     // =======================================================================  +  ==============================================
//     let ep0 = polynomial!(v_gk => -9.9158,     1.9145,    -2.8135,     1.8661,     1.5643,     4.724e-1,   6.4276e-2,  3.3101e-3);
//     let ep1 = polynomial!(v_gk =>  9.5428e-1,  3.2558e-2, -8.3349e-1, -4.8578e-2,  2.6213e-1,  1.0492e-1,  1.8921e-2,  1.3632e-3);
//     let ep2 = polynomial!(v_gk =>  9.5766e-2,  2.5192e-2,  2.2391e-1, -1.7040e-1, -2.4952e-1, -1.0960e-1, -2.0981e-2, -1.4882e-3);
//     let ep3 = polynomial!(v_gk => -6.6107e-2, -3.9657e-2,  7.5560e-2,  3.1025e-2,  2.4265e-2,  1.7002e-2,  4.2512e-3,  3.4761e-4);
//     let ep4 = polynomial!(v_gk =>  8.4148e-3,  4.7989e-3, -1.3258e-2, -1.9288e-3,  5.2888e-4, -5.6853e-4, -2.4727e-4, -2.4359e-5);

//     let gp = (ep0 + eglog_vpk * (ep1 + eglog_vpk * (ep2 + eglog_vpk * (ep3 + eglog_vpk * ep4)))).exp();
// }

// #[cfg(test)]
// mod poly_test {
//     #[test]
//     fn nesting() {
//         let v = 69;
//         let a = nested!(v => 1, 0, 0, 0, 0);
//         assert_eq!(a, 1)
//     }
// }
