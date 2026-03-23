//! # Dempwolf-Zolzer equation
//!
//! ### Smoothing function
//! h(x) = log(1 + e^(C*x)) * 1/C
//!
//! ### Cathode & Grid current
//! V_eff_arg = C * (Vp/mu + Vg);              Vg_eff_arg = CG * Vg
//! Ik = G * (ln(1 + exp(V_eff_arg)) / C)^Y;   Ig = GG * (ln(1 + exp(CG * Vg)) / CG)^E + IG0
//! 
//! ### Final equations
//! Ik = GK * (log (1 + exp(C  * (1/MU * Va + Vg))) * 1/CK)^Y
//! Ig = GG * (log (1 + exp(CG * Vg)) * 1/CG)^E + IG0
//! Ia = Ik - Ig

#[derive(Default, Clone, Copy)]
pub enum TriodeModel {
    #[default]
    Rsd1,
    Rsd2,
    Ehx
}

pub mod rsd_1 {
    pub const G :  f64 = 2.242e-3; // cathode perveance
    pub const MU:  f64 = 103.2;    // amplification factor
    pub const Y :  f64 = 1.26;     // cathode exponent (𝛄)
    pub const C :  f64 = 3.4;      // cathode adaptation factor

    pub const GG:  f64 = 6.177e-4; // grid perveance
    pub const E :  f64 = 1.314;    // grid exponent (ξ)
    pub const CG:  f64 = 9.901;    // grid adaptation factor
    pub const IG0: f64 = 8.025e-8; // additional constant

    #[inline(always)]
    pub fn calculate(v_p: f64, v_g: f64) -> super::State {
        // --- Cathode current ---
        //
        // V_eff_arg = C * (Vp/mu + Vg)
        // Ik = G * (ln(1 + exp(V_eff_arg)) / C)^Y

        let v_eff_arg = C * (v_p / MU + v_g);

        let ln1p_exp = if v_eff_arg > 50.0 { v_eff_arg }
        else if v_eff_arg < -50.0 { 0.0 }
        else { v_eff_arg.exp().ln_1p() };

        let v_eff = (ln1p_exp / C).powf(Y);
        let i_k = G * v_eff;

        // --- Grid current ---
        //
        // Vg_eff_arg = CG * Vg
        // Ig = GG * (ln(1 + exp(CG * Vg)) / CG)^E + IG0

        let vg_eff_arg = CG * v_g;

        let ln1p_exp_g = if vg_eff_arg > 50.0 { vg_eff_arg }
        else if vg_eff_arg < -50.0 { 0.0 }
        else { vg_eff_arg.exp().ln_1p() };

        let vg_eff = (ln1p_exp_g / CG).powf(E);
        let ig = GG * vg_eff + IG0;

        // --- Plate current ---

        let ip = i_k - ig;

        // --- Derivatives ---
        //
        // Let s  = ln(1+exp(V_eff_arg)),  σ  = sigmoid(V_eff_arg)
        // Let sg = ln(1+exp(CG*Vg)),      σg = sigmoid(CG*Vg)
        //
        // dIk/dV_eff_arg = G * Y * (s/C)^(E-1) * (1/C) * σ
        //                = G * Y * v_eff / s   * σ          ← avoids extra pow
        //
        // Chain rule:
        //             dV_eff_arg/dVp = C/mu
        //             dV_eff_arg/dVg = C

        let sigma = if v_eff_arg > 50.0 { 1.0 }
        else if v_eff_arg < -50.0 { 0.0 }
        else {
            let e = v_eff_arg.exp();
            e / (1.0 + e)
        };

        // dIk/dV_eff_arg — guard against ln1p_exp == 0 (deep cutoff)
        let dik_d_veff_arg = if ln1p_exp > 0.0 {
            G * Y * (v_eff / ln1p_exp) * sigma
        } else {
            0.0
        };

        // g_p = dIp/dVp = dIk/dVp  (Ig doesn't depend on Vp)
        //     = dIk/dV_eff_arg * C/mu
        let g_p = dik_d_veff_arg * C / MU; // no longer use max(1e-12)

        // g_g = dIp/dVg = dIk/dVg - dIg/dVg
        let sigma_g = if vg_eff_arg > 50.0 { 1.0 }
        else if vg_eff_arg < -50.0 { 0.0 }
        else {
            let e = vg_eff_arg.exp();
            e / (1.0 + e)
        };

        let dig_dvg = if ln1p_exp_g > 0.0 {
            // CG cancels: d/dVg of (ln1p_exp_g/CG)^EG = EG*(...)^(EG-1) * sigma_g
            GG * E * (vg_eff / ln1p_exp_g) * sigma_g
        } else {
            0.0
        };

        let dik_dvg = dik_d_veff_arg * C;
        let g_g  = (dik_dvg - dig_dvg).max(0.0); // no longer use max(1e-12)
        let g_ig = dig_dvg; // no longer use max(1e-12)

        super::State { ip, ig, g_p, g_g, g_ig }
    }
}

