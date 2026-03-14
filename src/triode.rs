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
    pub const GK:  f64 = 1.371e-3; // cathode perveance
    pub const MU:  f64 = 86.9;     // amplification factor
    pub const EK:  f64 = 1.349;    // cathode exponent
    pub const CK:  f64 = 4.56;     // cathode adaptation factor

    pub const GG:  f64 = 3.263e-4; // grid perveance
    pub const EG:  f64 = 1.156;    // grid exponent
    pub const CG:  f64 = 11.99;    // grid adaptation factor
    pub const IG0: f64 = 3.917e-8; // additional constant
}

/// These are the individually fitted parameters,
/// used by Dempwolf-Zolzer specifically for RSD-1 12AX7
pub mod rsd {
    pub const GK:  f64 = 2.242e-3; // cathode perveance
    pub const MU:  f64 = 103.2;    // amplification factor
    pub const EK:  f64 = 1.26;     // cathode exponent
    pub const CK:  f64 = 3.4;      // cathode adaptation factor

    pub const GG:  f64 = 6.177e-4; // grid perveance
    pub const EG:  f64 = 1.314;    // grid exponent
    pub const CG:  f64 = 9.901;    // grid adaptation factor
    pub const IG0: f64 = 8.025e-8; // additional constant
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
    /// Plate current
    pub ip:   f64,

    /// Grid current
    pub ig:   f64,

    /// Plate conductance (dIp / dVp)
    pub g_p:  f64,

    /// Transconductance (dIp / dVg)
    pub g_g:  f64,

    /// Grid conductance (dIg / dVg)
    pub g_ig: f64,
}

pub struct Triode {}

// Expression exg = Cg * Vgk;
// ig = Call.If(exg > -50, Gg * Binary.Power(Ln1Exp(exg) / Cg, Xi), 0) + Ig0;
// Expression exk = C * ((Vpk / Mu) + Vgk);
// ik = Call.If(exk > -50, -G * Binary.Power(Ln1Exp(exk) / C, Gamma), 0);
// ip = -(ik + ig);
// 
// ### Cathode current
// Veff = Vg + 1/MU * Va
// Ik = G * (Veff)^1.5
//
// ### Smoothing function
// h(x) = log(1 + e^(C*x)) * 1/C
// x = 1/MU * Va + Vg
//
// resulting in:
// Veff = (log (1 + exp(CK * (1/MU * Va + Vg))) * 1/CK)^EK
// 
// ### Final equations
// Ik = GK * (log(1 + exp(CK * (1/MU * Va + Vg))) * 1/CK)^EK
// Ig = GG * (log(1 + exp(CG * Vg)) * 1/CG)^EG + IG0
// Ia = Ik - Ig
// 
// Newton-Rapshon: a_n1 = a_n0 - (a_n0 * a_n0 - X) / (2 * a_n0)
// pub struct State { ip ig g_p g_g g_ig }

impl Triode {
    #[inline(always)]
    pub fn calculate2(v_p: f64, v_g: f64) -> State {
        use rsd::*;

        let v_p_safe = v_p.max(1e-6);
        let veff_k = ((CK * (MU.recip() * v_p_safe + v_g)).exp().ln_1p() * CK.recip()).powf(EK);
        let ik = GK * veff_k;

        let ig = GG * ((CG * v_g).exp().ln_1p() * CG.recip()).powf(EG) + IG0;
        let i_p = ik - ig;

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

        // -- derivatives for Newton-Raphson ---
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
            let common_term2 =
                EX * ((EX - 1.0) * e1.ln()) / KG1;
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
