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

    pub fn calc(&self, v_b: f64, v_c: f64, v_e: f64, idx: usize) -> GPOutput {
        let model = self.models[idx];
        let params = model.params();
        let sign = params.sign();

        let v_be = (v_b - v_e) * sign;
        let v_ce = (v_c - v_e) * sign;
        let v_bc = v_be - v_ce;

        let v_be_prev = self.get_v_be_prev_at(idx);
        let v_bc_prev = self.get_v_bc_prev_at(idx);
        let v_be = pnjlim(v_be, v_be_prev, self.v_be_crit[idx], params.vt_nf);
        let v_bc = pnjlim(v_bc, v_bc_prev, self.v_bc_crit[idx], params.vt_nr);

        self.set_v_be_prev(v_be, idx);
        self.set_v_bc_prev(v_bc, idx);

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

    let (i_f, g_if) = calc_i_g(v_be, params.vt_nf, params.i_s);
    let (i_r, g_ir) = calc_i_g(v_bc, params.vt_nr, params.i_s);

    let q1 = 1.0 / (1.0 - v_bc * params.va_f_inv - v_be * params.va_r_inv).max(G_MIN);
    let q2 = i_f * params.ikf_inv + i_r * params.ikr_inv;
    let sqrt = (q2.mul_add(4.0, 1.0)).max(G_MIN).sqrt();
    let qb = q1 * 0.5 * (1.0 + sqrt);
    let qb_inv = 1.0 / qb;

    let dqb_dvbe = q1 * (qb * params.va_r_inv + g_if * params.ikf_inv / sqrt);
    let dqb_dvbc = q1 * (qb * params.va_f_inv + g_ir * params.ikr_inv / sqrt);

    let i_t = (i_f - i_r) * qb_inv;

    // let g_bei = g_if * params.beta_f_inv;
    // let g_bci = g_ir * params.beta_r_inv;

    let (i_ben, g_ben) = calc_i_g(v_be, params.vt_ne, params.is_be);
    let (i_bcn, g_bcn) = calc_i_g(v_bc, params.vt_nc, params.is_bc);

    let i_ben = i_ben + v_be * G_MIN;
    let g_ben = g_ben + G_MIN;
    let i_bcn = i_bcn + v_bc * G_MIN;
    let g_bcn = g_bcn + G_MIN;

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

    /// dIbc/dV_bc
    pub gmu: [f64; N],
    /// dIbe/dV_be
    pub gpi: [f64; N],
    /// dIt/dVce
    pub go: [f64; N],
    /// dIt/dVbe
    pub gm: [f64; N],

    // pub rbb: [f64; N],
}

#[cfg(target_feature = "neon")]
impl BjtDevices<4> {
    pub fn calc_x4(&self, v_b: [f64; 4], v_c: [f64; 4], v_e: [f64; 4]) -> SimdGPOutput<4> {
        unsafe {
            let params = self.params.as_neon_params();

            let v_b_vec = vld1q_f64_x2(v_b.as_ptr());
            let v_c_vec = vld1q_f64_x2(v_c.as_ptr());
            let v_e_vec = vld1q_f64_x2(v_e.as_ptr());

            let v_be_prev = self.v_be_prev_ptr();
            let v_bc_prev = self.v_bc_prev_ptr();

            let v_be_nodal = math::simd::fsub64_4x4(v_b_vec, v_e_vec);
            let v_ce_nodal = math::simd::fsub64_4x4(v_c_vec, v_e_vec);

            let v_be = math::simd::fmul64_4x4(params.sign, v_be_nodal);
            let v_ce = math::simd::fmul64_4x4(params.sign, v_ce_nodal);
            let v_bc = math::simd::fsub64_4x4(v_be, v_ce);

            let v_be_crit = vld1q_f64_x2(self.v_be_crit.as_ptr());
            let v_bc_crit = vld1q_f64_x2(self.v_bc_crit.as_ptr());

            let v_be = simd_pnjlim_x4(v_be, vld1q_f64_x2(v_be_prev), v_be_crit, params.vt_nf);
            let v_bc = simd_pnjlim_x4(v_bc, vld1q_f64_x2(v_bc_prev), v_bc_crit, params.vt_nr);

            vst1q_f64_x2(v_be_prev, v_be);
            vst1q_f64_x2(v_bc_prev, v_bc);

            simd_x4_inner(params, v_be, v_ce, v_bc)
        }
    }
}