pub mod rsd_2 {
    pub const G :  f64 = 2.173e-3; // cathode perveance
    pub const MU:  f64 = 100.2;    // amplification factor
    pub const Y :  f64 = 1.28;     // cathode exponent (𝛄)
    pub const C :  f64 = 3.19;      // cathode adaptation factor

    pub const GG:  f64 = 5.911e-4; // grid perveance
    pub const E :  f64 = 1.358;    // grid exponent (ξ)
    pub const CG:  f64 = 11.76;    // grid adaptation factor
    pub const IG0: f64 = 4.527e-8; // additional constant

    #[inline(always)]
    pub fn calculate(v_p: f64, v_g: f64) -> super::State {
        // --- Cathode current ---
        //
        // V_eff_arg = C * (Vp/mu + Vg)
        // Ik = G * (ln(1 + exp(V_eff_arg)) / C)^Y

        let v_eff_arg = C * (v_p / MU + v_g);

        let ln1p_exp = if v_eff_arg > 50.0 { v_eff_arg }
        else if v_eff_arg < -50.0 { 0.0 }
        else { v_eff_arg.exp().ln_1p() };

        let v_eff = (ln1p_exp / C).powf(Y);
        let i_k = G * v_eff;

        // --- Grid current ---
        //
        // Vg_eff_arg = CG * Vg
        // Ig = GG * (ln(1 + exp(CG * Vg)) / CG)^E + IG0

        let vg_eff_arg = CG * v_g;

        let ln1p_exp_g = if vg_eff_arg > 50.0 { vg_eff_arg }
        else if vg_eff_arg < -50.0 { 0.0 }
        else { vg_eff_arg.exp().ln_1p() };

        let vg_eff = (ln1p_exp_g / CG).powf(E);
        let ig = GG * vg_eff + IG0;

        // --- Plate current ---

        let ip = i_k - ig;

        // --- Derivatives ---
        //
        // Let s  = ln(1+exp(V_eff_arg)),  σ  = sigmoid(V_eff_arg)
        // Let sg = ln(1+exp(CG*Vg)),      σg = sigmoid(CG*Vg)
        //
        // dIk/dV_eff_arg = G * Y * (s/C)^(E-1) * (1/C) * σ
        //                = G * Y * v_eff / s   * σ          ← avoids extra pow
        //
        // Chain rule:
        //             dV_eff_arg/dVp = C/mu
        //             dV_eff_arg/dVg = C

        let sigma = if v_eff_arg > 50.0 { 1.0 }
        else if v_eff_arg < -50.0 { 0.0 }
        else {
            let e = v_eff_arg.exp();
            e / (1.0 + e)
        };

        // dIk/dV_eff_arg — guard against ln1p_exp == 0 (deep cutoff)
        let dik_d_veff_arg = if ln1p_exp > 0.0 {
            G * Y * (v_eff / ln1p_exp) * sigma
        } else {
            0.0
        };

        // g_p = dIp/dVp = dIk/dVp  (Ig doesn't depend on Vp)
        //     = dIk/dV_eff_arg * C/mu
        let g_p = dik_d_veff_arg * C / MU; // no longer use max(1e-12)

        // g_g = dIp/dVg = dIk/dVg - dIg/dVg
        let sigma_g = if vg_eff_arg > 50.0 { 1.0 }
        else if vg_eff_arg < -50.0 { 0.0 }
        else {
            let e = vg_eff_arg.exp();
            e / (1.0 + e)
        };

        let dig_dvg = if ln1p_exp_g > 0.0 {
            // CG cancels: d/dVg of (ln1p_exp_g/CG)^EG = EG*(...)^(EG-1) * sigma_g
            GG * E * (vg_eff / ln1p_exp_g) * sigma_g
        } else {
            0.0
        };

        let dik_dvg = dik_d_veff_arg * C;
        let g_g  = (dik_dvg - dig_dvg).max(0.0); // no longer use max(1e-12)
        let g_ig = dig_dvg; // no longer use max(1e-12)

        super::State { ip, ig, g_p, g_g, g_ig }
    }
}

pub mod ehx {
    pub const G :  f64 = 1.371e-3; // cathode perveance
    pub const MU:  f64 = 86.9;     // amplification factor
    pub const Y :  f64 = 1.349;    // cathode exponent (𝛄)
    pub const C :  f64 = 4.56;     // cathode adaptation factor

    pub const GG:  f64 = 3.263e-4; // grid perveance
    pub const E :  f64 = 1.156;    // grid exponent (ξ)
    pub const CG:  f64 = 11.99;    // grid adaptation factor
    pub const IG0: f64 = 3.917e-8; // additional constant

