#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;
use core::cell::Cell;

#[cfg(target_feature = "neon")]
use math::simd::NeonContainer;

use crate::components::diode::*;
use super::models::Params;
use super::BjtModel;
use super::G_MIN;

pub struct BjtDevices<const N: usize> {
    pub models: [BjtModel; N],
    params: EMParams<N>,
    v_be_crit: [f64; N],
    v_bc_crit: [f64; N],
    v_be_prev: Cell<[f64; N]>,
    v_bc_prev: Cell<[f64; N]>,
}

impl<const N: usize> BjtDevices<N> {
    pub fn new(models: [BjtModel; N]) -> Self {
        let v_be_crit = models.map(|q| q.params().v_be_crit());
        let v_bc_crit = models.map(|q| q.params().v_bc_crit());
        let params = EMParams::new(models);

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

    pub fn calc(&self, v_b: f64, v_c: f64, v_e: f64, idx: usize) -> EMOutput {
        let model = self.models[idx];
        let params = model.params();
        let sign = params.sign();

        let v_be_nodal = v_b - v_e;
        let v_ce_nodal = v_c - v_e;

        let v_be = v_be_nodal * sign;
        let v_bc = v_be - v_ce_nodal * sign;
        let v_be_prev = self.get_v_be_prev_at(idx);
        let v_bc_prev = self.get_v_bc_prev_at(idx);

        let v_be = pnjlim(v_be, v_be_prev, self.v_be_crit[idx], params.vt_nf);
        let v_bc = pnjlim(v_bc, v_bc_prev, self.v_bc_crit[idx], params.vt_nr);

        self.set_v_be_prev(v_be, idx);
        self.set_v_bc_prev(v_bc, idx);

        ebers_moll_inner(params, v_be, v_bc)
    }
}

// =========================================================================
// Ebers-Moll
// =========================================================================

pub struct EMOutput {
    pub ic_eq: f64,
    pub ib_eq: f64,

    /// dIb/dVbe
    pub dib_dvbe: f64,
    /// dIb/dVbc
    pub dib_dvbc: f64,
    /// dIc/dVbe
    pub dic_dvbe: f64,
    /// dIc/dVbc
    pub dic_dvbc: f64,

    pub det_inv: f64,
}

fn ebers_moll_inner(params: &Params, v_be: f64, v_bc: f64) -> EMOutput {
    let sign = params.sign();

    let (i_f, g_be) = super::gp::calc_ig(v_be, params.vt_nf, params.i_s);
    let (i_r, g_bc) = super::gp::calc_ig(v_bc, params.vt_nr, params.i_s);

    let if_bf = i_f * params.beta_f_inv;
    let ir_br = i_r * params.beta_r_inv;

    let i_b = if_bf + ir_br;
    let i_c = (i_f - i_r) - ir_br;

    let dib_dvbe = g_be * params.beta_f_inv + G_MIN;
    let dib_dvbc = g_bc * params.beta_r_inv;
    let dic_dvbe = g_be + G_MIN;
    let dic_dvbc = -(g_bc + dib_dvbc);
    let dib_dvbc = dib_dvbc + G_MIN;

    let det_inv = 1.0 / (dib_dvbe * dic_dvbc - dic_dvbe * dib_dvbc);

    let ic_eq = (i_c - dic_dvbe * v_be - dic_dvbc * v_bc) * sign;
    let ib_eq = (i_b - dib_dvbe * v_be - dib_dvbc * v_bc) * sign;

    EMOutput {
        ic_eq,
        ib_eq,
        dib_dvbe,
        dib_dvbc,
        dic_dvbe,
        dic_dvbc,
        det_inv,
    }
}

// =========================================================================
// Ebers-Moll Simd Params
// =========================================================================

pub struct EMParams<const N: usize> {
    sign: [f64; N],
    i_s: [f64; N],
    beta_f_inv: [f64; N],
    beta_r_inv: [f64; N],
    vt_nf: [f64; N],
    vt_nr: [f64; N],
    // va_f_inv: [f64; N],
}

#[cfg(target_feature = "neon")]
struct NeonParams<T: NeonContainer> {
    sign: T,
    i_s: T,
    beta_f_inv: T,
    beta_r_inv: T,
    vt_nf: T,
    vt_nr: T,
    // va_f_inv: T,
}

impl<const N: usize> EMParams<N> {
    pub fn new(models: [BjtModel; N]) -> Self {
        let mut this = Self {
            sign: [0f64; N],
            i_s: [0f64; N],
            beta_f_inv: [0f64; N],
            beta_r_inv: [0f64; N],
            vt_nf: [0f64; N],
            vt_nr: [0f64; N],
            // va_f_inv: [0f64; N],
        };

        models.iter().enumerate().for_each(|(i, model)| {
            let params = model.params();
            this.sign[i] = model.sign();
            this.i_s[i] = params.i_s;
            this.beta_f_inv[i] = params.beta_f_inv;
            this.beta_r_inv[i] = params.beta_r_inv;
            this.vt_nf[i] = params.vt_nf;
            this.vt_nr[i] = params.vt_nr;
            // this.va_f_inv[i] = params.va_f_inv;
        });

        this
    }