#[cfg(target_feature = "neon")]
fn simd_x4_inner(
    params: NeonGP<float64x2x2_t>,
    v_be: float64x2x2_t,
    v_ce: float64x2x2_t,
    v_bc: float64x2x2_t,
) -> SimdGPOutput<4> {
    unsafe {
        let half = vdupq_n_f64(0.5);
        let one = vdupq_n_f64(1.0);
        let four = vdupq_n_f64(4.0);
        let g_min = vdupq_n_f64(G_MIN); // 1e-12

        let (i_f, g_if) = simd_calc_i_g_x4(v_be, params.vt_nf, params.i_s);
        let (i_r, g_ir) = simd_calc_i_g_x4(v_bc, params.vt_nr, params.i_s);

        let vbe_var = math::simd::fmul64_4x4(v_be, params.va_r_inv);
        let one_minus_vbc_vaf = math::simd::fms64_2x4x4(one, v_bc, params.va_f_inv);
        let denom = math::simd::fsub64_4x4(one_minus_vbc_vaf, vbe_var);
        let denom_safe = math::simd::fmax64_4x2(denom, g_min);

        let q_1 = math::simd::fdiv64_2x4(one, denom_safe);
        let ir_ikr = math::simd::fmul64_4x4(i_r, params.ikr_inv);
        let q_2 = math::simd::fma64_4x4x4(ir_ikr, i_f, params.ikf_inv);

        let one_q2_four = math::simd::fma64_2x4x2(one, q_2, four);
        let one_q2_four = math::simd::fmax64_4x2(one_q2_four, g_min);
        let sqrt = math::simd::fsqrt64_x4(one_q2_four);
        let q1_half = math::simd::fmul64_4x2(q_1, half);
        let one_plus_sqrt = math::simd::fadd64_4x2(sqrt, one);
        let qb = math::simd::fmul64_4x4(q1_half, one_plus_sqrt);
        let qb_inv = math::simd::finv64_x4(qb);

        let delta = math::simd::fsub64_4x4(i_f, i_r);
        let i_t = math::simd::fmul64_4x4(delta, qb_inv);

        let (i_ben, g_ben) = simd_calc_i_g_x4(v_be, params.vt_ne, params.is_be);
        let (i_bcn, g_bcn) = simd_calc_i_g_x4(v_bc, params.vt_nc, params.is_bc);

        let i_ben = math::simd::fma64_4x4x2(i_ben, v_be, g_min);
        let g_ben = math::simd::fadd64_4x2(g_ben, g_min);
        let i_bcn = math::simd::fma64_4x4x2(i_bcn, v_bc, g_min);
        let g_bcn = math::simd::fadd64_4x2(g_bcn, g_min);

        let i_be = math::simd::fma64_4x4x4(i_ben, i_f, params.beta_f_inv);
        let gpi = math::simd::fma64_4x4x4(g_ben, g_if, params.beta_f_inv);

        let i_bc = math::simd::fma64_4x4x4(i_bcn, i_r, params.beta_r_inv);
        let gmu = math::simd::fma64_4x4x4(g_bcn, g_ir, params.beta_r_inv);

        let gif_ikf_inv = math::simd::fmul64_4x4(g_if, params.ikf_inv);
        let gif_ikf_sqrt = math::simd::fdiv64_4x4(gif_ikf_inv, sqrt);
        let rhs_1 = math::simd::fma64_4x4x4(gif_ikf_sqrt, qb, params.va_r_inv);

        let gir_ikr_inv = math::simd::fmul64_4x4(g_ir, params.ikr_inv);
        let gir_ikr_sqrt = math::simd::fdiv64_4x4(gir_ikr_inv, sqrt);
        let rhs_2 = math::simd::fma64_4x4x4(gir_ikr_sqrt, qb, params.va_f_inv);

        let dqb_dvbe = math::simd::fmul64_4x4(q_1, rhs_1);
        let dqb_dvbc = math::simd::fmul64_4x4(q_1, rhs_2);

        let gir_plus_it_dqb_dvbc = math::simd::fma64_4x4x4(g_ir, i_t, dqb_dvbc);
        let gif_minus_it_dqb_dvbe = math::simd::fms64_4x4x4(g_if, i_t, dqb_dvbe);
        let lhs = math::simd::fmul64_4x4(gif_minus_it_dqb_dvbe, qb_inv);

        let go = math::simd::fmul64_4x4(gir_plus_it_dqb_dvbc, qb_inv);
        let gm = math::simd::fsub64_4x4(lhs, go);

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