    #[inline(always)]
    pub fn calculate(v_p: f64, v_g: f64) -> super::State {
        // --- Cathode current ---
        //
        // V_eff_arg = C * (Vp/mu + Vg)
        // Ik = G * (ln(1 + exp(V_eff_arg)) / C)^Y

        let v_eff_arg = C * (v_p / MU + v_g);

        let ln1p_exp = if v_eff_arg > 50.0 { v_eff_arg }
        else if v_eff_arg < -50.0 { 0.0 }
        else { v_eff_arg.exp().ln_1p() };

        let v_eff = (ln1p_exp / C).powf(Y);
        let i_k = G * v_eff;

        // --- Grid current ---
        //
        // Vg_eff_arg = CG * Vg
        // Ig = GG * (ln(1 + exp(CG * Vg)) / CG)^E + IG0

        let vg_eff_arg = CG * v_g;

        let ln1p_exp_g = if vg_eff_arg > 50.0 { vg_eff_arg }
        else if vg_eff_arg < -50.0 { 0.0 }
        else { vg_eff_arg.exp().ln_1p() };

        let vg_eff = (ln1p_exp_g / CG).powf(E);
        let ig = GG * vg_eff + IG0;

        // --- Plate current ---

        let ip = i_k - ig;

        // --- Derivatives ---
        //
        // Let s  = ln(1+exp(V_eff_arg)),  σ  = sigmoid(V_eff_arg)
        // Let sg = ln(1+exp(CG*Vg)),      σg = sigmoid(CG*Vg)
        //
        // dIk/dV_eff_arg = G * Y * (s/C)^(E-1) * (1/C) * σ
        //                = G * Y * v_eff / s   * σ          ← avoids extra pow
        //
        // Chain rule:
        //             dV_eff_arg/dVp = C/mu
        //             dV_eff_arg/dVg = C

        let sigma = if v_eff_arg > 50.0 { 1.0 }
        else if v_eff_arg < -50.0 { 0.0 }
        else {
            let e = v_eff_arg.exp();
            e / (1.0 + e)
        };

        // dIk/dV_eff_arg — guard against ln1p_exp == 0 (deep cutoff)
        let dik_d_veff_arg = if ln1p_exp > 0.0 {
            G * Y * (v_eff / ln1p_exp) * sigma
        } else {
            0.0
        };

        // g_p = dIp/dVp = dIk/dVp  (Ig doesn't depend on Vp)
        //     = dIk/dV_eff_arg * C/mu
        let g_p = dik_d_veff_arg * C / MU; // no longer use max(1e-12)

        // g_g = dIp/dVg = dIk/dVg - dIg/dVg
        let sigma_g = if vg_eff_arg > 50.0 { 1.0 }
        else if vg_eff_arg < -50.0 { 0.0 }
        else {
            let e = vg_eff_arg.exp();
            e / (1.0 + e)
        };

        let dig_dvg = if ln1p_exp_g > 0.0 {
            // CG cancels: d/dVg of (ln1p_exp_g/CG)^EG = EG*(...)^(EG-1) * sigma_g
            GG * E * (vg_eff / ln1p_exp_g) * sigma_g
        } else {
            0.0
        };

        let dik_dvg = dik_d_veff_arg * C;
        let g_g  = (dik_dvg - dig_dvg).max(0.0); // no longer use max(1e-12)
        let g_ig = dig_dvg; // no longer use max(1e-12)

        super::State { ip, ig, g_p, g_g, g_ig }
    }
}

pub struct State {
    /// Plate current -> rhs current source
    pub ip:   f64,

    /// Grid current -> rhs current source
    pub ig:   f64,

    /// Plate conductance (dIp / dVp) -> [A] matrix stamp
    pub g_p:  f64,

    /// Transconductance (dIp / dVg)  -> [A] matrix stamp
    pub g_g:  f64,

    /// Grid conductance (dIg / dVg)  -> [A] matrix stamp
    pub g_ig: f64,
}

pub struct Triode {}

impl Triode {
    /// grid-cathode parasitic capacitances
    pub const CGK: f64 = 2.3e-12;

    /// plate-grid parasitic capacitances
    pub const CAG: f64 = 2.4e-12;

    /// plate-cathode parasitic capacitances
    pub const CAK: f64 = 0.9e-12;

    #[inline(always)]
    pub fn calculate(v_p: f64, v_g: f64, model: TriodeModel) -> State {
        match model {
            TriodeModel::Rsd1 => rsd_1::calculate(v_p, v_g),
            TriodeModel::Rsd2 => rsd_2::calculate(v_p, v_g),
            TriodeModel::Ehx => ehx::calculate(v_p, v_g),
        }
    }
}

// The v_eff / ln1p_exp trick in the derivative avoids computing an extra powf(E-1)
// 
// since:
//          v_eff = (ln1p_exp/C)^E
// we get:
//         (ln1p_exp/C)^(E-1) = v_eff / (ln1p_exp/C)
//                            = C * v_eff / ln1p_exp,
// 
// absorbing the 1/C factor cleanly.
//
// Same trick applies to vg_eff / ln1p_exp_g for the grid derivative.
// Note that:
//           g_g = dIp/dVg
//               = dIk/dVg - dIg/dVg
//
// since Ip = Ik - Ig and both depend on Vg, their derivatives subtract.
// This means g_g can theoretically go negative
// if grid conduction is very strong relative to the transconductance,
// which is physically correct but worth guarding against with the max(1e-12).
