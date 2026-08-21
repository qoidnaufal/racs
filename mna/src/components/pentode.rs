#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;
#[cfg(target_feature = "neon")]
use math::simd::NeonContainer;

pub struct ValveDevices<const N: usize> {
    pub models: [ValveModel; N],
    params: PentodeParams<N>,
}

impl<const N: usize> ValveDevices<N> {
    pub fn new(models: [ValveModel; N]) -> Self {
        Self {
            models,
            params: PentodeParams::new(models),
        }
    }

    pub fn koren(&self, v_g: f64, v_s: f64, v_p: f64, v_k: f64, idx: usize) -> PentodeOutput {
        self.models[idx].params().calc(v_g - v_k, v_s - v_k, v_p - v_k)
    }
}

// =========================================================================
// Valve Models
// =========================================================================

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ValveModel {
    GC6L6,
    KT88,
    EL34,
    EL84,
}

impl ValveModel {
    #[inline]
    const fn params<'a>(self) -> &'a Params {
        match self {
            ValveModel::GC6L6 => &Params::GC6L6,
            ValveModel::KT88 => &Params::KT88,
            ValveModel::EL34 => &Params::EL34,
            ValveModel::EL84 => &Params::EL84,
        }
    }

    #[inline]
    pub fn koren(&self, v_gk: f64, v_sk: f64, v_pk: f64) -> PentodeOutput {
        self.params().calc(v_gk, v_sk, v_pk)
    }

    pub const fn cgk(self) -> f64 {
        match self {
            ValveModel::GC6L6 => 14e-12,
            ValveModel::KT88 => todo!(),
            ValveModel::EL34 => 15e-12,
            ValveModel::EL84 => todo!(),
        }
    }

    pub const fn cag(self) -> f64 {
        match self {
            ValveModel::GC6L6 => 0.85e-12,
            ValveModel::KT88 => todo!(),
            ValveModel::EL34 => 1e-12,
            ValveModel::EL84 => todo!(),
        }
    }

    pub const fn cak(self) -> f64 {
        match self {
            ValveModel::GC6L6 => 12e-12,
            ValveModel::EL34 => 8e-12,
            ValveModel::KT88 => todo!(),
            ValveModel::EL84 => todo!(),
        }
    }
}

// =========================================================================
// Params
// =========================================================================

pub struct Params {
    // pub mu: f64,
    pub mu_inv: f64,
    pub ex: f64,
    pub frac2_kg1: f64,
    pub kg2_inv: f64,
    pub kp: f64,
    pub kvb: f64,
    pub kvb_sq: f64,
}

impl Params {
    pub const GC6L6: Self = Self {
        // mu: 8.7,
        mu_inv: 1.0 / 8.7,
        ex: 1.35,
        frac2_kg1: 2.0 / 1460.0,
        kg2_inv: 1.0 / 4500.0,
        kp: 48.0,
        kvb: 12.0,
        kvb_sq: 12.0 * 12.0,
    };

    pub const KT88: Self = Self {
        // mu: 8.8,
        mu_inv: 1.0 / 8.8,
        ex: 1.35,
        frac2_kg1: 2.0 / 730.0,
        kg2_inv: 1.0 / 4200.0,
        kp: 32.0,
        kvb: 16.0,
        kvb_sq: 16.0 * 16.0,
    };

    pub const EL34: Params = Params {
        // mu: 11.0,
        mu_inv: 1.0 / 11.0,
        ex: 1.35,
        frac2_kg1: 2.0 / 650.0,
        kg2_inv: 1.0 / 4200.0,
        kp: 60.0,
        kvb: 24.0,
        kvb_sq: 24.0 * 24.0,
    };

    pub const EL84: Params = Params {
        // mu: 16.0,
        mu_inv: 1.0 / 16.0,
        ex: 1.35,
        frac2_kg1: 2.0 / 570.0,
        kg2_inv: 1.0 / 4200.0,
        kp: 50.0,
        kvb: 24.0,
        kvb_sq: 24.0 * 24.0,
    };
}

pub struct PentodeOutput {
    /// Grid current
    pub ig_eq: f64,
    /// Screen current
    pub is_eq: f64,
    /// Plate current
    pub ip_eq: f64,
    /// dIg/dVgk
    pub g_grid: f64,
    /// dIs/dVgk
    pub g_sg: f64,
    /// dIs/dVsk
    pub g_screen: f64,
    /// dIp/dVgk
    pub g_m1: f64,
    /// dIp/dVsk
    pub g_m2: f64,
    /// dIp/dVpk
    pub g_plate: f64,
}

const V_LAMBDA: f64 = 13.0;
const RG1: f64 = 6e3;
const KN: f64 = 3.0;
const COND_GT: f64 = V_LAMBDA + KN;
const COND_LT: f64 = V_LAMBDA - KN;
const RG1_INV: f64 = 1.0 / RG1;

