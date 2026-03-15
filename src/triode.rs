//! # Dempwolf-Zolzer equation
//!
//! ### Cathode current
//! Veff = Vg + 1/MU * Va
//! Ik = G * (Veff)^1.5
//!
//! ### Smoothing function
//! h(x) = log(1 + e^(C*x)) * 1/C
//! x = 1/MU * Va + Vg
//!
//! resulting in:
//! Veff = (log (1 + exp(CK * (1/MU * Va + Vg))) * 1/CK)^EK
//! 
//! ### Final equations
//! Ik = GK * (log (1 + exp(CK * (1/MU * Va + Vg))) * 1/CK)^EK
//! Ig = GG * (log (1 + exp(CG * Vg)) * 1/CG)^EG + IG0
//! Ia = Ik - Ig
//!
//! _notes_: log is natural-log function (ln)

/// These are the individually fitted parameters,
/// used by Dempwolf-Zolzer specifically for EHX-1 12AX7
pub mod ehx {
    pub const G :  f64 = 1.371e-3; // cathode perveance
    pub const MU:  f64 = 86.9;     // amplification factor
    pub const E :  f64 = 1.349;    // cathode exponent
    pub const C :  f64 = 4.56;     // cathode adaptation factor

    pub const GG:  f64 = 3.263e-4; // grid perveance
    pub const EG:  f64 = 1.156;    // grid exponent
    pub const CG:  f64 = 11.99;    // grid adaptation factor
    pub const IG0: f64 = 3.917e-8; // additional constant
}

/// These are the individually fitted parameters,
/// used by Dempwolf-Zolzer specifically for RSD-1 12AX7
pub mod rsd {
    use super::State;

    pub const G :  f64 = 2.242e-3; // cathode perveance
    pub const MU:  f64 = 103.2;    // amplification factor
    pub const E :  f64 = 1.26;     // cathode exponent
    pub const C :  f64 = 3.4;      // cathode adaptation factor

    pub const GG:  f64 = 6.177e-4; // grid perveance
    pub const EG:  f64 = 1.314;    // grid exponent
    pub const CG:  f64 = 9.901;    // grid adaptation factor
    pub const IG0: f64 = 8.025e-8; // additional constant

    pub fn calculate(v_p: f64, v_g: f64) -> State {
        // ── Cathode current ───────────────────────────────────────────────────
        //
        // V_eff_arg = C * (Vp/mu + Vg)
        // Ik = G * (ln(1 + exp(V_eff_arg)) / C)^E

        let v_p = v_p.max(1e-6);
        let v_eff_arg = C * (v_p / MU + v_g);

        let ln1p_exp = if v_eff_arg > 50.0 {
            v_eff_arg
        } else if v_eff_arg < -50.0 {
            0.0
        } else {
            v_eff_arg.exp().ln_1p()
        };

        let v_eff = (ln1p_exp / C).powf(E);
        let i_k = G * v_eff;

        // ── Grid current ──────────────────────────────────────────────────────
        //
        // Vg_eff_arg = CG * Vg
        // Ig = GG * (ln(1 + exp(CG * Vg)) / CG)^EG + IG0

        let vg_eff_arg = CG * v_g;

        let ln1p_exp_g = if vg_eff_arg > 50.0 {
            vg_eff_arg
        } else if vg_eff_arg < -50.0 {
            0.0
        } else {
            vg_eff_arg.exp().ln_1p()
        };

        let vg_eff = (ln1p_exp_g / CG).powf(EG);
        let ig = GG * vg_eff + IG0;

        // ── Plate current ─────────────────────────────────────────────────────

        let ip = i_k - ig;

        // ── Derivatives ───────────────────────────────────────────────────────
        //
        // Let s  = ln(1+exp(V_eff_arg)),  σ  = sigmoid(V_eff_arg)
        // Let sg = ln(1+exp(CG*Vg)),      σg = sigmoid(CG*Vg)
        //
        // dIk/dV_eff_arg = G * E * (s/C)^(E-1) * (1/C) * σ
        //                = G * E * v_eff / s    * σ          ← avoids extra pow
        //
        // Chain rule:
        //   dV_eff_arg/dVp = C/mu
        //   dV_eff_arg/dVg = C

        let sigma = if v_eff_arg > 50.0 {
            1.0
        } else if v_eff_arg < -50.0 {
            0.0
        } else {
            let e = v_eff_arg.exp();
            e / (1.0 + e)
        };

        // dIk/dV_eff_arg — guard against ln1p_exp == 0 (deep cutoff)
        let dik_d_veff_arg = if ln1p_exp > 0.0 {
            G * E * (v_eff / ln1p_exp) * sigma
        } else {
            0.0
        };

        // g_p = dIp/dVp = dIk/dVp  (Ig doesn't depend on Vp)
        //     = dIk/dV_eff_arg * C/mu
        let g_p = (dik_d_veff_arg * C / MU).max(1e-12);

        // g_g = dIp/dVg = dIk/dVg - dIg/dVg
        let sigma_g = if vg_eff_arg > 50.0 {
            1.0
        } else if vg_eff_arg < -50.0 {
            0.0
        } else {
            let e = vg_eff_arg.exp();
            e / (1.0 + e)
        };

        let dig_dvg = if ln1p_exp_g > 0.0 {
            GG * EG * (vg_eff / ln1p_exp_g) * sigma_g
            // CG cancels: d/dVg of (ln1p_exp_g/CG)^EG = EG*(...)^(EG-1) * sigma_g
        } else {
            0.0
        };

        let dik_dvg = dik_d_veff_arg * C;
        let g_g  = (dik_dvg - dig_dvg).max(1e-12);
        let g_ig = dig_dvg.max(1e-12);

        State { ip, ig, g_p, g_g, g_ig }
    }

