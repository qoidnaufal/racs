#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;
use core::cell::Cell;

#[cfg(target_feature = "neon")]
use math::simd::NeonContainer;

use crate::components::diode::*;
use super::models::Params;
use super::BjtModel;
use super::G_MIN;

// const FRAC_PI_SQ: f64 = core::f64::consts::FRAC_1_PI * core::f64::consts::FRAC_1_PI;
// const FRAC_PI_SQ_A: f64 = 24.0 * FRAC_PI_SQ;
// const FRAC_PI_SQ_B: f64 = 144.0 * FRAC_PI_SQ;

pub struct BjtDevices<const N: usize> {
    pub models: [BjtModel; N],
    params: GPParams<N>,
    v_be_crit: [f64; N],
    v_bc_crit: [f64; N],
    v_be_prev: Cell<[f64; N]>,
    v_bc_prev: Cell<[f64; N]>,
}

impl<const N: usize> BjtDevices<N> {
    pub fn new(models: [BjtModel; N]) -> Self {
        let v_be_crit = models.map(|q| q.params().v_be_crit());
        let v_bc_crit = models.map(|q| q.params().v_bc_crit());
        let params = GPParams::new(models);

        Self {
            models,
            params,
            v_be_crit,
            v_bc_crit,
            v_be_prev: Cell::new([0f64; N]),
            v_bc_prev: Cell::new([0f64; N]),
        }
    }

    pub fn set_device(&mut self, model: BjtModel, idx: usize) {
        let params = model.params();
        self.models[idx] = model;
        self.params.update(params, idx);
        self.v_be_crit[idx] = v_crit(params.vt_nf, params.i_s);
        self.v_bc_crit[idx] = v_crit(params.vt_nr, params.i_s);
        self.v_be_prev.get_mut()[idx] = 0.0;
        self.v_bc_prev.get_mut()[idx] = 0.0;
    }

    #[inline]
    fn get_v_be_prev_at(&self, idx: usize) -> f64 {
        unsafe { *(self.v_be_prev.as_ptr() as *mut f64).add(idx) }
    }

    #[inline]
    fn get_v_bc_prev_at(&self, idx: usize) -> f64 {
        unsafe { *(self.v_bc_prev.as_ptr() as *mut f64).add(idx) }
    }

    #[inline]
    fn v_be_prev_ptr(&self) -> *mut f64 {
        self.v_be_prev.as_ptr() as *mut f64
    }

    #[inline]
    fn v_bc_prev_ptr(&self) -> *mut f64 {
        self.v_bc_prev.as_ptr() as *mut f64
    }

    #[inline]
    fn set_v_be_prev(&self, v_be: f64, idx: usize) {
        unsafe { *self.v_be_prev_ptr().add(idx) = v_be }
    }

    #[inline]
    fn set_v_bc_prev(&self, v_bc: f64, idx: usize) {
        unsafe { *self.v_bc_prev_ptr().add(idx) = v_bc }
    }

    #[inline]
    fn lim(&self, v_be: f64, v_bc: f64, vt_nf: f64, vt_nr: f64, idx: usize) -> (f64, f64) {
        let v_be_prev = self.get_v_be_prev_at(idx);
        let v_bc_prev = self.get_v_bc_prev_at(idx);
        let v_be = pnjlim(v_be, v_be_prev, self.v_be_crit[idx], vt_nf);
        let v_bc = pnjlim(v_bc, v_bc_prev, self.v_bc_crit[idx], vt_nr);

        self.set_v_be_prev(v_be, idx);
        self.set_v_bc_prev(v_bc, idx);

        (v_be, v_bc)
    }