const A: f64 = 1.0 / (4.0 * KN * RG1);
const B: f64 = (KN - V_LAMBDA) / (2.0 * KN * RG1);
const C: f64 = -A * (V_LAMBDA - KN) * (V_LAMBDA - KN) - B * (V_LAMBDA - KN);

impl Params {
    /// Koren model
    #[inline]
    pub fn calc(&self, v_gk: f64, v_sk: f64, v_pk: f64) -> PentodeOutput {
        let vsk_positive = v_sk > 0.0;
        let v_sk_safe = v_sk.max(1e-12);
        let v_eff = v_gk / v_sk_safe;

        let arg = self.kp * (self.mu_inv + v_eff);
        let (ln1p, sigmoid) = math::softplus_sigmoid(arg, super::diode::EXP_LIMIT);
        let ln1p_kp = ln1p / self.kp;
        let e1 = v_sk_safe * ln1p_kp;

        // =================================================================
        
        let mut i_p = 0.0;
        let mut g_plate = 0.0;
        let mut g_m1 = 0.0;
        let mut g_m2 = 0.0;

        if e1 > 0.0 {
            let e1px = e1.powf(self.ex);
            let e1px_frac2_kg1 = e1px * self.frac2_kg1;
            let arctan = (v_pk / self.kvb).atan();

            i_p = e1px_frac2_kg1 * arctan;

            let g_base = self.ex * i_p / e1;
            let de1_dvs = ln1p_kp - sigmoid * v_eff;

            g_plate = e1px_frac2_kg1 * self.kvb / v_pk.mul_add(v_pk, self.kvb_sq);
            g_m1 = g_base * sigmoid;
            g_m2 = g_base * de1_dvs * vsk_positive as u8 as f64;
        }

        // =================================================================

        let mut i_s = 0.0;
        let mut g_screen = 0.0;
        let mut g_sg = 0.0;

        let screen_arg = v_sk.mul_add(self.mu_inv, v_gk);
        if screen_arg > 0.0 && vsk_positive {
            i_s = screen_arg.powf(self.ex) * self.kg2_inv;
            g_sg = self.ex * i_s / screen_arg;
            g_screen = g_sg * self.mu_inv;
        }

        // =================================================================

        let (i_g, g_grid) = if v_gk < COND_LT {
            (0.0, 0.0)
        } else if v_gk > COND_GT {
            let i_g = (v_gk - V_LAMBDA) / RG1;
            let dig_dvgk = RG1_INV;
            (i_g, dig_dvgk)
        } else {
            let a_vgk = A * v_gk;
            let i_g = a_vgk.mul_add(v_gk, v_gk.mul_add(B, C));
            let dig_dvgk = 2f64.mul_add(a_vgk, B);
            (i_g, dig_dvgk)
        };

        // =================================================================

        let ig_eq = i_g - g_grid * v_gk;
        let ip_eq = i_p - g_plate.mul_add(v_pk, g_m1.mul_add(v_gk, g_m2 * v_sk));
        let is_eq = i_s - g_screen.mul_add(v_sk, g_sg * v_gk);

        PentodeOutput {
            ig_eq,
            is_eq,
            ip_eq,
            g_grid: g_grid.max(1e-12),
            g_screen: g_screen.max(1e-12),
            g_sg: g_sg.max(1e-12),
            g_plate: g_plate.max(1e-12),
            g_m1: g_m1.max(1e-12),
            g_m2: g_m2.max(1e-12),
        }
    }
}

// =========================================================================
// Simd
// =========================================================================

pub struct PentodeParams<const N: usize> {
    // pub mu: [f64; N],
    pub mu_inv: [f64; N],
    pub ex: [f64; N],
    pub frac2_kg1: [f64; N],
    pub kg2_inv: [f64; N],
    pub kp: [f64; N],
    pub kvb: [f64; N],
    pub kvb_sq: [f64; N],
}

impl<const N: usize> PentodeParams<N> {
    const INIT: Self = Self {
        mu_inv: [0f64; N],
        ex: [0f64; N],
        frac2_kg1: [0f64; N],
        kg2_inv: [0f64; N],
        kp: [0f64; N],
        kvb: [0f64; N],
        kvb_sq: [0f64; N],
    };

    pub fn new(models: [ValveModel; N]) -> Self {
        let mut this = Self::INIT;
        models.iter().enumerate().for_each(|(i, model)| {
            let params = model.params();
            this.mu_inv[i] = params.mu_inv;
            this.ex[i] = params.ex;
            this.frac2_kg1[i] = params.frac2_kg1;
            this.kg2_inv[i] = params.kg2_inv;
            this.kp[i] = params.kp;
            this.kvb[i] = params.kvb;
            this.kvb_sq[i] = params.kvb_sq;
        });
        this
    }

