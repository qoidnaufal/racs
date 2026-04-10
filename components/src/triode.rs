//! # Model
//! The triode being modeled is the 12ax7, using Dempwolf-Zolzer's model
//! based on the following equations:
//!
//! ### Smoothing function
//! h(x) = log(1 + e^(C*x)) * 1/C
//!
//! ### Cathode & Grid current
//! V_eff_arg = C * (Vp/mu + Vg);
//! Vg_eff_arg = CG * Vg
//! 
//! Ik = G * (ln(1 + exp(V_eff_arg)) / C)^Y;
//! Ig = GG * (ln(1 + exp(CG * Vg)) / CG)^E + IG0
//! 
//! ### Final equations
//! Ik = GK * (log (1 + exp(C  * (1/MU * Va + Vg))) * 1/CK)^Y
//! Ig = GG * (log (1 + exp(CG * Vg)) * 1/CG)^E + IG0
//! 
//! Ia = Ik - Ig

pub struct Triode {
    /// cathode perveance
    g: f64,
    /// amplification factor
    mu: f64,
    /// cathode exponent (γ)
    y: f64,
    /// cathode adaptation factor -> Thermal voltage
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

pub const KOREN: Triode = Triode {
    g: 0.0,
    mu: 0.0,
    y: 0.0,
    c: 0.0,
    gg: 0.0,
    e: 0.0,
    cg: 0.0,
    ig0: 0.0,
};

#[derive(Default, Clone, Copy)]
pub enum TriodeModel {
    #[default]
    Rsd1,
    Rsd2,
    Ehx,
    Koren,
}

impl TriodeModel {
    #[inline(always)]
    const fn params<'a>(self) -> &'a Triode {
        match self {
            TriodeModel::Rsd1 => &RSD1,
            TriodeModel::Rsd2 => &RSD2,
            TriodeModel::Ehx => &EHX,
            TriodeModel::Koren => &KOREN,
        }
    }

    #[inline(always)]
    fn calc(self, v_p: f64, v_g: f64) -> State {
        match self {
            TriodeModel::Rsd1 => RSD1.calc(v_p, v_g),
            TriodeModel::Rsd2 => RSD2.calc(v_p, v_g),
            TriodeModel::Ehx => EHX.calc(v_p, v_g),
            TriodeModel::Koren => Triode::koren(v_p, v_g),
        }
    }
}

/// Triode state, produced from a calculation
/// using Dempwolf-Zolzer's model
#[derive(Debug, Clone, Copy)]
pub struct State {
    /// Grid current
    pub ig:   f64,

    /// Plate current
    pub ip:   f64,

    /// Grid conductance (dIg / dVg)
    pub g_grid: f64,

    /// Plate conductance (dIp / dVp)
    pub g_plate:  f64,

    /// Transconductance (dIp / dVg)
    pub g_m:  f64,
}

impl State {
    // pub const INIT: Self = Self {
    //     ig: 0.0,
    //     ip: 0.0,
    //     g_grid: 1e-12,
    //     g_plate: 1e-12,
    //     g_m: 1e-12,
    // };

    pub const INIT: Self = Self {
        ig:      0.0,
        ip:      1.0e-3,
        g_grid:  1.0e-6,
        g_plate: 12.5e-6,
        g_m:     1.25e-3,
    };
}

#[derive(Debug, Clone, Copy)]
pub struct WdfOutput {
    pub state: State,
    pub v_g: f64,
    pub v_p: f64,
    pub v_k: f64,
}

impl Triode {
    /// grid-cathode parasitic capacitances
    pub const CGK: f64 = 2.3e-12;

    /// plate-grid parasitic capacitances
    pub const CAG: f64 = 2.4e-12;

    /// plate-cathode parasitic capacitances
    pub const CAK: f64 = 0.9e-12;

    #[inline(always)]
    pub fn calculate(v_p: f64, v_g: f64, model: TriodeModel) -> State {
        model.calc(v_p, v_g)
    }