    #[inline]
    fn setup<'a>(&'a self, v_b: f64, v_c: f64, v_e: f64, idx: usize) -> (&'a Params, f64, f64, f64) {
        let model = self.models[idx];
        let params = model.params();
        let sign = params.sign();

        let v_be = (v_b - v_e) * sign;
        let v_ce = (v_c - v_e) * sign;
        let v_bc = v_be - v_ce;

        (params, v_be, v_ce, v_bc)
    }

    pub fn calc(&self, v_b: f64, v_c: f64, v_e: f64, idx: usize) -> GPOutput {
        let (params, v_be, v_ce, v_bc) = self.setup(v_b, v_c, v_e, idx);
        let (v_be, v_bc) = self.lim(v_be, v_bc, params.vt_nf, params.vt_nr, idx);
        gummel_poon_inner(params, v_be, v_ce, v_bc)
    }

    pub fn calc_dc(&self, v_b: f64, v_c: f64, v_e: f64, idx: usize) -> GPOutput {
        let (params, v_be, v_ce, v_bc) = self.setup(v_b, v_c, v_e, idx);
        gummel_poon_inner(params, v_be, v_ce, v_bc)
    }
}

pub struct GPOutput {
    /// Ibe - g_pi * Vbe
    pub i_be_eq: f64,
    /// Ibc - g_mu * Vbc
    pub i_bc_eq: f64,
    /// It - g_m * Vbe - g_o * Vce
    pub i_ce_eq: f64,

    /// dIbe/dVbe
    pub gpi: f64,
    /// dIbc/dVbc
    pub gmu: f64,
    /// dIt/dVce
    pub go: f64,
    /// dIt/dVbe
    pub gm: f64,

    // pub rbb: f64,
}

impl<const N: usize> BjtDevices<N> {
}

fn gummel_poon_inner(
    params: &Params,
    v_be: f64,
    v_ce: f64,
    v_bc: f64,
) -> GPOutput {
    let sign = params.sign();

    let (i_f, g_if) = calc_ig(v_be, params.vt_nf, params.i_s);
    let (i_r, g_ir) = calc_ig(v_bc, params.vt_nr, params.i_s);

    let q1 = 1.0 / (1.0 - v_bc * params.va_f_inv - v_be * params.va_r_inv);
    let q2 = i_f * params.ikf_inv + i_r * params.ikr_inv;
    let sqrt = (q2.mul_add(4.0, 1.0)).max(0.0).sqrt();
    let qb = q1 * 0.5 * (1.0 + sqrt);
    let qb_inv = 1.0 / qb;

    let dqb_dvbe = q1 * (qb * params.va_r_inv + g_if * params.ikf_inv / sqrt);
    let dqb_dvbc = q1 * (qb * params.va_f_inv + g_ir * params.ikr_inv / sqrt);

    let i_t = (i_f - i_r) * qb_inv;
    let (i_ben, g_ben) = calc_ig_leak(v_be, params.vt_ne, params.is_be);
    let (i_bcn, g_bcn) = calc_ig_leak(v_bc, params.vt_nc, params.is_bc);

    let i_be = i_f.mul_add(params.beta_f_inv, i_ben);
    let i_bc = i_r.mul_add(params.beta_r_inv, i_bcn);

    // let i_b = i_be + i_bc;

    let gpi = g_if.mul_add(params.beta_f_inv, g_ben);
    let gmu = g_ir.mul_add(params.beta_r_inv, g_bcn);
    let go = i_t.mul_add(dqb_dvbc, g_ir) * qb_inv;
    let gm = (g_if - i_t * dqb_dvbe) * qb_inv - go;

    // let rbb = if params.irb.is_infinite() {
    //     params.rbm + (params.rb - params.rbm) / qb
    // } else {
    //     let ib_irb = i_b / params.irb;
    //     let numerator = ((1.0 + FRAC_PI_SQ_B) * (ib_irb - 1.0)).sqrt();
    //     let denom = FRAC_PI_SQ_A * ib_irb.sqrt();
    //     let z = numerator / denom;
    //     let tan_z = z.tan();

    //     params.rbm + 3.0 * (params.rb - params.rbm) * (tan_z - z) / (z * tan_z * tan_z)
    // };

    let i_be_eq = (i_be - gpi * v_be) * sign;
    let i_bc_eq = (i_bc - gmu * v_bc) * sign;
    let i_ce_eq = (i_t - gm.mul_add(v_be, go * v_ce)) * sign;

    GPOutput {
        i_be_eq,
        i_bc_eq,
        i_ce_eq,
        gpi,
        gmu,
        go,
        gm,
        // rbb,
    }
}