    #[cfg(target_feature = "neon")]
    fn as_neon_params<T: NeonContainer>(&self) -> NeonParams<T> {
        NeonParams {
            mu_inv: T::load_slice(&self.mu_inv),
            ex: T::load_slice(&self.ex),
            frac2_kg1: T::load_slice(&self.frac2_kg1),
            kg2_inv: T::load_slice(&self.kg2_inv),
            kp: T::load_slice(&self.kp),
            kvb: T::load_slice(&self.kvb),
            kvb_sq: T::load_slice(&self.kvb_sq),
        }
    }
}

#[cfg(target_feature = "neon")]
pub struct NeonParams<T: NeonContainer> {
    pub mu_inv: T,
    pub ex: T,
    pub frac2_kg1: T,
    pub kg2_inv: T,
    pub kp: T,
    pub kvb: T,
    pub kvb_sq: T,
}

pub struct SimdPentodeOutput<const N: usize> {
    pub ig_eq: [f64; N],
    /// Screen current
    pub is_eq: [f64; N],
    /// Plate current
    pub ip_eq: [f64; N],
    /// dIg/dVgk
    pub g_grid: [f64; N],
    /// dIs/dVsk
    pub g_screen: [f64; N],
    /// dIs/dVgk
    pub g_sg: [f64; N],
    /// dIp/dVpk
    pub g_plate: [f64; N],
    /// dIp/dVgk
    pub g_m1: [f64; N],
    /// dIp/dVsk
    pub g_m2: [f64; N],
}

#[cfg(target_feature = "neon")]
impl SimdPentodeOutput<4> {
    #[inline]
    pub fn calc_x4(
        devices: &ValveDevices<4>,
        v_g: *const f64,
        v_s: *const f64,
        v_p: *const f64,
        v_k: *const f64,
    ) -> Self {
        let v_g = unsafe { vld1q_f64_x2(v_g) };
        let v_s = unsafe { vld1q_f64_x2(v_s) };
        let v_p = unsafe { vld1q_f64_x2(v_p) };
        let v_k = unsafe { vld1q_f64_x2(v_k) };
        Self::calc_x4_inner(
            devices.params.as_neon_params(),
            math::simd::fsub64_4x4(v_g, v_k),
            math::simd::fsub64_4x4(v_s, v_k),
            math::simd::fsub64_4x4(v_p, v_k),
        )
    }