    #[inline(always)]
    fn calc(&self, v_p: f64, v_g: f64) -> State {
        // ==================================================================
        // Cathode current
        //   V_eff_arg = C * (Vp/mu + Vg)
        //   Ik = G * (ln(1 + exp(V_eff_arg)) / C)^Y
        // ==================================================================

        let vk_eff_arg = self.c * (v_p / self.mu + v_g);

        let ln1p_exp_k = softplus(vk_eff_arg);
        let vk_eff = (ln1p_exp_k / self.c).powf(self.y);
        let ik = self.g * vk_eff;

        // ==================================================================
        // Grid current
        //   Ig = GG * (ln(1 + exp(CG * Vg)) / CG)^E + IG0
        // ==================================================================

        let vg_eff_arg = self.cg * v_g;

        let ln1p_exp_g = softplus(vg_eff_arg);
        let vg_eff = (ln1p_exp_g / self.cg).powf(self.e);
        let ig = self.gg * vg_eff + self.ig0;

        // --- Plate current ---

        let ip = ik - ig;

        // ==================================================================
        // Derivatives
        //
        // s  = ln(1+exp(V_eff_arg)),      σ  = sigmoid(V_eff_arg)
        // sg = ln(1+exp(CG*Vg)),          σg = sigmoid(CG*Vg)
        //
        // dIk/dV_eff_arg = G * Y * (s/C)^(E-1) * (1/C) * σ
        //                = G * Y * v_eff / s   * σ <- avoids extra pow
        //
        // ==================================================================

        let sigma_k = sigmoid(vk_eff_arg);
        let sigma_g = sigmoid(vg_eff_arg);

        let dik_d_veff_arg = self.g * self.y * (vk_eff / ln1p_exp_k) * sigma_k;
        let dig_dvg = self.gg * self.e * (vg_eff / ln1p_exp_g) * sigma_g;

        let g_plate = dik_d_veff_arg * self.c / self.mu;
        let g_m = dik_d_veff_arg * self.c - dig_dvg;
        let g_grid = dig_dvg;

        State { ig, ip, g_grid, g_plate, g_m }
    }
}

/// `ln(1 + exp(x))` -> clamped to avoid overflow / underflow
#[inline(always)]
fn softplus(x: f64) -> f64 {
    if x > 50.0 {
    // if x > 20.0 {
        x
    } else if x < -50.0 {
    // } else if x < -20.0 {
        1e-12
        // 0.0
    } else {
        x.exp().ln_1p()
    }
}

/// `σ(x) = exp(x) / (1 + exp(x))` -> clamped for efficiency
#[inline(always)]
fn sigmoid(x: f64) -> f64 {
    if x > 50.0 {
    // if x > 20.0 {
        1.0
    } else if x < -50.0 {
    // } else if x < -20.0 {
        1e-12
        // 0.0
    } else {
        let e = x.exp();
        e / (1.0 + e)
    }
}

impl Triode {
    #[inline(always)]
    pub fn solve_newton_raphson(
        b: &[f64; 6],
        r: &[f64; 6],
        model: TriodeModel,
    ) -> WdfOutput {
        model.params().newton_raphson(b, r)
    }