// =========================================================================
// Gummel-Poon Simd Params
// =========================================================================

pub struct GPParams<const N: usize> {
    sign: [f64; N],
    i_s: [f64; N],
    beta_f_inv: [f64; N],
    beta_r_inv: [f64; N],
    va_f_inv: [f64; N],
    va_r_inv: [f64; N],
    ikf_inv: [f64; N],
    ikr_inv: [f64; N],
    is_be: [f64; N],
    is_bc: [f64; N],

    vt_nf: [f64; N],
    vt_nr: [f64; N],
    vt_nc: [f64; N],
    vt_ne: [f64; N],
}

#[cfg(target_feature = "neon")]
struct NeonGP<T: NeonContainer> {
    sign: T,
    i_s: T,
    beta_f_inv: T,
    beta_r_inv: T,
    va_f_inv: T,
    va_r_inv: T,
    ikf_inv: T,
    ikr_inv: T,
    is_be: T,
    is_bc: T,

    vt_nf: T,
    vt_nr: T,
    vt_nc: T,
    vt_ne: T,
}

impl<const N: usize> GPParams<N> {
    pub fn new(models: [BjtModel; N]) -> Self {
        let mut this = Self {
            sign: [0f64; N],
            i_s: [0f64; N],
            beta_f_inv: [0f64; N],
            beta_r_inv: [0f64; N],
            va_f_inv: [0f64; N],
            va_r_inv: [0f64; N],
            ikf_inv: [0f64; N],
            ikr_inv: [0f64; N],
            is_be: [0f64; N],
            is_bc: [0f64; N],
            vt_nf: [0f64; N],
            vt_nr: [0f64; N],
            vt_nc: [0f64; N],
            vt_ne: [0f64; N],
        };

        models.iter().enumerate().for_each(|(i, model)| {
            let params = model.params();
            this.sign[i] = params.sign();
            this.i_s[i] = params.i_s;
            this.beta_f_inv[i] = params.beta_f_inv;
            this.beta_r_inv[i] = params.beta_r_inv;
            this.va_f_inv[i] = params.va_f_inv;
            this.va_r_inv[i] = params.va_r_inv;
            this.ikf_inv[i] = params.ikf_inv;
            this.ikr_inv[i] = params.ikr_inv;
            this.is_be[i] = params.is_be;
            this.is_bc[i] = params.is_bc;
            this.vt_nf[i] = params.vt_nf;
            this.vt_nr[i] = params.vt_nr;
            this.vt_nc[i] = params.vt_nc;
            this.vt_ne[i] = params.vt_ne;
        });

        this
    }

    fn update(&mut self, params: &Params, idx: usize) {
        self.sign[idx] = params.sign();
        self.i_s[idx] = params.i_s;
        self.beta_f_inv[idx] = params.beta_f_inv;
        self.beta_r_inv[idx] = params.beta_r_inv;
        self.va_f_inv[idx] = params.va_f_inv;
        self.va_r_inv[idx] = params.va_r_inv;
        self.ikf_inv[idx] = params.ikf_inv;
        self.ikr_inv[idx] = params.ikr_inv;
        self.is_be[idx] = params.is_be;
        self.is_bc[idx] = params.is_bc;
        self.vt_nf[idx] = params.vt_nf;
        self.vt_nr[idx] = params.vt_nr;
        self.vt_nc[idx] = params.vt_nc;
        self.vt_ne[idx] = params.vt_ne;
    }