    #[inline]
    fn calc_x4_inner(
        params: NeonParams<float64x2x2_t>,
        v_gk: float64x2x2_t,
        v_sk: float64x2x2_t,
        v_pk: float64x2x2_t,
    ) -> Self {
        let two = unsafe { vdupq_n_f64(2.0) };
        let zero = unsafe { vdupq_n_f64(0.0) };
        let guard = unsafe { vdupq_n_f64(1e-12) };

        let v_sk_safe = math::simd::fmax64_4x2(v_sk, guard);
        let v_eff = math::simd::fdiv64_4x4(v_gk, v_sk_safe);

        let mu_veff = math::simd::fadd64_4x4(params.mu_inv, v_eff);
        let arg = math::simd::fmul64_4x4(params.kp, mu_veff);
        let (ln1p, de1_dvg) = math::simd::softplus_sigmoid_x4(arg, guard, super::diode::EXP_LIMIT);
        let ln1p_kp = math::simd::fdiv64_4x4(ln1p, params.kp);
        let e1 = math::simd::fmul64_4x4(v_sk_safe, ln1p_kp);
        let mask = math::simd::fcgt64_4x2(e1, zero);

        // =================================================================

        let e1px = math::simd::powf_4x4(e1, params.ex);
        let e1px = math::simd::fselect64_4x4x2(mask, e1px, zero);
        let e1px_frac2_kg1 = math::simd::fmul64_4x4(e1px, params.frac2_kg1);
        let vpk_kvb = math::simd::fdiv64_4x4(v_pk, params.kvb);
        let arctan = math::simd::atanf64_x4(vpk_kvb);
        let de1_dvs = math::simd::fms64_4x4x4(ln1p_kp, de1_dvg, v_eff);

        let i_p = math::simd::fmul64_4x4(e1px_frac2_kg1, arctan);

        let e1_safe = math::simd::fmax64_4x2(e1, guard);
        let ipex = math::simd::fmul64_4x4(i_p, params.ex);
        let ipex_e1 = math::simd::fdiv64_4x4(ipex, e1_safe);
        let gm_base = math::simd::fselect64_4x4x2(mask, ipex_e1, zero);

        let e1pxkg1_kvb = math::simd::fmul64_4x4(e1px_frac2_kg1, params.kvb);
        let vpksq_kvbsq = math::simd::fma64_4x4x4(params.kvb_sq, v_pk, v_pk);
        let g_plate = math::simd::fdiv64_4x4(e1pxkg1_kvb, vpksq_kvbsq);

        let g_m1 = math::simd::fmul64_4x4(gm_base, de1_dvg);
        let vsk_positive = math::simd::fcgt64_4x2(v_sk, zero);
        let g_de1_dvs = math::simd::fmul64_4x4(gm_base, de1_dvs);
        let g_m2 = math::simd::fselect64_4x4x2(vsk_positive, g_de1_dvs, zero);

        // =================================================================

        let screen_arg = math::simd::fma64_4x4x4(v_gk, v_sk, params.mu_inv);
        let screen_mask = math::simd::fcgt64_4x2(screen_arg, zero);
        let screen_mask = math::simd::uand64_4x4(screen_mask, vsk_positive);

        let screen_arg_safe = math::simd::fmax64_4x2(screen_arg, guard);
        let sapex = math::simd::powf_4x4(screen_arg_safe, params.ex);
        let sapex_kg2 = math::simd::fmul64_4x4(sapex, params.kg2_inv);
        let i_s = math::simd::fselect64_4x4x2(screen_mask, sapex_kg2, zero);

        let ex_is = math::simd::fmul64_4x4(params.ex, i_s);
        let exis_sa = math::simd::fdiv64_4x4(ex_is, screen_arg_safe);
        let g_sg = math::simd::fselect64_4x4x2(screen_mask, exis_sa, zero);
        let g_screen = math::simd::fmul64_4x4(g_sg, params.mu_inv);

        // =================================================================

        let lt_mask = math::simd::fclt64_4x2(v_gk, float64x2_t::dup_f64(COND_LT));
        let gt_mask = math::simd::fcgt64_4x2(v_gk, float64x2_t::dup_f64(COND_GT));

        let a_vgk = math::simd::fmul64_4x2(v_gk, float64x2_t::dup_f64(A));
        let b = float64x2_t::dup_f64(B);

        let vgkb_c = math::simd::fma64_2x4x2(float64x2_t::dup_f64(C), v_gk, b);
        let vgk_sub_lambda = math::simd::fsub64_4x2(v_gk, float64x2_t::dup_f64(V_LAMBDA));
        let vgk_sub_lambda_rg1 = math::simd::fdiv64_4x2(vgk_sub_lambda, float64x2_t::dup_f64(RG1));
        let poly = math::simd::fma64_4x4x4(vgkb_c, a_vgk, v_gk);

        let i_g0 = math::simd::fselect64_4x4x4(lt_mask, float64x2x2_t(zero, zero), poly);
        let i_g = math::simd::fselect64_4x4x4(gt_mask, vgk_sub_lambda_rg1, i_g0);

        let avgk2_b = math::simd::fma64_2x4x2(b, a_vgk, two);
        let g_grid = math::simd::fselect64_4x4x4(lt_mask, float64x2x2_t(zero, zero), avgk2_b);
        let g_grid = math::simd::fselect64_4x4x4(gt_mask, float64x2x2_t::dup_f64(RG1_INV), g_grid);

        // =================================================================

        let p1 = math::simd::fmul64_4x4(g_m2, v_sk);
        let p2 = math::simd::fmul64_4x4(g_plate, v_pk);
        let p3 = math::simd::fadd64_4x4(p1, p2);
        let p4 = math::simd::fma64_4x4x4(p3, g_m1, v_gk);
        let ip_eq = math::simd::fsub64_4x4(i_p, p4);

        let s1 = math::simd::fmul64_4x4(g_sg, v_gk);
        let s2 = math::simd::fma64_4x4x4(s1, g_screen, v_sk);
        let is_eq = math::simd::fsub64_4x4(i_s, s2);

        let ig_eq = math::simd::fms64_4x4x4(i_g, g_grid, v_gk);

        Self {
            ig_eq: math::simd::ftransmute64_x4(ig_eq),
            is_eq: math::simd::ftransmute64_x4(is_eq),
            ip_eq: math::simd::ftransmute64_x4(ip_eq),
            g_grid: math::simd::ftransmute64_x4(math::simd::fmax64_4x2(g_grid, guard)),
            g_screen: math::simd::ftransmute64_x4(math::simd::fmax64_4x2(g_screen, guard)),
            g_sg: math::simd::ftransmute64_x4(math::simd::fmax64_4x2(g_sg, guard)),
            g_plate: math::simd::ftransmute64_x4(math::simd::fmax64_4x2(g_plate, guard)),
            g_m1: math::simd::ftransmute64_x4(math::simd::fmax64_4x2(g_m1, guard)),
            g_m2: math::simd::ftransmute64_x4(math::simd::fmax64_4x2(g_m2, guard)),
        }
    }
}