    // The v_eff / ln1p_exp trick in the derivative avoids computing an extra powf(E-1) — since v_eff = (ln1p_exp/C)^E we get (ln1p_exp/C)^(E-1) = v_eff / (ln1p_exp/C) = C * v_eff / ln1p_exp, absorbing the 1/C factor cleanly. Same trick applies to vg_eff / ln1p_exp_g for the grid derivative.
    // Note that g_g = dIp/dVg = dIk/dVg - dIg/dVg — since Ip = Ik - Ig and both depend on Vg, their derivatives subtract. This means g_g can theoretically go negative if grid conduction is very strong relative to the transconductance, which is physically correct but worth guarding against with the .max(1e-12).
}

pub mod koren {
    pub const MU:  f64 = 96.20;    // amplification factor
    pub const EX:  f64 = 1.437;    // plate current exponent
    pub const KG1: f64 = 613.4;    // grid current scaling
    pub const KP:  f64 = 740.3;    // plate current coefficient
    pub const KVB: f64 = 1672.0;   // cathode-plate coefficient
    pub const RGI: f64 = 2000.0;   // grid input resistance
    pub const VP:  f64 = 25e1;     // plate voltage (operational)
}

pub mod grid {
    pub const IS: f64 = 1e-9;        // saturation current
    pub const VT: f64 = 0.026;       // thermal voltage
    pub const EXP_LIMIT: f64 = 80.0; // safety clamp for exp() argument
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

// Expression exg = Cg * Vgk;
// ig = Call.If(exg > -50, Gg * Binary.Power(Ln1Exp(exg) / Cg, Xi), 0) + Ig0;
// Expression exk = C * ((Vpk / Mu) + Vgk);
// ik = Call.If(exk > -50, -G * Binary.Power(Ln1Exp(exk) / C, Gamma), 0);
// ip = -(ik + ig);

/// ### Cathode current
/// Veff = Vg + 1/MU * Va
/// Ik = G * (Veff)^1.5
///
/// ### Smoothing function
/// h(x) = log(1 + e^(C*x)) * 1/C
/// x = 1/MU * Va + Vg
///
/// resulting in:
/// Veff = (log (1 + exp(CK * (1/MU * Va + Vg))) * 1/CK)^EK
/// 
/// ### Final equations
/// Ik = fn(Vg, Vp)             => G  * (1/C  * (C  * (Vp/MU + Vg)).exp().ln_1p()).powf(EK)
/// Ig = fn(Vg)                 => GG * (1/Cg * (Cg * Vg).exp().ln_1p()).powf(EG) + IG0
/// Ip = fn(Vg, Vp) - fn(Vg)    => Ik - Ig
/// 
/// expected output: { ip, ig, g_p, g_g, g_ig }
/// V = I*R => I = V/R => I = V*G => G = I/V
pub struct Triode {}

impl Triode {
    #[inline(always)]
    pub fn calculate2(v_p: f64, v_g: f64) -> State {
        use rsd::*;

        let v_eff = (C.recip() * (C * (MU.recip() * v_p + v_g)).exp().ln_1p()).powf(E);
        let i_k = G * v_eff;

        let ig = GG * (CG.recip() * (CG * v_g).exp().ln_1p()).powf(EG) + IG0;
        let i_p = i_k - ig;

        if i_p > 1e-12 {
        }
        todo!()
    }