    #[inline]
    #[cfg(target_feature = "neon")]
    fn as_neon_params<T: NeonContainer>(&self) -> NeonGP<T> {
        NeonGP {
            sign: T::load_slice(&self.sign),
            i_s: T::load_slice(&self.i_s),
            beta_f_inv: T::load_slice(&self.beta_f_inv),
            beta_r_inv: T::load_slice(&self.beta_r_inv),
            va_f_inv: T::load_slice(&self.va_f_inv),
            va_r_inv: T::load_slice(&self.va_r_inv),
            ikf_inv: T::load_slice(&self.ikf_inv),
            ikr_inv: T::load_slice(&self.ikr_inv),
            is_be: T::load_slice(&self.is_be),
            is_bc: T::load_slice(&self.is_bc),
            vt_nf: T::load_slice(&self.vt_nf),
            vt_nr: T::load_slice(&self.vt_nr),
            vt_nc: T::load_slice(&self.vt_nc),
            vt_ne: T::load_slice(&self.vt_ne),
        }
    }
}

// =========================================================================
// Neon simd Gummel-Poon
// =========================================================================

pub struct SimdGPOutput<const N: usize> {
    /// Ibe - g_pi * Vbe
    pub i_be_eq: [f64; N],
    /// Ibc - g_mu * Vbc
    pub i_bc_eq: [f64; N],
    /// It - g_m * Vbe - g_o * Vce
    pub i_ce_eq: [f64; N],

    /// dIbe/dVbe
    pub gpi: [f64; N],
    /// dIbc/dVbc
    pub gmu: [f64; N],
    /// dIt/dVce
    pub go: [f64; N],
    /// dIt/dVbe
    pub gm: [f64; N],

    // pub rbb: [f64; N],
}

#[allow(non_camel_case_types)]
#[cfg(target_feature = "neon")]
pub(crate) type vec4 = float64x2x2_t;

#[allow(non_camel_case_types)]
#[cfg(target_feature = "neon")]
pub(crate) type vec2 = float64x2_t;

#[cfg(target_feature = "neon")]
impl BjtDevices<4> {
    pub fn calc_x4(&self, v_b: [f64; 4], v_c: [f64; 4], v_e: [f64; 4]) -> SimdGPOutput<4> {
        let (params, v_be, v_ce, v_bc) = self.setup_x4(v_b, v_c, v_e);
        let (v_be, v_bc) = self.lim_x4(v_be, v_bc, params.vt_nf, params.vt_nr);
        simd_x4_inner(params, v_be, v_ce, v_bc)
    }

    pub fn calc_dc_x4(&self, v_b: [f64; 4], v_c: [f64; 4], v_e: [f64; 4]) -> SimdGPOutput<4> {
        let (params, v_be, v_ce, v_bc) = self.setup_x4(v_b, v_c, v_e);
        simd_x4_inner(params, v_be, v_ce, v_bc)
    }

    fn lim_x4(
        &self,
        v_be: vec4,
        v_bc: vec4,
        vt_nf: vec4,
        vt_nr: vec4,
    ) -> (vec4, vec4) {
        unsafe {
            let v_be_crit = vld1q_f64_x2(self.v_be_crit.as_ptr());
            let v_bc_crit = vld1q_f64_x2(self.v_bc_crit.as_ptr());
            let v_be_prev = self.v_be_prev_ptr();
            let v_bc_prev = self.v_bc_prev_ptr();

            let v_be = simd_pnjlim_x4(v_be, vld1q_f64_x2(v_be_prev), v_be_crit, vt_nf);
            let v_bc = simd_pnjlim_x4(v_bc, vld1q_f64_x2(v_bc_prev), v_bc_crit, vt_nr);

            vst1q_f64_x2(v_be_prev, v_be);
            vst1q_f64_x2(v_bc_prev, v_bc);

            (v_be, v_bc)
        }
    }

