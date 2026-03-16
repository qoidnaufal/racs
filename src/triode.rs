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
//! Ik = GK * (log (1 + exp(CK * (1/MU * Va + Vg))) * 1/CK)^𝛄
//! Ig = GG * (log (1 + exp(CG * Vg)) * 1/CG)^ξ + IG0
//! Ia = Ik - Ig

pub mod ehx {
    pub const G :  f64 = 1.371e-3; // cathode perveance
    pub const MU:  f64 = 86.9;     // amplification factor
    pub const Y :  f64 = 1.349;    // cathode exponent (𝛄)
    pub const C :  f64 = 4.56;     // cathode adaptation factor

    pub const GG:  f64 = 3.263e-4; // grid perveance
    pub const E :  f64 = 1.156;    // grid exponent (ξ)
    pub const CG:  f64 = 11.99;    // grid adaptation factor
    pub const IG0: f64 = 3.917e-8; // additional constant
}

pub mod rsd {
    pub const G :  f64 = 2.242e-3; // cathode perveance
    pub const MU:  f64 = 103.2;    // amplification factor
    pub const Y :  f64 = 1.26;     // cathode exponent (𝛄)
    pub const C :  f64 = 3.4;      // cathode adaptation factor

    pub const GG:  f64 = 6.177e-4; // grid perveance
    pub const E :  f64 = 1.314;    // grid exponent (ξ)
    pub const CG:  f64 = 9.901;    // grid adaptation factor
    pub const IG0: f64 = 8.025e-8; // additional constant
}

pub mod dempwolf_zolzer {
    use super::State;
    use super::ehx::*;

    #[inline(always)]
    pub fn calculate(v_p: f64, v_g: f64) -> State {
        // ── Cathode current ───────────────────────────────────────────────────
        //
        // V_eff_arg = C * (Vp/mu + Vg)
        // Ik = G * (ln(1 + exp(V_eff_arg)) / C)^Y

        // let v_p = v_p.max(1e-6);
        let v_eff_arg = C * (v_p / MU + v_g);

        let ln1p_exp = if v_eff_arg > 50.0 { v_eff_arg }
        else if v_eff_arg < -50.0 { 0.0 }
        else { v_eff_arg.exp().ln_1p() };

        let v_eff = (ln1p_exp / C).powf(Y);
        let i_k = G * v_eff;

        // ── Grid current ──────────────────────────────────────────────────────
        //
        // Vg_eff_arg = CG * Vg
        // Ig = GG * (ln(1 + exp(CG * Vg)) / CG)^E + IG0

        let vg_eff_arg = CG * v_g;

        let ln1p_exp_g = if vg_eff_arg > 50.0 { vg_eff_arg }
        else if vg_eff_arg < -50.0 { 0.0 }
        else { vg_eff_arg.exp().ln_1p() };

        let vg_eff = (ln1p_exp_g / CG).powf(E);
        let ig = GG * vg_eff + IG0;

        // ── Plate current ─────────────────────────────────────────────────────

        let ip = i_k - ig;

        // ── Derivatives ───────────────────────────────────────────────────────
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
        let g_p = (dik_d_veff_arg * C / MU).max(1e-12);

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
        let g_g  = (dik_dvg - dig_dvg).max(1e-12);
        let g_ig = dig_dvg.max(1e-12);

        State { ip, ig, g_p, g_g, g_ig }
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
}

pub mod koren {
    use super::State;

    pub const MU:  f64 = 96.20;    // amplification factor
    pub const EX:  f64 = 1.437;    // plate current exponent
    pub const KG1: f64 = 613.4;    // grid current scaling
    pub const KP:  f64 = 740.3;    // plate current coefficient
    pub const KVB: f64 = 1672.0;   // cathode-plate coefficient
    pub const RGI: f64 = 2000.0;   // grid input resistance
    pub const VP:  f64 = 25e1;     // plate voltage (operational)

    pub const IS: f64 = 1e-9;        // saturation current
    pub const VT: f64 = 0.026;       // thermal voltage
    pub const EXP_LIMIT: f64 = 80.0; // safety clamp for exp() argument

