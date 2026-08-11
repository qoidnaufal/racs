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

    pub fn update_all(&mut self, model: TriodeModel) {
        self.models.iter_mut().for_each(|t| *t = model);
        self.params.update_all(model);
    }

    #[inline]
    pub fn calc(&self, v_g: f64, v_p: f64, v_k: f64, idx: usize) -> TriodeOutput {
        self.models[idx].dempwolf_zolzer(v_g - v_k, v_p - v_k)
    }
}

// ==========================================================================
// TubeTable
// ==========================================================================

// const SIZE: usize = 256;

// struct Voltage {
//     min: f64,
//     max: f64,
// }

// pub struct TubeTable {
//     i_g: Box<[f64; SIZE]>,
//     i_p: Box<[f64; SIZE]>,
//     g_grid: Box<[f64; SIZE]>,
//     g_plate: Box<[f64; SIZE]>,
//     g_m: Box<[f64; SIZE]>,
//     vg: Voltage,
//     vp: Voltage,
//     vk: Voltage,
// }

// impl TubeTable {
//     pub fn new() -> Self {
//         let vg = Voltage { min: -130.0, max: 320.0 };

//         todo!()
//     }
// }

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
            TriodeModel::Rsd1 => "Hard",
            TriodeModel::Rsd2 => "Medium",
            TriodeModel::Ehx => "Soft",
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

        TriodeOutput { ig_eq, ip_eq, g_grid, g_m, g_plate, det_inv }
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

    #[cold]
    pub fn update_all(&mut self, model: TriodeModel) {
        for idx in 0..N {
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
    // /// Reverse transfer conductance (dIg / dVpk)
    // pub g_gp: [f64; N],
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

    #[inline(always)]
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

#[inline(always)]
#[cfg(target_feature = "neon")]
fn dempwolf_zolzer_x2(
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

        let vk_eff = math::simd::powf_x2(vdivq_f64(ln1p_k, params.c), params.y);
        let vg_eff = math::simd::powf_x2(vdivq_f64(ln1p_g, params.cg), params.e);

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
            g_m: math::simd::transmute_f64x2(g_m),
            g_plate: math::simd::transmute_f64x2(g_plate),
            det_inv: math::simd::transmute_f64x2(det_inv),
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
                math::simd::vsubq_f64x4(v_g, v_k),
                math::simd::vsubq_f64x4(v_p, v_k),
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
                math::simd::vsubq_f64x4(v_g, v_k),
                math::simd::vsubq_f64x4(v_p, v_k),
            )
        }
    }
}

#[inline(always)]
#[cfg(target_feature = "neon")]
fn dempwolf_zolzer_x4(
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
            g_m: math::simd::transmute_f64x4(g_m),
            g_plate: math::simd::transmute_f64x4(g_plate),
            det_inv: math::simd::transmute_f64x4(det_inv),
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
                math::simd::vsubq_f64x6(v_g, v_k),
                math::simd::vsubq_f64x6(v_p, v_k),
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
                math::simd::vsubq_f64x6(v_g, v_k),
                math::simd::vsubq_f64x6(v_p, v_k),
            )
        }
    }
}

#[inline(always)]
#[cfg(target_feature = "neon")]
fn dempwolf_zolzer_x6(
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
            g_m: math::simd::transmute_f64x6(g_m),
            g_plate: math::simd::transmute_f64x6(g_plate),
            det_inv: math::simd::transmute_f64x6(det_inv),
        }
    }
}