    fn setup_x4(
        &self,
        v_b: [f64; 4],
        v_c: [f64; 4],
        v_e: [f64; 4],
    ) -> (NeonGP<vec4>, vec4, vec4, vec4) {
        unsafe {
            let params = self.params.as_neon_params();

            let v_b_vec = vld1q_f64_x2(v_b.as_ptr());
            let v_c_vec = vld1q_f64_x2(v_c.as_ptr());
            let v_e_vec = vld1q_f64_x2(v_e.as_ptr());

            let v_be_nodal = math::simd::fsub64_4x4(v_b_vec, v_e_vec);
            let v_ce_nodal = math::simd::fsub64_4x4(v_c_vec, v_e_vec);
            let v_be = math::simd::fmul64_4x4(params.sign, v_be_nodal);
            let v_ce = math::simd::fmul64_4x4(params.sign, v_ce_nodal);
            let v_bc = math::simd::fsub64_4x4(v_be, v_ce);

            (params, v_be, v_ce, v_bc)
        }
    }
}

#[cfg(target_feature = "neon")]
fn simd_x4_inner(
    params: NeonGP<vec4>,
    v_be: vec4,
    v_ce: vec4,
    v_bc: vec4,
) -> SimdGPOutput<4> {
    unsafe {
        let one = vdupq_n_f64(1.0);
        let g_min = vdupq_n_f64(G_MIN); // 1e-12

        let (i_f, g_if) = calc_ig_x4(v_be, params.vt_nf, params.i_s);
        let (i_r, g_ir) = calc_ig_x4(v_bc, params.vt_nr, params.i_s);

        let vbc_vaf = math::simd::fmul64_4x4(v_bc, params.va_f_inv);
        let dv = math::simd::fma64_4x4x4(vbc_vaf, v_be, params.va_r_inv);
        let denom = math::simd::fsub64_2x4(one, dv);

        let q1 = math::simd::finv64_x4(denom);
        let ifkf = math::simd::fmul64_4x4(i_f, params.ikf_inv);
        let q2 = math::simd::fma64_4x4x4(ifkf, i_r, params.ikr_inv);

        let sqrt_arg = math::simd::fma64_2x4x2(one, q2, vdupq_n_f64(4.0));
        let sqrt_arg = math::simd::fmax64_4x2(sqrt_arg, vdupq_n_f64(0.0));
        let sqrt = math::simd::fsqrt64_x4(sqrt_arg);
        let q1_half = math::simd::fmul64_4x2(q1, vdupq_n_f64(0.5));
        let sqrt_1p = math::simd::fadd64_4x2(sqrt, one);
        let qb = math::simd::fmul64_4x4(q1_half, sqrt_1p);
        let qb_inv = math::simd::finv64_x4(qb);

        let gif_ikf_inv = math::simd::fmul64_4x4(g_if, params.ikf_inv);
        let gif_ikf_sqrt = math::simd::fdiv64_4x4(gif_ikf_inv, sqrt);
        let rhs_1 = math::simd::fma64_4x4x4(gif_ikf_sqrt, qb, params.va_r_inv);

        let gir_ikr_inv = math::simd::fmul64_4x4(g_ir, params.ikr_inv);
        let gir_ikr_sqrt = math::simd::fdiv64_4x4(gir_ikr_inv, sqrt);
        let rhs_2 = math::simd::fma64_4x4x4(gir_ikr_sqrt, qb, params.va_f_inv);

        let dqb_dvbe = math::simd::fmul64_4x4(q1, rhs_1);
        let dqb_dvbc = math::simd::fmul64_4x4(q1, rhs_2);

        // ======================================================================

        let delta = math::simd::fsub64_4x4(i_f, i_r);
        let i_t = math::simd::fmul64_4x4(delta, qb_inv);

        let (i_ben, g_ben) = calc_ig_x4(v_be, params.vt_ne, params.is_be);
        let (i_bcn, g_bcn) = calc_ig_x4(v_bc, params.vt_nc, params.is_bc);

        let i_ben = math::simd::fma64_4x4x2(i_ben, v_be, g_min);
        let g_ben = math::simd::fadd64_4x2(g_ben, g_min);
        let i_bcn = math::simd::fma64_4x4x2(i_bcn, v_bc, g_min);
        let g_bcn = math::simd::fadd64_4x2(g_bcn, g_min);

        let go_arg = math::simd::fma64_4x4x4(g_ir, i_t, dqb_dvbc);
        let gm_arg = math::simd::fms64_4x4x4(g_if, i_t, dqb_dvbe);
        let gm_arg = math::simd::fmul64_4x4(gm_arg, qb_inv);

        let i_be = math::simd::fma64_4x4x4(i_ben, i_f, params.beta_f_inv);
        let i_bc = math::simd::fma64_4x4x4(i_bcn, i_r, params.beta_r_inv);

        let gpi = math::simd::fma64_4x4x4(g_ben, g_if, params.beta_f_inv);
        let gmu = math::simd::fma64_4x4x4(g_bcn, g_ir, params.beta_r_inv);
        let go = math::simd::fmul64_4x4(go_arg, qb_inv);
        let gm = math::simd::fsub64_4x4(gm_arg, go);

        let i_be_eq = math::simd::fms64_4x4x4(i_be, gpi, v_be);
        let i_be_eq = math::simd::fmul64_4x4(i_be_eq, params.sign);

        let i_bc_eq = math::simd::fms64_4x4x4(i_bc, gmu, v_bc);
        let i_bc_eq = math::simd::fmul64_4x4(i_bc_eq, params.sign);

        let go_vce = math::simd::fmul64_4x4(go, v_ce);
        let rhs = math::simd::fma64_4x4x4(go_vce, gm, v_be);
        let i_ce_eq = math::simd::fsub64_4x4(i_t, rhs);
        let i_ce_eq = math::simd::fmul64_4x4(i_ce_eq, params.sign);

        SimdGPOutput {
            i_be_eq: math::simd::ftransmute64_x4(i_be_eq),
            i_bc_eq: math::simd::ftransmute64_x4(i_bc_eq),
            i_ce_eq: math::simd::ftransmute64_x4(i_ce_eq),
            gpi: math::simd::ftransmute64_x4(gpi),
            gmu: math::simd::ftransmute64_x4(gmu),
            go: math::simd::ftransmute64_x4(go),
            gm: math::simd::ftransmute64_x4(gm),
        }
    }
}