    fn update(&mut self, params: &Params, idx: usize) {
        self.sign[idx] = params.sign();
        self.i_s[idx] = params.i_s;
        self.beta_f_inv[idx] = params.beta_f_inv;
        self.beta_r_inv[idx] = params.beta_r_inv;
        self.vt_nf[idx] = params.vt_nf;
        self.vt_nr[idx] = params.vt_nr;
        // self.va_f_inv[idx] = params.va_f_inv;
    }

    fn as_neon_params<T: NeonContainer>(&self) -> NeonParams<T> {
        NeonParams {
            sign: T::load_slice(&self.sign),
            i_s: T::load_slice(&self.i_s),
            beta_f_inv: T::load_slice(&self.beta_f_inv),
            beta_r_inv: T::load_slice(&self.beta_r_inv),
            vt_nf: T::load_slice(&self.vt_nf),
            vt_nr: T::load_slice(&self.vt_nr),
            // va_f_inv: T::load_slice(&self.va_f_inv),
        }
    }
}

// =========================================================================
// Simd Ebers-Moll
// =========================================================================

pub struct SimdEMOutput<const N: usize> {
    pub ic_eq: [f64; N],
    pub ib_eq: [f64; N],

    /// dIb/dVbe
    pub dib_dvbe: [f64; N],
    /// dIb/dVbc
    pub dib_dvbc: [f64; N],
    /// dIc/dVbe
    pub dic_dvbe: [f64; N],
    /// dIc/dVbc
    pub dic_dvbc: [f64; N],