    #[inline(always)]
    pub fn calculate(v_p: f64, v_g: f64) -> State {
        use koren::*;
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

        let mut e1 = if e1_exp_arg < grid::EXP_LIMIT { // prevent overflow in exp()
            (v_p_safe / KP) * e1_exp_arg.exp().ln_1p()
        } else {
            (v_p_safe / KP) * e1_exp_arg // linear approximation for large x
        };

        // the PWRS function from SPICE is 0 for negative base
        // let e1 = e1.max(0.0);
        if e1 < 0.0 { e1 = 0.0 }
        s.ip = (EX * e1.ln()).exp() / KG1;

        // -- derivatives for Newton-Raphson: Xi+1 = Xi - f(Xi)/df(Xi) ---
        if s.ip > 1e-12 {
            let log_val = e1_exp_arg.exp().ln_1p(); // ln_1p is approximately x - x^2 / 2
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

        // if v_g > 0.0 {
        //     let mut v_node5 = 0.5 * v_g; // initial guess

        //     for _ in 0..4 {
        //         let exp_arg = v_node5 / grid::VT;

        //         // SAFETY: Clamp the exponential argument to prevent overflow
        //         let (i_d, g_d) = if exp_arg > grid::EXP_LIMIT {
        //             let exp_max = grid::EXP_LIMIT.exp();
        //             let mut i_d = grid::IS * (exp_max - 1.0);
        //             let g_d = (grid::IS / grid::VT) * exp_max;
        //             // Linear extrapolation for values beyond the clamp
        //             i_d += g_d * (exp_arg - grid::EXP_LIMIT) * grid::VT;
        //             (i_d, g_d)
        //         } else {
        //             let i_d = grid::IS * (exp_arg.exp() - 1.0);
        //             let g_d = (grid::IS / grid::VT) * exp_arg.exp();
        //             (i_d, g_d)
        //         };

        //         let f_v = (v_node5 - v_g) / RGI + i_d;
        //         let df_dv = RGI.recip() + g_d;
        //         v_node5 -= f_v / (df_dv + 1e-12); // Newton step with safety epsilon;
        //     }

        //     s.ig = (v_g - v_node5) / RGI;

        //     let exp_arg_final = v_node5 / grid::VT;

        //     let g_d_final = if exp_arg_final > grid::EXP_LIMIT {
        //         (grid::IS / grid::VT) * grid::EXP_LIMIT.exp()
        //     } else {
        //         (grid::IS / grid::VT) * exp_arg_final.exp()
        //     };

        //     let dv5_dvg = RGI.recip() / (RGI.recip() + g_d_final);
        //     s.g_ig = (1.0 - dv5_dvg) / RGI;
        // }

        s.g_p = s.g_p.max(1e-12);
        s.g_g = s.g_g.max(1e-12);
        s.g_ig = s.g_ig.max(1e-12);

        s
    }
}

pub mod calc3 {
    use super::State;