const MAX_EXP: f64 = 709.0;

#[inline]
pub(crate) fn calc_ig(v: f64, nvt: f64, i_s: f64) -> (f64, f64) {
    if v > -3.0 * nvt {
        let e = f64::min(MAX_EXP, v/nvt).exp();
        let i = i_s * (e - 1.0);
        let g = i_s * e / nvt;
        (i, g)
    } else {
        let arg = 3.0 * nvt / (v * core::f64::consts::E);
        let arg3 = arg * arg * arg;
        let i = -i_s * (1.0 + arg3);
        let g = i_s * 3.0 * arg3 / v;
        (i, g)
    }
}

#[inline]
pub(crate) fn calc_ig_leak(v: f64, nvt: f64, i_s: f64) -> (f64, f64) {
    if i_s > 0.0 {
        if v > -3.0 * nvt {
            let e = f64::min(MAX_EXP, v/nvt).exp();
            let i = i_s * (e - 1.0) + G_MIN * v;
            let g = i_s * e / nvt + G_MIN;
            (i, g)
        } else {
            let arg = 3.0 * nvt / (v * core::f64::consts::E);
            let arg3 = arg * arg * arg;
            let i = -i_s * (1.0 + arg3) + G_MIN * v;
            let g = i_s * 3.0 * arg3 / v + G_MIN;
            (i, g)
        }
    } else {
        (G_MIN * v, G_MIN)
    }
}