    pub det_inv: [f64; N],
}

#[cfg(target_feature = "neon")]
impl BjtDevices<4> {
    #[inline(always)]
    pub fn calc_x4(
        &self,
        v_b: [f64; 4],
        v_c: [f64; 4],
        v_e: [f64; 4],
    ) -> SimdEMOutput<4> {
        unsafe {
            let params = self.params.as_neon_params();

            let v_b_vec = vld1q_f64_x2(v_b.as_ptr());
            let v_c_vec = vld1q_f64_x2(v_c.as_ptr());
            let v_e_vec = vld1q_f64_x2(v_e.as_ptr());

            let v_be_nodal = math::simd::fsub64_4x4(v_b_vec, v_e_vec);
            let v_ce_nodal = math::simd::fsub64_4x4(v_c_vec, v_e_vec);
            let v_be = math::simd::fmul64_4x4(v_be_nodal, params.sign);
            let v_bc = math::simd::fms64_4x4x4(v_be, v_ce_nodal, params.sign);

            let v_be_crit = vld1q_f64_x2(self.v_be_crit.as_ptr());
            let v_bc_crit = vld1q_f64_x2(self.v_bc_crit.as_ptr());
            let v_be_prev = self.v_be_prev_ptr();
            let v_bc_prev = self.v_bc_prev_ptr();

            let v_be = simd_pnjlim_x4(v_be, vld1q_f64_x2(v_be_prev), v_be_crit, params.vt_nf);
            let v_bc = simd_pnjlim_x4(v_bc, vld1q_f64_x2(v_bc_prev), v_bc_crit, params.vt_nr);

            vst1q_f64_x2(v_be_prev, v_be);
            vst1q_f64_x2(v_bc_prev, v_bc);

            simd_x4(params, v_be, v_bc)
        }
    }
}

#[cfg(target_feature = "neon")]
fn simd_x4(
    params: NeonParams<float64x2x2_t>,
    v_be: float64x2x2_t,
    v_bc: float64x2x2_t,
) -> SimdEMOutput<4> {
    let gmin = unsafe { vdupq_n_f64(G_MIN) };

    // let (i_f, g_be) = simd_calc_i_g_x4(v_be, params.vt_nf, params.i_s);
    // let (i_r, g_bc) = simd_calc_i_g_x4(v_bc, params.vt_nr, params.i_s);
    let (i_f, g_be) = super::gp::calc_ig_x4(v_be, params.vt_nf, params.i_s);
    let (i_r, g_bc) = super::gp::calc_ig_x4(v_bc, params.vt_nr, params.i_s);

    let if_bf = math::simd::fmul64_4x4(i_f, params.beta_f_inv);
    let ir_br = math::simd::fmul64_4x4(i_r, params.beta_r_inv);

    let i_b = math::simd::fadd64_4x4(if_bf, ir_br);
    let delta = math::simd::fsub64_4x4(i_f, i_r);
    let i_c = math::simd::fsub64_4x4(delta, ir_br);

    let dib_dvbe = math::simd::fma64_2x4x4(gmin, g_be, params.beta_f_inv);
    let dib_dvbc = math::simd::fmul64_4x4(g_bc, params.beta_r_inv);
    let dic_dvbc = math::simd::fadd64_4x4(g_bc, dib_dvbc);
    let dic_dvbc = math::simd::fneg64_x4(dic_dvbc);
    let dib_dvbc = math::simd::fadd64_4x2(dib_dvbc, gmin);
    let dic_dvbe = math::simd::fadd64_4x2(g_be, gmin);

    let diag = math::simd::fmul64_4x4(dib_dvbe, dic_dvbc);
    let det = math::simd::fms64_4x4x4(diag, dic_dvbe, dib_dvbc);
    let det_inv = math::simd::finv64_x4(det);

    let ic_eq0 = math::simd::fms64_4x4x4(i_c, dic_dvbe, v_be);
    let ic_eq = math::simd::fms64_4x4x4(ic_eq0, dic_dvbc, v_bc);
    let ic_eq = math::simd::fmul64_4x4(params.sign, ic_eq);

    let ib_eq0 = math::simd::fms64_4x4x4(i_b, dib_dvbe, v_be);
    let ib_eq = math::simd::fms64_4x4x4(ib_eq0, dib_dvbc, v_bc);
    let ib_eq = math::simd::fmul64_4x4(params.sign, ib_eq);

    SimdEMOutput {
        ic_eq: math::simd::ftransmute64_x4(ic_eq),
        ib_eq: math::simd::ftransmute64_x4(ib_eq),
        dib_dvbe: math::simd::ftransmute64_x4(dib_dvbe),
        dib_dvbc: math::simd::ftransmute64_x4(dib_dvbc),
        dic_dvbe: math::simd::ftransmute64_x4(dic_dvbe),
        dic_dvbc: math::simd::ftransmute64_x4(dic_dvbc),
        det_inv: math::simd::ftransmute64_x4(det_inv),
    }
}

#[cfg(target_feature = "neon")]
impl BjtDevices<6> {
    pub fn calc_x6(
        devices: &BjtDevices<6>,
        params: &EMParams<6>,
        v_b: [f64; 6],
        v_c: [f64; 6],
        v_e: [f64; 6],
    ) -> SimdEMOutput<6> {
        unsafe {
            let params = params.as_neon_params();

            let v_b_vec = vld1q_f64_x3(v_b.as_ptr());
            let v_c_vec = vld1q_f64_x3(v_c.as_ptr());
            let v_e_vec = vld1q_f64_x3(v_e.as_ptr());

            let v_be_nodal = math::simd::fsub64_6x6(v_b_vec, v_e_vec);
            let v_ce_nodal = math::simd::fsub64_6x6(v_c_vec, v_e_vec);
            let v_be_prev = devices.v_be_prev_ptr();
            let v_bc_prev = devices.v_bc_prev_ptr();
            let v_be_crit = vld1q_f64_x3(devices.v_be_crit.as_ptr());
            let v_bc_crit = vld1q_f64_x3(devices.v_bc_crit.as_ptr());

            let v_be = math::simd::fmul64_6x6(v_be_nodal, params.sign);
            let v_bc = math::simd::fms64_6x6x6(v_be, v_ce_nodal, params.sign);
            let v_be = simd_pnjlim_x6(v_be, vld1q_f64_x3(v_be_prev), v_be_crit, params.vt_nf);
            let v_bc = simd_pnjlim_x6(v_bc, vld1q_f64_x3(v_bc_prev), v_bc_crit, params.vt_nr);

            vst1q_f64_x3(v_be_prev, v_be);
            vst1q_f64_x3(v_bc_prev, v_bc);

            simd_x6(params, v_be, v_bc)
        }
    }
}

#[cfg(target_feature = "neon")]
fn simd_x6(
    params: NeonParams<float64x2x3_t>,
    v_be: float64x2x3_t,
    v_bc: float64x2x3_t,
) -> SimdEMOutput<6> {
    let one = unsafe { vdupq_n_f64(1.0) };
    let gmin = unsafe { vdupq_n_f64(G_MIN) };

    let (i_f, g_be) = simd_calc_i_g_x6(v_be, params.vt_nf, params.i_s);
    let (i_r, g_bc) = simd_calc_i_g_x6(v_bc, params.vt_nr, params.i_s);

    let if_bf = math::simd::fmul64_6x6(i_f, params.beta_f_inv);
    let ir_br = math::simd::fmul64_6x6(i_r, params.beta_r_inv);

    let i_b = math::simd::fadd64_6x6(if_bf, ir_br);
    let delta = math::simd::fsub64_6x6(i_f, i_r);
    let i_c = math::simd::fsub64_6x6(delta, ir_br);

    let dib_dvbe = math::simd::fma64_2x6x6(gmin, g_be, params.beta_f_inv);
    let dib_dvbc = math::simd::fmul64_6x6(g_bc, params.beta_r_inv);
    let dic_dvbc = math::simd::fadd64_6x6(g_bc, dib_dvbc);
    let dic_dvbc = math::simd::fneg64_x6(dic_dvbc);

    let dib_dvbc = math::simd::fadd64_6x2(dib_dvbc, gmin);
    let dic_dvbe = math::simd::fadd64_6x2(g_be, gmin);

    let diag = math::simd::fmul64_6x6(dib_dvbe, dic_dvbc);
    let det = math::simd::fms64_6x6x6(diag, dic_dvbe, dib_dvbc);
    let det_inv = math::simd::fdiv64_2x6(one, det);

    let ic_eq0 = math::simd::fms64_6x6x6(i_c, dic_dvbe, v_be);
    let ic_eq = math::simd::fms64_6x6x6(ic_eq0, dic_dvbc, v_bc);
    let ic_eq = math::simd::fmul64_6x6(params.sign, ic_eq);

    let ib_eq0 = math::simd::fms64_6x6x6(i_b, dib_dvbe, v_be);
    let ib_eq = math::simd::fms64_6x6x6(ib_eq0, dib_dvbc, v_bc);
    let ib_eq = math::simd::fmul64_6x6(params.sign, ib_eq);

    SimdEMOutput {
        ic_eq: math::simd::ftransmute64_x6(ic_eq),
        ib_eq: math::simd::ftransmute64_x6(ib_eq),
        dib_dvbe: math::simd::ftransmute64_x6(dib_dvbe),
        dib_dvbc: math::simd::ftransmute64_x6(dib_dvbc),
        dic_dvbe: math::simd::ftransmute64_x6(dic_dvbe),
        dic_dvbc: math::simd::ftransmute64_x6(dic_dvbc),
        det_inv: math::simd::ftransmute64_x6(det_inv),
    }
}
