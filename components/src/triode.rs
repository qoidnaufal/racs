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

#[derive(Default, Clone, Copy)]
pub enum TriodeModel {
    #[default]
    Rsd1,
    Rsd2,
    Ehx
}

impl TriodeModel {
    #[inline(always)]
    const fn params<'a>(self) -> &'a Triode {
        match self {
            TriodeModel::Rsd1 => &RSD1,
            TriodeModel::Rsd2 => &RSD2,
            TriodeModel::Ehx => &EHX,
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
        model.params().calc(v_p, v_g)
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