#[cfg(target_feature = "neon")]
pub fn calc_ig_x2(v: vec2, nvt: vec2, i_s: vec2) -> (vec2, vec2) {
    unsafe {
        let max_exp = vdupq_n_f64(MAX_EXP);
        let v_div_nvt = vdivq_f64(v, nvt);
        let min = vminq_f64(v_div_nvt, max_exp);
        let e = math::simd::exp_x2(min);
        let one = vdupq_n_f64(1.0);
        let e_m1 = vsubq_f64(e, one);

        let i_gt = vmulq_f64(i_s, e_m1);
        let g_gt = vmulq_f64(i_s, e);
        let g_gt = vdivq_f64(g_gt, nvt);

        let three = vdupq_n_f64(3.0);
        let nvt3 = vmulq_f64(nvt, three);

        let euler = vdupq_n_f64(core::f64::consts::E);
        let v_euler = vmulq_f64(v, euler);
        let arg = vdivq_f64(nvt3, v_euler);
        let arg2 = vmulq_f64(arg, arg);
        let arg3 = vmulq_f64(arg2, arg);

        let neg_is = vnegq_f64(i_s);
        let arg3_p1 = vaddq_f64(arg3, one);
        let i_lt = vmulq_f64(neg_is, arg3_p1);

        let is3 = vmulq_f64(i_s, three);
        let g_lt = vmulq_f64(is3, arg3);
        let g_lt = vdivq_f64(g_lt, v);

        let neg3_nvt = vnegq_f64(nvt3);
        let gt = vcgtq_f64(v, neg3_nvt);
        let i = vbslq_f64(gt, i_gt, i_lt);
        let g = vbslq_f64(gt, g_gt, g_lt);

        (i, g)
    }
}

#[cfg(target_feature = "neon")]
pub(crate) fn calc_ig_x4(v: vec4, nvt: vec4, i_s: vec4) -> (vec4, vec4) {
    let max_exp = unsafe { vdupq_n_f64(MAX_EXP) };
    let v_div_nvt = math::simd::fdiv64_4x4(v, nvt);
    let min = math::simd::fmin64_4x2(v_div_nvt, max_exp);
    let e = math::simd::exp_x4(min);
    let one = unsafe { vdupq_n_f64(1.0) };
    let e_m1 = math::simd::fsub64_4x2(e, one);

    let i_gt = math::simd::fmul64_4x4(i_s, e_m1);
    let g_gt = math::simd::fmul64_4x4(i_s, e);
    let g_gt = math::simd::fdiv64_4x4(g_gt, nvt);

    let three = unsafe { vdupq_n_f64(3.0) };
    let nvt3 = math::simd::fmul64_4x2(nvt, three);

    let euler = unsafe { vdupq_n_f64(core::f64::consts::E) };
    let v_euler = math::simd::fmul64_4x2(v, euler);
    let arg = math::simd::fdiv64_4x4(nvt3, v_euler);
    let arg2 = math::simd::fmul64_4x4(arg, arg);
    let arg3 = math::simd::fmul64_4x4(arg2, arg);

    let neg_is = math::simd::fneg64_x4(i_s);
    let arg3_p1 = math::simd::fadd64_4x2(arg3, one);
    let i_lt = math::simd::fmul64_4x4(neg_is, arg3_p1);

    let is3 = math::simd::fmul64_4x2(i_s, three);
    let g_lt = math::simd::fmul64_4x4(is3, arg3);
    let g_lt = math::simd::fdiv64_4x4(g_lt, v);

    let neg3_nvt = math::simd::fneg64_x4(nvt3);
    let gt = math::simd::fcgt64_4x4(v, neg3_nvt);
    let i = math::simd::fselect64_4x4x4(gt, i_gt, i_lt);
    let g = math::simd::fselect64_4x4x4(gt, g_gt, g_lt);

    (i, g)
}