    #[inline(always)]
    pub fn calculate(v_p: f64, v_g: f64) -> State {
        let mut s = State {
            ip: 0.0,
            ig: 0.0,
            g_p: 1e-12,
            g_g: 1e-12,
            g_ig: 1e-12,
        };

        // to avoid floating point issues, ensure v_p is slightly positive
        let v_p_safe = v_p.max(1e-6);
        let e1_den_sqrt = (KVB + v_p_safe.powi(2)).sqrt();
        let e1_den = v_g / e1_den_sqrt;

        // the 'soft-rectifier' log(1 + exp(x)) function
        let e1_exp_arg = KP * (MU.recip() + e1_den);

        let mut e1 = if e1_exp_arg < EXP_LIMIT { // prevent overflow in exp()
            (v_p_safe / KP) * e1_exp_arg.exp().ln_1p()
        } else {
            (v_p_safe / KP) * e1_exp_arg // linear approximation for large x
        };

        // the PWRS function from SPICE is 0 for negative base
        // let e1 = e1.max(0.0);
        if e1 < 0.0 { e1 = 0.0 }
        s.ip = (EX * e1.ln()).exp() / KG1;

        // -- derivatives for Newton-Raphson ---
        if s.ip > 1e-12 {
            let log_val = e1_exp_arg.exp().ln_1p();
            let exp_val = e1_exp_arg.exp();
            let common_term1 = exp_val / (1.0 + exp_val);

            // derivative of e1 with respect to v_p
            let de1_dvp = KP.recip() * log_val
                - (v_p_safe * v_g * common_term1) / e1_den_sqrt.powi(3);

            // derivative of e1 with respect to v_g
            let de1_dvg = (v_p_safe / e1_den_sqrt) * common_term1;

            // final derivatives of plate current Ip
            let common_term2 = EX * ((EX - 1.0) * e1.ln()).exp() / KG1;
            s.g_p = common_term2 * de1_dvp;
            s.g_g = common_term2 * de1_dvg;
        }

        if v_g > 0.6 {
            s.ig = (v_g - 0.6) / RGI;
            s.g_ig = RGI.recip();
        }

        s.g_p = s.g_p.max(1e-12);
        s.g_g = s.g_g.max(1e-12);
        s.g_ig = s.g_ig.max(1e-12);

        s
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

/// ### Cathode current
/// Veff = Vg + 1/MU * Va
/// Ik = G * (Veff)^1.5
///
/// ### Smoothing function
/// h(x) = log(1 + e^(C*x)) * 1/C
/// x = 1/MU * Va + Vg
///
/// resulting in:
/// Veff = (log (1 + exp(CK * (1/MU * Va + Vg))) * 1/CK)^Y
/// 
/// ### Final equations
/// Ik = fn(Vg, Vp)             => G  * (1/C  * (C  * (Vp/MU + Vg)).exp().ln_1p()).powf(Y)
/// Ig = fn(Vg)                 => GG * (1/Cg * (Cg * Vg).exp().ln_1p()).powf(E) + IG0
/// Ip = fn(Vg, Vp) - fn(Vg)    => Ik - Ig
/// 
/// output: State { ip, ig, g_p, g_g, g_ig }
pub struct Triode {}

impl Triode {
    #[inline(always)]
    pub fn calculate(v_p: f64, v_g: f64) -> State {
        dempwolf_zolzer::calculate(v_p, v_g)
    }

    #[inline(always)]
    pub fn calculate2(v_p: f64, v_g: f64) -> State {
        use rsd::*;
        
        // ── Cathode current ───────────────────────────────────────────────────

        let v_eff_arg = C * (v_p / MU + v_g);

        let ln1p_exp = if v_eff_arg > -50.0 {
            v_eff_arg.exp().ln_1p()
        } else {
            0.0
        };

        let v_eff = (ln1p_exp / C).powf(Y);
        let i_k = G * v_eff;

        // ── Grid current ──────────────────────────────────────────────────────

        let vg_eff_arg = CG * v_g;

        let ln1p_exp_g = if vg_eff_arg > -50.0 {
            vg_eff_arg.exp().ln_1p()
        } else {
            0.0
        };

        let vg_eff = (ln1p_exp_g / CG).powf(E);
        let ig = GG * vg_eff + IG0;

        // ── Plate current ─────────────────────────────────────────────────────

        let ip = i_k - ig;

        // ── Derivatives ───────────────────────────────────────────────────────

        let sigma = if v_eff_arg > -50.0 {
            let e = v_eff_arg.exp();
            e / (1.0 + e)
        } else {
            0.0
        };

        let dik_d_veff_arg = if ln1p_exp > 0.0 {
            G * Y * (v_eff / ln1p_exp) * sigma
        } else {
            0.0
        };

        let g_p = (dik_d_veff_arg * C / MU).max(1e-12);

        let sigma_g = if vg_eff_arg > -50.0 {
            let e = vg_eff_arg.exp();
            e / (1.0 + e)
        } else {
            0.0
        };

        let dig_dvg = if ln1p_exp_g > 0.0 {
            GG * E * (vg_eff / ln1p_exp_g) * sigma_g
        } else {
            0.0
        };

        let dik_dvg = dik_d_veff_arg * C;
        let g_g  = (dik_dvg - dig_dvg).max(1e-12);
        let g_ig = dig_dvg.max(1e-12);

        State { ip, ig, g_p, g_g, g_ig }
    }
}

// A few things worth noting:
// 
// The ln1p_exp overflow guard is important
// e1_exp_arg can exceed 700 for large plate voltages, causing exp() to return inf.
// The > 50.0 threshold switches to the asymptotic ln(1+exp(x)) ≈ x well before overflow,
// with error < 1e-22 at that point.
// 
// common_term1 is the logistic sigmoid σ(e1_exp_arg)
// it appears in both de1_dvp and de1_dvg because both derivatives,
// share the chain rule factor coming through ln(1+exp(·)).
// 
// common_term2 is clamped to zero when e1 ≤ 0 — this is the max(E1, 0) subexpression.
// When the triode is cut off, dIp/dE1 = 0 so both g_p and g_g correctly collapse,
// to their floor values rather than producing a spurious nonzero derivative from the clamped region.
// 
// The grid conduction threshold VCT = 0.5V matches Dempwolf-Zölzer's corrected model
// some implementations use 0.6V, check which version you're targeting.

pub struct SimdState {
    /// Plate current -> rhs current source
    pub ip:   [f64; 2],

    /// Grid current -> rhs current source
    pub ig:   [f64; 2],

    /// Plate conductance (dIp / dVp) -> [A] matrix stamp
    pub g_p:  [f64; 2],

    /// Transconductance (dIp / dVg)  -> [A] matrix stamp
    pub g_g:  [f64; 2],

    /// Grid conductance (dIg / dVg)  -> [A] matrix stamp
    pub g_ig: [f64; 2],
}

impl Triode {
    pub fn calculate_simd(v_p: [f64; 2], v_g: [f64; 2]) -> SimdState {
        todo!()
    }
}
