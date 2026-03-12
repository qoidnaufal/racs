use crate::unit::*;

// 
// # Dempwolf-Zolzer equation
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
// Ik = GK * (log (1 + exp(CK * (1/MU * Va + Vg))) * 1/CK)^EK
// Ig = GG * (log (1 + exp(CG * Vg)) * 1/CG)^EG + IG0
// Ia = Ik - Ig
//
// _notes_: log is natural-log function (ln)

/// These are the individually fitted parameters,
/// used by Dempwolf-Zolzer specifically for EHX-1 12AX7
pub mod ehx_12ax7 {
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
pub mod rsd_12ax7 {
    pub const GK:  f64 = 2.242e-3; // cathode perveance
    pub const MU:  f64 = 103.2;    // amplification factor
    pub const EK:  f64 = 1.26;     // cathode exponent
    pub const CK:  f64 = 3.4;      // cathode adaptation factor

    pub const GG:  f64 = 6.177e-4; // grid perveance
    pub const EG:  f64 = 1.314;    // grid exponent
    pub const CG:  f64 = 9.901;    // grid adaptation factor
    pub const IG0: f64 = 8.025e-8; // additional constant
}

pub mod koren_12ax7 {
    pub const MU:  f64 = 96.20;    // amplification factor
    pub const EX:  f64 = 1.437;    // plate current exponent
    pub const KG1: f64 = 613.4;    // grid current scaling
    pub const KP:  f64 = 740.3;    // plate current coefficient
    pub const KVB: f64 = 1672.0;   // cathode-plate coefficient
    pub const RGI: f64 = 2000.0;   // grid input resistance
    pub const VP:  f64 = 25e1;     // plate voltage (operational)
}

pub mod grid_param {
    pub const IS: f64 = 1e-9;        // saturation current
    pub const VT: f64 = 0.026;       // thermal voltage
    pub const EXP_LIMIT: f64 = 80.0; // safety clamp for exp() argument
}

pub struct State {
    pub ip:   f64, // Plate Current
    pub ig:   f64, // Grid Current
    pub g_p:  f64, // Plate Conductance (dIp/dVp)
    pub g_g:  f64, // Transconductance (dIp/dVg)
    pub g_ig: f64, // Grid Conductance (dIg/dVg)
}

pub struct Triode {}

impl Triode {
    pub fn koren(v_p: Voltage, v_g: Voltage) -> State {
        let mut s = State {
            ip: 0.0,
            ig: 0.0,
            g_p: 1e-12,
            g_g: 1e-12,
            g_ig: 1e-12,
        };

        // to avoid floating point issues, ensure v_p is slightly positive
        let v_p_safe = v_p.0.max(1e-6);
        let e1_den_sqrt = (koren_12ax7::KVB + v_p_safe.powi(2)).sqrt();
        let e1_den = v_g.0 / e1_den_sqrt;

        // the 'soft-rectifier' log(1 + exp(x)) function
        let e1_exp_arg = koren_12ax7::KP * (koren_12ax7::MU.recip() + e1_den);

        let e1 = if e1_exp_arg < grid_param::EXP_LIMIT { // prevent overflow in exp()
            (v_p_safe / koren_12ax7::KP) * e1_exp_arg.exp().ln_1p()
        } else {
            (v_p_safe / koren_12ax7::KP) * e1_exp_arg // linear approximation for large x
        };

        // the PWRS function from SPICE is 0 for negative base
        let e1 = e1.max(0.0);
        s.ip = (koren_12ax7::EX * e1.ln()).exp() / koren_12ax7::KG1;

        // -- derivatives for Newton-Raphson ---
        if s.ip > 1e-12 {
            let log_val = e1_exp_arg.exp().ln_1p();
            let exp_val = e1_exp_arg.exp();
            let common_term1 = exp_val / (1.0 + exp_val);

            // derivative of e1 with respect to v_p
            let de1_dvp = koren_12ax7::KP.recip() * log_val
                - (v_p_safe * v_g.0 * common_term1) / e1_den_sqrt.powi(3);

            // derivative of e1 with respect to v_g
            let de1_dvg = (v_p_safe / e1_den_sqrt) * common_term1;

            // final derivatives of plate current Ip
            let commonn_term2 =
                koren_12ax7::EX * ((koren_12ax7::EX - 1.0) * e1.ln()) / koren_12ax7::KG1;
            s.g_p = commonn_term2 * de1_dvp;
            s.g_g = commonn_term2 * de1_dvg;
        }

        if v_g.0 > 0.6 {
            s.ig = (v_g.0 - 0.6) / koren_12ax7::RGI;
            s.g_ig = koren_12ax7::RGI.recip();
        }

        s.g_p = s.g_p.max(1e-12);
        s.g_g = s.g_g.max(1e-12);
        s.g_ig = s.g_ig.max(1e-12);

        s
    }
}
