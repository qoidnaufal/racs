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

pub const CGK: f64 = 2.3e-12;  // grid-cathode parasitic capacitances
pub const CAG: f64 = 2.4e-12;  // plate-grid parasitic capacitances
pub const CAK: f64 = 0.9e-12;  // plate-cathode parasitic capacitances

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
    #[inline(always)]
    pub fn rsd(v_p: f64, v_g: f64) -> State {
        use rsd::*;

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

    #[inline(always)]
    pub fn ehx(v_p: f64, v_g: f64) -> State {
        use ehx::*;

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
        let g_p = (dik_d_veff_arg * C / MU).max(1e-12); // TODO: remove max(1e-12)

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
        let g_g  = (dik_dvg - dig_dvg).max(1e-12); // TODO: make this max(0.0)
        let g_ig = dig_dvg.max(1e-12); // TODO: remove max(1e-12)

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

// pub struct State2 {
//     pub ip:   [f64; 2],
//     pub ig:   [f64; 2],
//     pub g_p:  [f64; 2],
//     pub g_g:  [f64; 2],
//     pub g_ig: [f64; 2],
// }

// pub mod simd {
//     use core::arch::aarch64::*;
//     use super::ehx::*;

//     pub struct SimdState {
//         pub ip : float64x2_t,
//         pub ig : float64x2_t,
//         pub g_p: float64x2_t,
//         pub g_g: float64x2_t,
//         pub g_ig: float64x2_t,
//     }

//     impl SimdState {
//         pub fn get_0(&self, f: impl FnOnce(&Self) -> float64x2_t) -> f64 {
//             unsafe { vgetq_lane_f64(f(self), 0) }
//         }

//         pub fn get_1(&self, f: impl FnOnce(&Self) -> float64x2_t) -> f64 {
//             unsafe { vgetq_lane_f64(f(self), 1) }
//         }
//     }

//     /// Lane-wise exp(x) — aarch64 has no vexpq_f64 in stable intrinsics,
//     /// so we unpack, use scalar exp, repack.  Everything else is true NEON.
//     #[inline(always)]
//     unsafe fn vexpq_f64_scalar(x: float64x2_t) -> float64x2_t {
//         unsafe {
//             let a = vgetq_lane_f64(x, 0).exp();
//             let b = vgetq_lane_f64(x, 1).exp();
//             vcombine_f64(vcreate_f64(a.to_bits()), vcreate_f64(b.to_bits()))
//         }
//     }

//     /// Lane-wise powf(base, exp) — same unpack strategy.
//     #[inline(always)]
//     unsafe fn vpowfq_f64(base: float64x2_t, exp: f64) -> float64x2_t {
//         unsafe {
//             let a = vgetq_lane_f64(base, 0).powf(exp);
//             let b = vgetq_lane_f64(base, 1).powf(exp);
//             vcombine_f64(vcreate_f64(a.to_bits()), vcreate_f64(b.to_bits()))
//         }
//     }

//     /// Branchless softplus ln(1+exp(x)) and sigmoid, returned as (ln1p_exp, sigma).
//     ///
//     /// Clamping logic (same as scalar original):
//     ///   x >  50 → ln1p=x,   sigma=1
//     ///   x < -50 → ln1p=0,   sigma=0
//     ///   else    → ln1p=ln(1+exp(x)), sigma=exp(x)/(1+exp(x))
//     #[inline(always)]
//     unsafe fn softplus_and_sigma(x: float64x2_t) -> (float64x2_t, float64x2_t) {
//         unsafe {
//             let zero  = vdupq_n_f64(0.0);
//             let one   = vdupq_n_f64(1.0);
//             let fifty = vdupq_n_f64(50.0);
//             let neg50 = vdupq_n_f64(-50.0);

//             // Compute unconditionally, then select
//             let ex     = vexpq_f64_scalar(x);
//             let one_ex = vaddq_f64(one, ex);          // 1 + exp(x)

//             // ln(1 + exp(x)):  ln_1p(exp(x))  =  log1p(ex)
//             // We compute as ln(1+exp(x)) by taking ln of one_ex
//             let ln1p_ex = {
//                 let a = vgetq_lane_f64(one_ex, 0).ln();
//                 let b = vgetq_lane_f64(one_ex, 1).ln();
//                 vcombine_f64(vcreate_f64(a.to_bits()), vcreate_f64(b.to_bits()))
//             };

//             let sigma_mid = vdivq_f64(ex, one_ex);    // exp(x) / (1 + exp(x))

//             // Masks: vcgtq_f64 / vcltq_f64 return uint64x2_t
//             let gt50  = vcgtq_f64(x, fifty);
//             let lt_50 = vcltq_f64(x, neg50);

//             // ln1p: >50 → x, <-50 → 0, else → ln(1+exp(x))
//             // Use vbslq_f64(mask, true_val, false_val)
//             let ln1p = vbslq_f64(gt50,  x,    
//                        vbslq_f64(lt_50, zero, ln1p_ex));

//             // sigma: >50 → 1, <-50 → 0, else → sigmoid
//             let sig  = vbslq_f64(gt50,  one,  
//                        vbslq_f64(lt_50, zero, sigma_mid));

//             (ln1p, sig)
//         }
//     }

//     #[inline(always)]
//     pub fn calculate_simd(v_p: [f64; 2], v_g: [f64; 2]) -> SimdState {
//         unsafe {
//             // Splatted constants
//             let g_v   = vdupq_n_f64(G);
//             let gg_v  = vdupq_n_f64(GG);
//             let mu_v  = vdupq_n_f64(MU);
//             let c_v   = vdupq_n_f64(C);
//             let cg_v  = vdupq_n_f64(CG);
//             let ig0_v = vdupq_n_f64(IG0);
//             let eps   = vdupq_n_f64(1e-12);
//             let zero  = vdupq_n_f64(0.0);

//             let v_p = vcombine_f64(vcreate_f64(v_p[0].to_bits()), vcreate_f64(v_p[1].to_bits()));
//             let v_g = vcombine_f64(vcreate_f64(v_g[0].to_bits()), vcreate_f64(v_g[1].to_bits()));

//             let v_eff_arg = vmulq_f64(c_v, vaddq_f64(vdivq_f64(v_p, mu_v), v_g));

//             let (ln1p_k, sigma_k) = softplus_and_sigma(v_eff_arg);
//             let v_eff = vpowfq_f64(vdivq_f64(ln1p_k, c_v), Y);
//             let i_k   = vmulq_f64(g_v, v_eff);

//             let vg_eff_arg = vmulq_f64(cg_v, v_g);

//             let (ln1p_g, sigma_g) = softplus_and_sigma(vg_eff_arg);

//             let vg_eff = vpowfq_f64(vdivq_f64(ln1p_g, cg_v), E);

//             let ig = vaddq_f64(vmulq_f64(gg_v, vg_eff), ig0_v);
//             let ip = vsubq_f64(i_k, ig);

//             let ratio_k     = vdivq_f64(v_eff, ln1p_k);
//             let dik_dveff_raw = vmulq_f64(vmulq_f64(vmulq_f64(g_v, vdupq_n_f64(Y)), ratio_k), sigma_k);
//             let ln1p_k_zero = vceqq_f64(ln1p_k, zero);               // mask: ln1p_k == 0
//             let dik_dveff   = vbslq_f64(ln1p_k_zero, zero, dik_dveff_raw);

//             let g_p = vmaxq_f64(vdivq_f64(vmulq_f64(dik_dveff, c_v), mu_v), eps);

//             let ratio_g      = vdivq_f64(vg_eff, ln1p_g);
//             let dig_dvg_raw  = vmulq_f64(vmulq_f64(vmulq_f64(gg_v, vdupq_n_f64(E)), ratio_g), sigma_g);
//             let ln1p_g_zero  = vceqq_f64(ln1p_g, zero);
//             let dig_dvg      = vbslq_f64(ln1p_g_zero, zero, dig_dvg_raw);

//             let dik_dvg = vmulq_f64(dik_dveff, c_v);

//             let g_g  = vmaxq_f64(vsubq_f64(dik_dvg, dig_dvg), eps);
//             let g_ig = vmaxq_f64(dig_dvg, eps);

//             SimdState { ip, ig, g_p, g_g, g_ig }
//         }
//     }
// }
