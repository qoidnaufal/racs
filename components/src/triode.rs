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
    const fn params(self) -> &'static Triode {
        match self {
            TriodeModel::Rsd1 => &RSD1,
            TriodeModel::Rsd2 => &RSD2,
            TriodeModel::Ehx => &EHX,
        }
    }
}

/// Triode state, produced from a calculation
/// using Dempwolf-Zolzer's model
pub struct State {
    /// Plate current
    pub ip:   f64,

    /// Grid current
    pub ig:   f64,

    /// Plate conductance (dIp / dVp)
    pub g_plate:  f64,

    /// Transconductance (dIp / dVg)
    pub g_m:  f64,

    /// Grid conductance (dIg / dVg)
    pub g_grid: f64,
}

impl State {
    pub const INIT: Self = Self {
        ip: 0.0,
        ig: 0.0,
        g_plate: 1e-12,
        g_m: 1e-12,
        g_grid: 1e-12,
    };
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
        // ------------------------------------------------------------------ //
        // Cathode current                                                    //
        //   V_eff_arg = C * (Vp/mu + Vg)                                     //
        //   Ik = G * (ln(1 + exp(V_eff_arg)) / C)^Y                          //
        // ------------------------------------------------------------------ //

        let v_eff_arg = self.c * (v_p / self.mu + v_g);

        let ln1p_exp = softplus(v_eff_arg);
        let v_eff = (ln1p_exp / self.c).powf(self.y);
        let i_k = self.g * v_eff;

        // ------------------------------------------------------------------ //
        // Grid current                                                       //
        //   Ig = GG * (ln(1 + exp(CG * Vg)) / CG)^E + IG0                    //
        // ------------------------------------------------------------------ //

        let vg_eff_arg = self.cg * v_g;

        let ln1p_exp_g = softplus(vg_eff_arg);
        let vg_eff = (ln1p_exp_g / self.cg).powf(self.e);
        let ig = self.gg * vg_eff + self.ig0;

        // --- Plate current ---

        let ip = i_k - ig;

        // ------------------------------------------------------------------ //
        // Derivatives                                                        //
        //                                                                    //
        // let s  = ln(1+exp(V_eff_arg)),  σ  = sigmoid(V_eff_arg)            //
        // let sg = ln(1+exp(CG*Vg)),      σg = sigmoid(CG*Vg)                //
        //                                                                    //
        // dIk/dV_eff_arg = G * Y * (s/C)^(E-1) * (1/C) * σ                   //
        //                = G * Y * v_eff / s   * σ <- avoids extra pow       //
        //                                                                    //
        // Chain rule:                                                        //
        //       dV_eff_arg/dVp = C/mu                                        //
        //       dV_eff_arg/dVg = C                                           //
        //                                                                    //
        // g_p = dIp/dVp                                                      //
        //     = dIk/dVp  (Ig doesn't depend on Vp)                           //
        //     = dIk/dV_eff_arg * C/mu                                        //
        //                                                                    //
        // g_g = dIp/dVg                                                      //
        //     = dIk/dVg - dIg/dVg                                            //
        // ------------------------------------------------------------------ //

        let sigma_k = sigmoid(v_eff_arg);
        let sigma_g = sigmoid(vg_eff_arg);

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

        let dik_d_veff_arg = self.g * self.y * (v_eff / ln1p_exp) * sigma_k;
        let g_plate = dik_d_veff_arg * self.c / self.mu;
        let dig_dvg = self.gg * self.e * (vg_eff / ln1p_exp_g) * sigma_g;

        let g_m = dik_d_veff_arg * self.c - dig_dvg;
        let g_grid = dig_dvg;