    // 12AX7 Dempwolf-Zölzer parameters
    const MU:  f64 = 100.0;
    const EX:  f64 = 1.4;
    const KG1: f64 = 1060.0;
    const KP:  f64 = 600.0;
    const KVB: f64 = 300.0;
    const VCT: f64 = 0.5;    // grid conduction threshold
    const RGI: f64 = 2000.0; // grid conduction resistance

    pub fn calculate3(v_p: f64, v_g: f64) -> State {
        // ── Plate current ────────────────────────────────────────────────
        let vp_safe = v_p.max(1e-6);

        // sqrt(Kvb + Vp²)
        let e1_den_sqrt = (KVB + vp_safe * vp_safe).sqrt();

        // E1 = (Vp/Kp) * ln(1 + exp(Kp * (1/mu + Vg / sqrt(Kvb + Vp²))))
        let e1_exp_arg = KP * (1.0 / MU + v_g / e1_den_sqrt);

        // ln(1 + exp(x)) — use log1p(exp(x)) for numerical stability
        // but switch to x directly when x is large to avoid exp overflow
        let ln1p_exp = if e1_exp_arg > 50.0 {
            e1_exp_arg                          // ln(1+exp(x)) ≈ x for large x
        } else {
            e1_exp_arg.exp().ln_1p()            // accurate for small x
        };

        let e1 = (vp_safe / KP) * ln1p_exp;
        let e1_clamped = e1.max(0.0);

        let ip = e1_clamped.powf(EX) / KG1;

        // ── Plate current derivatives ─────────────────────────────────────
        //
        // Let f = exp(e1_exp_arg), so:
        //   ln(1+f)  = ln1p_exp  (already computed)
        //   f/(1+f)  = sigmoid   (common term)
        //
        let e1_exp = e1_exp_arg.exp().min(f64::MAX); // clamp to avoid inf
        let common_term1 = e1_exp / (e1_exp + 1.0);  // σ(e1_exp_arg)

        // dE1/dVp = ln(1+f)/Kp - (Vp * Vg * σ) / (Kvb + Vp²)^(3/2)
        let e1_den_sqrt3 = e1_den_sqrt * e1_den_sqrt * e1_den_sqrt;
        let de1_dvp = ln1p_exp / KP
            - (vp_safe * v_g * common_term1) / e1_den_sqrt3;

        // dE1/dVg = (Vp / sqrt(Kvb + Vp²)) * σ
        let de1_dvg = (vp_safe / e1_den_sqrt) * common_term1;

        // dIp/dE1 = EX * E1^(EX-1) / KG1   (only when E1 > 0)
        let common_term2 = if e1_clamped > 0.0 {
            e1_clamped.powf(EX - 1.0) * (EX / KG1)
        } else {
            0.0
        };

        let g_p = (common_term2 * de1_dvp).max(1e-12);
        let g_g = (common_term2 * de1_dvg).max(1e-12);

        // ── Grid current (piecewise linear) ──────────────────────────────
        let grid_over_thresh = v_g - VCT;
        let (ig, g_ig) = if grid_over_thresh > 0.0 {
            (grid_over_thresh / RGI, 1.0 / RGI)
        } else {
            (0.0, 1e-12)
        };

        State { ip, ig, g_p, g_g, g_ig }
    }
}

// A few things worth noting:
// The ln1p_exp overflow guard is important — e1_exp_arg can exceed 700 for large plate voltages, causing exp() to return inf. The > 50.0 threshold switches to the asymptotic ln(1+exp(x)) ≈ x well before overflow, with error < 1e-22 at that point.
// common_term1 is the logistic sigmoid σ(e1_exp_arg) — it appears in both de1_dvp and de1_dvg because both derivatives share the chain rule factor coming through ln(1+exp(·)).
// common_term2 is clamped to zero when e1 ≤ 0 — this is the max(E1, 0) subexpression. When the triode is cut off, dIp/dE1 = 0 so both g_p and g_g correctly collapse to their floor values rather than producing a spurious nonzero derivative from the clamped region.
// The grid conduction threshold VCT = 0.5V matches Dempwolf-Zölzer's corrected model — some implementations use 0.6V, check which version you're targeting.