    #[inline(always)]
    pub fn newton_raphson(&self, b: &[f64; 6], r: &[f64; 6]) -> WdfOutput {
        let (b_g, b_p, b_k) = (b[0], b[1], b[2]);
        let (b_cgk, b_cag, b_cak) = (b[3], b[4], b[5]);

        let (g_g, g_p, g_k)       = (1.0/r[0], 1.0/r[1], 1.0/r[2]);
        let (g_cgk, g_cag, g_cak) = (1.0/r[3], 1.0/r[4], 1.0/r[5]);

        let rhs_g = b_g * g_g + b_cgk * g_cgk - b_cag * g_cag;
        let rhs_p = b_p * g_p + b_cag * g_cag + b_cak * g_cak;
        let rhs_k = b_k * g_k - b_cgk * g_cgk - b_cak * g_cak;

        let ge_g = g_g + g_cgk + g_cag;
        let ge_p = g_p + g_cag + g_cak;
        let ge_k = g_k + g_cgk + g_cak;

        // Initial guess
        let mut v_g = b_g;
        let mut v_k = b_k;
        let mut v_p = b_p;

        for _ in 0..16 {
            let state = self.calc(v_p - v_k, v_g - v_k);

            let f_g = state.ig + v_g * ge_g - v_k * g_cgk - v_p * g_cag - rhs_g;
            let f_p = state.ip + v_p * ge_p - v_g * g_cag - v_k * g_cak - rhs_p;
            let f_k = -(state.ig + state.ip) + v_k*ge_k - v_g*g_cgk - v_p*g_cak - rhs_k;

            if f_g.abs() < 1e-9 && f_p.abs() < 1e-9 && f_k.abs() < 1e-9 {
                return WdfOutput {
                    state,
                    v_g,
                    v_p,
                    v_k,
                }
                // return state;
            }

            let j_gg = state.g_grid + ge_g;
            let j_gk = -state.g_grid - g_cgk;
            let j_gp = -g_cag;

            let j_pg = state.g_m - g_cag;
            let j_pk = -(state.g_m + state.g_plate) - g_cak;
            let j_pp = state.g_plate + ge_p;

            let j_kg = -(state.g_grid + state.g_m) - g_cgk;
            let j_kk =  (state.g_grid + state.g_m + state.g_plate) + ge_k;
            let j_kp = -state.g_plate - g_cak;

            // ===============================================
            // Gaussian elimination — full 3×3
            //
            //  │ j_gg  j_gk  j_gp │   │dv_g│   │-f_g│
            //  │ j_pg  j_pk  j_pp │ * │dv_k│ = │-f_p│
            //  │ j_kg  j_kk  j_kp │   │dv_p│   │-f_k│
            // 
            // ===============================================

            let inv_gg  = 1.0 / j_gg;
            let f0 = j_pg * inv_gg;
            let f1 = j_kg * inv_gg;

            // Eliminate column 0 from rows 1 and 2
            let r1_k   = j_pk - f0 * j_gk;
            let r1_p   = j_pp - f0 * j_gp;
            let r1_rhs = -f_p + f0 * f_g;

            let r2_k   = j_kk - f1 * j_gk;
            let r2_p   = j_kp - f1 * j_gp;
            let r2_rhs = -f_k + f1 * f_g;

            // Eliminate column 1 from row 2
            let inv_r1k = 1.0 / r1_k;
            let f2 = r2_k * inv_r1k;

            let r3_p   = r2_p   - f2 * r1_p;
            let r3_rhs = r2_rhs - f2 * r1_rhs;

            // Back substitution
            let dv_p = r3_rhs / r3_p;
            let dv_k = (r1_rhs - r1_p * dv_p) * inv_r1k;
            let dv_g = (-f_g - j_gk * dv_k - j_gp * dv_p) * inv_gg;

            v_g += dv_g;
            v_k += dv_k;
            v_p += dv_p;
        }

        let state = self.calc(v_p - v_k, v_g - v_k);
        WdfOutput {
            state,
            v_g,
            v_p,
            v_k,
        }
    }
}

// let dik_d_veff_arg = if ln1p_exp > 1e-12
//     { self.g * self.y * (v_eff / ln1p_exp) * sigma_k }
//     else { 1e-12 };

// let g_plate = (dik_d_veff_arg * self.c / self.mu).max(1e-12);

// let dig_dvg = if ln1p_exp_g > 1e-12
//     { self.gg * self.e * (vg_eff / ln1p_exp_g) * sigma_g }
//     else { 1e-12 };

// let dik_d_veff_arg = self.g * self.y * (v_eff / ln1p_exp.max(1e-12)) * sigma_k;
// let g_plate = dik_d_veff_arg * self.c / self.mu;
// let dig_dvg = self.gg * self.e * (vg_eff / ln1p_exp_g.max(1e-12)) * sigma_g;

use core::arch::aarch64::*;

// #[derive(Clone)]
pub struct SimdState {
    pub ig: [f64; 4],
    pub ip: [f64; 4],
    pub g_grid: [f64; 4],
    pub g_plate: [f64; 4],
    pub g_m: [f64; 4],
}

const MU: f64 = 96.20;
const MU_RECIP: f64 = MU.recip();
const EX: f64 = 1.437;
const KG1: f64 = 613.4;
const KP: f64 = 740.3;
const KVB: f64 = 1672.0;
const RGI: f64 = 2000.0;
const EXP_LIMIT: f64 = 80.0;

impl Triode {
    #[inline(always)]
    pub fn koren_simd(v_p: [f64; 4], v_g: [f64; 4]) -> SimdState {
        let v_p_vec = unsafe { vld1q_f64_x2(v_p.as_ptr()) };
        let v_g_vec = unsafe { vld1q_f64_x2(v_g.as_ptr()) };

        let mut state = SimdState {
            ig: [0f64; 4],
            ip: [0f64; 4],
            g_grid: [0f64; 4],
            g_plate: [0f64; 4],
            g_m: [0f64; 4],
        };

        let guard = unsafe { vdupq_n_f64(1e-6) };
        let v_p_safe = unsafe {
            float64x2x2_t( vmaxnmq_f64(v_p_vec.0, guard),
                vmaxnmq_f64(v_p_vec.1, guard)
            )
        };
        let kvb = unsafe { vdupq_n_f64(KVB) };
        let e1_den_sqrt = unsafe {
            let v1 = vfmaq_f64(kvb, v_p_safe.0, v_p_safe.0);
            let v2 = vfmaq_f64(kvb, v_p_safe.1, v_p_safe.1);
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

        let e1_exp_arg = unsafe { core::mem::transmute::<_, [f64; 4]>(e1_exp_arg) };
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
            let mul1 = vmulq_f64(vdivq_f64(v_p_safe.0, kp), softplus.0);
            let mul2 = vmulq_f64(vdivq_f64(v_p_safe.1, kp), softplus.1);
            let zero = vdupq_n_f64(0.0);
            let mask1 = vcgtq_f64(mul1, zero);
            let mask2 = vcgtq_f64(mul2, zero);
            float64x2x2_t(
                vbslq_f64(mask1, mul1, zero),
                vbslq_f64(mask2, mul2, zero),
            )
        };

        let e1 = unsafe { core::mem::transmute::<_, [f64; 4]>(e1) };
        state.ip.iter_mut().zip(&e1).for_each(|(ip, e1_val)| {
            *ip = (EX * e1_val.ln()).exp() / KG1;
        });

        let e1_den_sqrt = unsafe { core::mem::transmute::<_, [f64; 4]>(e1_den_sqrt) };
        let v_p_safe = unsafe { core::mem::transmute::<_, [f64; 4]>(v_p_safe) };

        // for i in 0..4 {
        //     if state.ip[i] > 1e-12 {
        //         let exp_val = e1_exp_arg[i].exp();
        //         let log_val = exp_val.ln_1p();
        //         let common_term1 = exp_val / (1.0 + exp_val);

        //         let pow3 = e1_den_sqrt[i] * e1_den_sqrt[i] * e1_den_sqrt[i];
        //         let de1_dvp = KP.recip() * log_val - (v_p_safe[i] * v_g[i] * common_term1) / pow3;
        //         let de1_dvg = (v_p_safe[i] / e1_den_sqrt[i]) * common_term1;
        //         let common_term2 = EX * ((1.0 - EX) * e1[i].ln()).exp() / KG1;

        //         state.g_plate[i] = common_term2 * de1_dvp;
        //         state.g_m[i] = common_term2 * de1_dvg;
        //     }

        //     if v_g[i] > 0.6 {
        //         state.ig[i] = (v_g[i] - 0.6) / RGI;
        //         state.g_grid[i] = 1.0 / RGI;
        //     }

        //     state.g_plate[i] = state.g_plate[i].max(1e-12);
        //     state.g_m[i] = state.g_m[i].max(1e-12);
        //     state.g_grid[i] = state.g_grid[i].max(1e-12);
        // }

        let mut g_plate_arr = [1e-12f64; 4];
        let mut g_m_arr = [1e-12f64; 4];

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
    fn koren(v_p: f64, v_g: f64) -> State {
        let mut state = State {
            ig: 0.0,
            ip: 0.0,
            g_grid: 1e-12,
            g_plate: 1e-12,
            g_m: 1e-12,
        };

        let v_p_safe = v_p.max(1e-6);
        let e1_den_sqrt = (KVB + v_p_safe * v_p_safe).sqrt();
        let e1_den = v_g / e1_den_sqrt;

        let e1_exp_arg = KP * (MU_RECIP + e1_den);
        let softplus = if e1_exp_arg < EXP_LIMIT {
            e1_exp_arg.exp().ln_1p()
        } else {
            e1_exp_arg
        };
        let e1 = ((v_p_safe / KP) * softplus).max(0.0);
        state.ip = (EX * e1.ln()).exp() / KG1;

        if state.ip > 1e-12 {
            let exp_val = e1_exp_arg.exp();
            let log_val = exp_val.ln_1p();
            let common_term1 = exp_val / (1.0 + exp_val);

            let pow3 = e1_den_sqrt * e1_den_sqrt * e1_den_sqrt;
            let de1_dvp = KP.recip() * log_val - (v_p_safe * v_g * common_term1) / pow3;
            let de1_dvg = (v_p_safe / e1_den_sqrt) * common_term1;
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
}