        State { ip, ig, g_plate, g_m, g_grid }
    }

    #[inline(always)]
    pub fn solve_newton_raphson(
        a_g: f64, a_k: f64, a_p: f64,
        r_g: f64, r_k: f64, r_p: f64,
        model: TriodeModel
    ) -> State {
        model.params().newton_raphson(a_g, a_k, a_p, r_g, r_k, r_p)
    }

    /// Solves KCL at all 3 triode ports simultaneously.
    /// a_g, a_k, a_p: incident waves from grid/cathode/anode subtrees
    /// r_g, r_k, r_p: port resistances
    #[inline(always)]
    pub fn newton_raphson(
        &self,
        a_g: f64, a_k: f64, a_p: f64,
        r_g: f64, r_k: f64, r_p: f64,
    ) -> State {
        let g_g = 1.0 / r_g;
        let g_k = 1.0 / r_k;
        let g_p = 1.0 / r_p;

        // Initial guess: port voltage ≈ incident wave
        let mut v_g = a_g;
        let mut v_k = a_k;
        let mut v_p = a_p;

        for _ in 0..16 {
            let state = self.calc(v_p - v_k, v_g - v_k);

            // KCL residues: i_device + (v - a) / R = 0
            let f_g = state.ig  + (v_g - a_g) * g_g;
            let f_p = state.ip  + (v_p - a_p) * g_p;
            let f_k = -(state.ig + state.ip) + (v_k - a_k) * g_k;

            if f_g.abs() < 1e-9 && f_p.abs() < 1e-9 && f_k.abs() < 1e-9 {
                return state;
            }

            // Jacobian (3×3):
            //   df_g/dv_g = g_grid + g_g,   df_g/dv_k = -g_grid,     df_g/dv_p = 0
            //   df_p/dv_g = g_m,             df_p/dv_k = -g_m - g_p,  df_p/dv_p = ... wait
            // 
            // calc() takes (v_pk, v_gk), so derivatives are w.r.t. differential voltages.
            // Chain rule: d/dv_g = d/dv_gk, d/dv_k = -d/dv_gk - d/dv_pk, d/dv_p = d/dv_pk

            let j_gg = state.g_grid + g_g;
            let j_gk = -state.g_grid;
            // j_gp = 0

            let j_pg = state.g_m;
            let j_pk = -(state.g_m + state.g_plate) - g_p;  // -g_p from port, -(gm+gp) from chain rule on v_k
            let j_pp = state.g_plate + g_p;

            // ik = -(ig + ip), so:
            // df_k/dv_g = -(g_grid + g_m)
            // df_k/dv_k =  (g_grid + g_m + g_plate) + g_k
            // df_k/dv_p = -g_plate
            let j_kg = -(state.g_grid + state.g_m);
            let j_kk =  (state.g_grid + state.g_m + state.g_plate) + g_k;
            let j_kp = -state.g_plate;

            // Solve 3×3 system via Gaussian elimination
            // [ j_gg  j_gk   0  ] [dv_g]   [-f_g]
            // [ j_pg  j_pk  j_pp] [dv_k] = [-f_p]
            // [ j_kg  j_kk  j_kp] [dv_p]   [-f_k]
            let inv_gg = 1.0 / j_gg;
            let f0 = j_pg * inv_gg;
            let f1 = j_kg * inv_gg;

            let r1_k = j_pk - f0 * j_gk;
            let r1_p = j_pp;
            let r1_rhs = -f_p + f0 * f_g;

            let r2_k = j_kk - f1 * j_gk;
            let r2_p = j_kp;
            let r2_rhs = -f_k + f1 * f_g;

            let inv_r1k = 1.0 / r1_k;
            let f2 = r2_k * inv_r1k;

            let r3_p = r2_p - f2 * r1_p;
            let r3_rhs = r2_rhs - f2 * r1_rhs;

            let dv_p = r3_rhs / r3_p;
            let dv_k = (r1_rhs - r1_p * dv_p) * inv_r1k;
            let dv_g = (-f_g - j_gk * dv_k) * inv_gg;

            v_g += dv_g;
            v_k += dv_k;
            v_p += dv_p;
        }

        self.calc(v_p - v_k, v_g - v_k)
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
