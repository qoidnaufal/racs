const BOLTZMANN: f64 = 1.380649e-23;
const CHARGE: f64 = 1.602176634e-19;
const TEMPERATURE: f64 = 300.15;
const VT: f64 = BOLTZMANN * TEMPERATURE / CHARGE;

pub const G_MIN: f64 = 1e-12;

#[derive(Clone, Copy)]
pub enum Transistor {
    MPSA63,
    MPSA70,
    MPSA20,
    QMPSA20,
}

impl Transistor {
    pub fn gummel_poon(self, v_b: f64, v_c: f64, v_e: f64, v_be_prev: f64, v_bc_prev: f64) -> GummelPoon {
        self.params().gummel_poon(v_b, v_c, v_e, v_be_prev, v_bc_prev)
    }

    #[inline(always)]
    pub const fn params(self) -> &'static Params {
        match self {
            Self::MPSA63 => &MPSA63,
            Self::MPSA70 => &MPSA70,
            Self::MPSA20 => &MPSA20,
            Self::QMPSA20 => &QMPSA20,
        }
    }

    pub const fn sign(self) -> f64 {
        self.params().polarity.sign()
    }

    pub const fn cjc(self) -> f64 {
        match self {
            Self::MPSA63 => 6.96e-12,
            Self::MPSA70 => 8.7e-12,
            Self::MPSA20 => 4.1e-12,
            Self::QMPSA20 => 4e-12,
        }
    }

    pub const fn cje(self) -> f64 {
        match self {
            Self::MPSA63 => 132e-12,
            Self::MPSA70 => 11.8e-12,
            Self::MPSA20 => 13.05e-12,
            Self::QMPSA20 => 1.3e-11,
        }
    }

    pub const fn rb(self) -> f64 {
        match self {
            Transistor::MPSA63 => 3.2,
            Transistor::MPSA70 => 2.2,
            Transistor::MPSA20 => 9.0,
            Transistor::QMPSA20 => 0.56,
        }
    }

    pub const fn rc(self) -> f64 {
        match self {
            Transistor::MPSA63 => 0.32,
            Transistor::MPSA70 => 2.251,
            Transistor::MPSA20 => 1.445,
            Transistor::QMPSA20 => 0.25,
        }
    }

    pub const fn re(self) -> f64 {
        match self {
            Transistor::MPSA63 => 0.8,
            Transistor::MPSA70 => 0.3,
            Transistor::MPSA20 => 0.35,
            Transistor::QMPSA20 => 0.6,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Polarity {
    Npn,
    Pnp,
}

impl Polarity {
    pub const fn sign(self) -> f64 {
        match self {
            Polarity::Npn => 1.0,
            Polarity::Pnp => -1.0,
        }
    }
}

pub struct Params {
    pub polarity: Polarity,
    /// Transport saturation Current
    pub i_s: f64,
    /// Forward Current gain
    pub beta_f: f64,
    /// Reverse Current gain
    pub beta_r: f64,
    /// Forward early Voltage
    pub va_f: f64,
    /// Reverse early Voltage
    pub va_r: f64,
    /// Forward knee Current
    pub ikf: f64,
    /// Reverse knee Current
    pub ikr: f64,
    /// Base-emitter saturation Current
    pub is_be: f64,
    /// Base-collector saturation Current
    pub is_bc: f64,

    // /// Forward emission coefficient
    // pub nf: f64,
    // /// Reverse emission coefficient
    // pub nr: f64,
    // /// B-E leakage emission coefficient
    // pub ne: f64,
    // /// B-C leakage emission coefficient
    // pub nc: f64,

    vt_nf: f64,
    vt_nr: f64,
    vt_nc: f64,
    vt_ne: f64,
}

/// MPSA63 PNP Darlington
/// + IS=600E-15 NF=1 BF=255 VAF=98.6 IKF=.24 ISE=14.8P NE=2
/// + BR=4 NR=1 VAR=40 IKR=.36 RE=.8 RB=3.2 RC=.32 XTB=1.5
/// + CJE=132P VJE=.74 MJE=.45 CJC=6.96P VJC=1.1 MJC=.24 TF=60.3N TR=2.6U
pub const MPSA63: Params = Params {
    polarity: Polarity::Pnp,
    i_s: 600e-15,
    beta_f: 255.0,
    beta_r: 4.0,
    va_f: 98.6,
    va_r: 40.0,
    ikf: 0.24,
    ikr: 0.36,
    is_be: 14.8e-12,
    is_bc: 0.0,

    // nf: 1.0,
    // nr: 1.0,
    // nc: 2.0,
    // ne: 2.0,

    vt_nf: VT * 1.0,
    vt_nr: VT * 1.0,
    vt_nc: VT * 2.0,
    vt_ne: VT * 2.0,
};

/// MPSA70 PNP
/// + IS=28.000E-15 ISE=24.903E-15 ISC=0.125E-12 XTI=3.300
/// + BF=284.436 BR=4.800 IKF=0.380 IKR=0.932 XTB=1.600
/// + VAF=43.0 VAR=6.960 VJE=1.0 VJC=0.900
/// + RE=0.300 RC=2.251 RB=2.200 RBM=1.500 IRB=0.100E-3
/// + CJE=11.800E-12 CJC=8.700E-12 XCJC=0.650 FC=0.750
/// + NF=1.0 NR=1.005 NE=2.234 NC=2.074 MJE=0.435 MJC=0.600
/// + TF=0.600E-9 TR=2.604E-9 PTF=1.0 ITF=0.314 VTF=2.0 XTF=6.500
/// + EG=1.110 KF=1E-9 AF=1
pub const MPSA70: Params = Params {
    polarity: Polarity::Pnp,
    i_s: 28.0e-15,
    beta_f: 284.436,
    beta_r: 4.8,
    va_f: 43.0,
    va_r: 6.96,
    ikf: 0.380,
    ikr: 0.932,
    is_be: 24.903e-15,
    is_bc: 0.125e-12,

    // nf: 1.0,
    // nr: 1.005,
    // nc: 2.074,
    // ne: 2.234,

    vt_nf: VT * 1.0,
    vt_nr: VT * 1.005,
    vt_nc: VT * 2.074,
    vt_ne: VT * 2.234,
};

/// MPSA20 NPN
/// + IS=45.000E-15 ISE=55.668E-15 ISC=1.084E-12 XTI=3.200
/// + BF=516.544 BR=7.745 IKF=0.708 IKR=1.0 XTB=1.400
/// + VAF=74.0 VAR=14.0 VJE=0.690 VJC=0.750
/// + RE=0.350 RC=1.445 RB=9.0 RBM=4.500 IRB=0.100E-3
/// + CJE=13.050E-12 CJC=4.100E-12 XCJC=0.650 FC=0.750
/// + NF=1.010 NR=1.015 NE=2.567 NC=4.063 MJE=0.375 MJC=0.420
/// + TF=0.620E-9 TR=50.72E-9 PTF=1.0 ITF=0.720 VTF=1.0 XTF=68.0
/// + EG=1.110 KF=1E-9 AF=1
/// + VCEO=40 ICRATING=100M
pub const MPSA20: Params = Params {
    polarity: Polarity::Npn,
    i_s: 45.0e-15,
    beta_f: 516.544,
    beta_r: 7.745,
    va_f: 74.0,
    va_r: 14.0,
    ikf: 0.708,
    ikr: 1.0,
    is_be: 55.668e-15,
    is_bc: 1.084e-12,

    // nf: 1.010,
    // nr: 1.015,
    // nc: 4.063,
    // ne: 2.567,

    vt_nf: VT * 1.010,
    vt_nr: VT * 1.015,
    vt_nc: VT * 4.063,
    vt_ne: VT * 2.567,
};

/// QMPSA20 NPN
/// + IS=1.8E-14 BF=400 NF=0.9955 VAF=80 IKF=0.14 ISE=5E-14 
/// + NE=1.46 BR=35.5 NR=1.005 VAR=12.5 IKR=0.03 ISC=1.72E-13 NC=1.27 RB=0.56 
/// + RE=0.6 RC=0.25 CJE=1.3E-11 TF=6.4E-10 CJC=4E-12 VJC=0.54 TR=5.072E-8
pub const QMPSA20: Params = Params {
    polarity: Polarity::Npn,
    i_s: 1.8e-14,
    beta_f: 400.0,
    beta_r: 35.5,
    va_f: 80.0,
    va_r: 12.5,
    ikf: 0.14,
    ikr: 0.03,
    is_be: 5e-14,
    is_bc: 1.72e-13,

    // nf: 0.9955,
    // nr: 1.005,
    // nc: 1.27,
    // ne: 1.46,

    vt_nf: VT * 0.9955,
    vt_nr: VT * 1.005,
    vt_nc: VT * 1.27,
    vt_ne: VT * 1.46,
};

// =========================================================================
// utils
// =========================================================================

#[inline]
fn calc_i_g(v: f64, n_vt: f64, i_s: f64) -> (f64, f64) {
    const LIMIT: f64 = 0.8;
    if v > LIMIT {
        let e = (LIMIT / n_vt).exp();
        let i_crit = i_s * (e - 1.0);
        let g = i_s / n_vt * e;
        (i_crit + g * (v - LIMIT), g)
    } else {
        let e = (v / n_vt).exp();
        let g = i_s / n_vt * e;
        (i_s * (e - 1.0), g)
    }
}

#[inline]
fn pnjlim(v_new: f64, v_old: f64, n_vt: f64) -> f64 {
    const VCRIT: f64 = 0.8f64;
    if v_new > VCRIT && (v_new - v_old).abs() > 2.0 * n_vt {
        if v_old > 0.0 {
            let arg = 1.0 + (v_new - v_old) / n_vt;
            if arg > 0.0 {
                v_old + n_vt * arg.ln()
            } else {
                VCRIT
            }
        } else {
            n_vt * (v_new / n_vt).ln()
        }
    } else {
        v_new
    }
}

// =========================================================================
// Neon utils
// =========================================================================

#[inline]
#[cfg(target_feature = "neon")]
fn simd_calc_i_g_x2(
    v: float64x2_t,
    n_vt: float64x2_t,
    i_s: float64x2_t,
    limit: float64x2_t,
) -> (float64x2_t, float64x2_t) {
    unsafe {
        let mask = vcgtq_f64(v, limit);

        let v_minus_limit = vsubq_f64(v, limit);
        let v_clamped = vminq_f64(v, limit);
        let e = math::simd::exp_x2(vdivq_f64(v_clamped, n_vt));

        let i = vmulq_f64(i_s, vsubq_f64(e, vdupq_n_f64(1.0)));
        let g = vdivq_f64(vmulq_f64(i_s, e), n_vt);
        let i_crit = vfmaq_f64(i, g, v_minus_limit);
        let i_final = vbslq_f64(mask, i_crit, i);

        (i_final, g)
    }
}

#[inline]
#[cfg(target_feature = "neon")]
fn simd_calc_i_g_x4(
    v: float64x2x2_t,
    n_vt: float64x2x2_t,
    i_s: float64x2x2_t,
    limit: float64x2_t,
) -> (float64x2x2_t, float64x2x2_t) {
    let (i0, g0) = simd_calc_i_g_x2(v.0, n_vt.0, i_s.0, limit);
    let (i1, g1) = simd_calc_i_g_x2(v.1, n_vt.1, i_s.1, limit);
    (float64x2x2_t(i0, i1), float64x2x2_t(g0, g1))
}

#[inline]
#[cfg(target_feature = "neon")]
fn simd_pnjlim_x2(
    v_new: float64x2_t,
    v_old: float64x2_t,
    n_vt: float64x2_t,
    v_crit: float64x2_t,
    zero: float64x2_t,
    one: float64x2_t,
) -> float64x2_t {
    unsafe {
        let two_vt = vaddq_f64(n_vt, n_vt);
        let diff = vsubq_f64(v_new, v_old);
        let abs_diff = vabsq_f64(diff);

        let needs_limit = vandq_u64(vcgtq_f64(v_new, v_crit), vcgtq_f64(abs_diff, two_vt));

        // branch A (v_old > 0): v_old + n_vt * ln(1 + diff/n_vt), else v_crit if arg <= 0
        let arg = vaddq_f64(one, vdivq_f64(diff, n_vt));
        let arg_positive = vcgtq_f64(arg, zero);
        let log_arg = math::simd::ln_x2(vmaxq_f64(arg, vdupq_n_f64(1e-300)));
        let branch_a = vbslq_f64(arg_positive, vfmaq_f64(v_old, n_vt, log_arg), v_crit);

        // branch B (v_old <= 0): n_vt * ln(v_new / n_vt)   (safe: v_new > v_crit > 0 here)
        let ratio = vdivq_f64(v_new, n_vt);
        let branch_b = vmulq_f64(n_vt, math::simd::ln_x2(ratio));

        let v_old_positive = vcgtq_f64(v_old, zero);
        let limited = vbslq_f64(v_old_positive, branch_a, branch_b);

        vbslq_f64(needs_limit, limited, v_new)
    }
}

#[inline]
#[cfg(target_feature = "neon")]
fn simd_pnjlim_x4(
    v_new: float64x2x2_t,
    v_old: float64x2x2_t,
    n_vt: float64x2x2_t,
    v_crit: float64x2_t,
    zero: float64x2_t,
    one: float64x2_t,
) -> float64x2x2_t {
    float64x2x2_t(
        simd_pnjlim_x2(v_new.0, v_old.0, n_vt.0, v_crit, zero, one),
        simd_pnjlim_x2(v_new.1, v_old.1, n_vt.1, v_crit, zero, one),
    )
}

// =========================================================================
// Gummel-Poon
// =========================================================================

pub struct GummelPoon {
    /// Ibe - g_pi * Vbe
    pub i_be_eq: f64,
    /// Ibc - g_mu * Vbc
    pub i_bc_eq: f64, // maybe not necessary?
    /// It - g_m * Vbe - g_o * Vce
    pub i_ce_eq: f64,

    /// dIbc/dV_bc
    pub g_mu: f64,
    /// dIbe/dV_be
    pub g_pi: f64,
    /// dIt/dVce
    pub g_o: f64,
    /// dIt/dVbe
    pub g_m: f64,

    // --- for pnjlim ---
    pub v_be: f64,
    pub v_bc: f64,
}

impl Params {
    pub fn sign(&self) -> f64 {
        self.polarity.sign()
    }

    #[inline]
    fn gummel_poon(&self, v_b: f64, v_c: f64, v_e: f64, v_be_prev: f64, v_bc_prev: f64) -> GummelPoon {
        let sign = self.polarity.sign();

        let v_be = (v_b - v_e) * sign;
        let v_ce = (v_c - v_e) * sign;
        let v_bc = v_be - v_ce;

        let mut out = self.gummel_poon_inner(v_be, v_ce, v_bc, v_be_prev, v_bc_prev);

        out.i_be_eq *= sign;
        out.i_bc_eq *= sign;
        out.i_ce_eq *= sign;
        out
    }

    #[inline(always)]
    fn gummel_poon_inner(
        &self,
        v_be: f64,
        v_ce: f64,
        v_bc: f64,
        v_be_prev: f64,
        v_bc_prev: f64,
    ) -> GummelPoon {
        let v_be = pnjlim(v_be, v_be_prev, self.vt_nf);
        let v_bc = pnjlim(v_bc, v_bc_prev, self.vt_nr);

        let (i_f, g_if) = calc_i_g(v_be, self.vt_nf, self.i_s);
        let (i_r, g_ir) = calc_i_g(v_bc, self.vt_nr, self.i_s);

        let q1 = 1.0 / (1.0 - v_be / self.va_r - v_bc / self.va_f).max(G_MIN);
        let q2 = i_f / self.ikf + i_r / self.ikr;
        let inner = q2.mul_add(4.0, 1.0);
        let sqrt = inner.sqrt();
        let qb = q1 / 2.0 * (1.0 + sqrt);

        let i_bei = i_f / self.beta_f;
        let i_bci = i_r / self.beta_r;
        let i_t = (i_f - i_r) / qb;

        let g_bei = g_if / self.beta_f;
        let g_bci = g_ir / self.beta_r;

        let (i_ben, g_ben) = calc_i_g(v_be, self.vt_ne, self.is_be);

        let i_be = i_bei + i_ben;
        let g_pi = (g_bei + g_ben).max(G_MIN);

        let (i_bcn, g_bcn) = calc_i_g(v_bc, self.vt_nc, self.is_bc);

        let i_bc = i_bci + i_bcn;
        let g_mu = (g_bci + g_bcn).max(G_MIN);

        let dqb_dvbe = q1 * (qb / self.va_r + g_if / (self.ikf * sqrt));
        let dqb_dvbc = q1 * (qb / self.va_f + g_ir / (self.ikr * sqrt));

        let g_o_raw = 1.0 / qb * dqb_dvbc.mul_add(i_t, g_ir);
        let g_o = g_o_raw.max(G_MIN);
        let g_m = 1.0 / qb * (g_if - i_t * dqb_dvbe) - g_o_raw;

        let i_be_eq = i_be - g_pi * v_be;
        let i_bc_eq = i_bc - g_mu * v_bc;
        let i_ce_eq = i_t - g_m * v_be - g_o * v_ce;

        GummelPoon {
            i_be_eq,
            i_bc_eq,
            i_ce_eq,
            g_mu,
            g_pi,
            g_o,
            g_m,
            v_be,
            v_bc,
        }
    }
}

// =========================================================================
// Neon simd Params
// =========================================================================

pub struct SimdParams<const N: usize> {
    sign: [f64; N],
    i_s: [f64; N],
    beta_f: [f64; N],
    beta_r: [f64; N],
    va_f: [f64; N],
    va_r: [f64; N],
    ikf: [f64; N],
    ikr: [f64; N],
    is_be: [f64; N],
    is_bc: [f64; N],

    vt_nf: [f64; N],
    vt_nr: [f64; N],
    vt_nc: [f64; N],
    vt_ne: [f64; N],
}

#[cfg(target_feature = "neon")]
struct NeonParamsx4 {
    sign: float64x2x2_t,
    i_s: float64x2x2_t,
    beta_f: float64x2x2_t,
    beta_r: float64x2x2_t,
    va_f: float64x2x2_t,
    va_r: float64x2x2_t,
    ikf: float64x2x2_t,
    ikr: float64x2x2_t,
    is_be: float64x2x2_t,
    is_bc: float64x2x2_t,

    vt_nf: float64x2x2_t,
    vt_nr: float64x2x2_t,
    vt_nc: float64x2x2_t,
    vt_ne: float64x2x2_t,
}

impl SimdParams<4> {
    pub const fn new(devices: [Transistor; 4]) -> Self {
        let p1 = devices[0].params();
        let p2 = devices[1].params();
        let p3 = devices[2].params();
        let p4 = devices[3].params();

        Self {
            sign: [p1.polarity.sign(), p2.polarity.sign(), p3.polarity.sign(), p4.polarity.sign()],
            beta_f: [p1.beta_f, p2.beta_f, p3.beta_f, p4.beta_f],
            beta_r: [p1.beta_r, p2.beta_r, p3.beta_r, p4.beta_r],
            va_f: [p1.va_f, p2.va_f, p3.va_f, p4.va_f],
            va_r: [p1.va_r, p2.va_r, p3.va_r, p4.va_r],
            i_s: [p1.i_s, p2.i_s, p3.i_s, p4.i_s],
            ikf: [p1.ikf, p2.ikf, p3.ikf, p4.ikf],
            ikr: [p1.ikr, p2.ikr, p3.ikr, p4.ikr],
            is_be: [p1.is_be, p2.is_be, p3.is_be, p4.is_be],
            is_bc: [p1.is_bc, p2.is_bc, p3.is_bc, p4.is_bc],
            vt_nf: [p1.vt_nf, p2.vt_nf, p3.vt_nf, p4.vt_nf],
            vt_nr: [p1.vt_nr, p2.vt_nr, p3.vt_nr, p4.vt_nr],
            vt_nc: [p1.vt_nc, p2.vt_nc, p3.vt_nc, p4.vt_nc],
            vt_ne: [p1.vt_ne, p2.vt_ne, p3.vt_ne, p4.vt_ne],
        }
    }

    #[inline]
    #[cfg(target_feature = "neon")]
    fn as_neon_params_x4(&self) -> NeonParamsx4 {
        unsafe {
            NeonParamsx4 {
                sign: vld1q_f64_x2(self.sign.as_ptr()),
                i_s: vld1q_f64_x2(self.i_s.as_ptr()),
                beta_f: vld1q_f64_x2(self.beta_f.as_ptr()),
                beta_r: vld1q_f64_x2(self.beta_r.as_ptr()),
                va_f: vld1q_f64_x2(self.va_f.as_ptr()),
                va_r: vld1q_f64_x2(self.va_r.as_ptr()),
                ikf: vld1q_f64_x2(self.ikf.as_ptr()),
                ikr: vld1q_f64_x2(self.ikr.as_ptr()),
                is_be: vld1q_f64_x2(self.is_be.as_ptr()),
                is_bc: vld1q_f64_x2(self.is_bc.as_ptr()),
                vt_nf: vld1q_f64_x2(self.vt_nf.as_ptr()),
                vt_nr: vld1q_f64_x2(self.vt_nr.as_ptr()),
                vt_nc: vld1q_f64_x2(self.vt_nc.as_ptr()),
                vt_ne: vld1q_f64_x2(self.vt_ne.as_ptr()),
            }
        }
    }
}

// =========================================================================
// Neon simd Gummel-Poon
// =========================================================================

pub struct SimdGummelPoon<const N: usize> {
    /// Ibe - g_pi * Vbe
    pub i_be_eq: [f64; N],
    /// Ibc - g_mu * Vbc
    pub i_bc_eq: [f64; N],
    /// It - g_m * Vbe - g_o * Vce
    pub i_ce_eq: [f64; N],

    /// dIbc/dV_bc
    pub g_mu: [f64; N],
    /// dIbe/dV_be
    pub g_pi: [f64; N],
    /// dIt/dVce
    pub g_o: [f64; N],
    /// dIt/dVbe
    pub g_m: [f64; N],

    // --- for pnjlim ---
    pub v_be: [f64; N],
    pub v_bc: [f64; N],
}

#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;

#[cfg(target_feature = "neon")]
impl SimdGummelPoon<4> {
    #[inline(always)]
    pub fn calc4(
        params: &SimdParams<4>,
        v_b: [f64; 4],
        v_c: [f64; 4],
        v_e: [f64; 4],
        v_be_prev: [f64; 4],
        v_bc_prev: [f64; 4],
    ) -> SimdGummelPoon<4> {
        unsafe {
            let params = params.as_neon_params_x4();

            let v_b_vec = vld1q_f64_x2(v_b.as_ptr());
            let v_c_vec = vld1q_f64_x2(v_c.as_ptr());
            let v_e_vec = vld1q_f64_x2(v_e.as_ptr());

            let v_be = math::simd::vmulq_f64x4(params.sign, math::simd::vsubq_f64x4(v_b_vec, v_e_vec));
            let v_ce = math::simd::vmulq_f64x4(params.sign, math::simd::vsubq_f64x4(v_c_vec, v_e_vec));
            let v_bc = math::simd::vsubq_f64x4(v_be, v_ce);

            Self::simd_4_inner(
                params,
                v_be,
                v_ce,
                v_bc,
                vld1q_f64_x2(v_be_prev.as_ptr()),
                vld1q_f64_x2(v_bc_prev.as_ptr()),
            )
        }
    }

    #[inline]
    fn simd_4_inner(
        params: NeonParamsx4,
        v_be: float64x2x2_t,
        v_ce: float64x2x2_t,
        v_bc: float64x2x2_t,
        v_be_prev: float64x2x2_t,
        v_bc_prev: float64x2x2_t,
    ) -> SimdGummelPoon<4> {
        unsafe {
            let limit = vdupq_n_f64(0.8);
            let zero = vdupq_n_f64(0.0);
            let one = vdupq_n_f64(1.0);
            let two = vdupq_n_f64(2.0);
            let four = vdupq_n_f64(4.0);
            let g_min = vdupq_n_f64(G_MIN); // 1e-12

            let v_be = simd_pnjlim_x4(v_be, v_be_prev, params.vt_nf, limit, zero, one);
            let v_bc = simd_pnjlim_x4(v_bc, v_bc_prev, params.vt_nr, limit, zero, one);

            let (i_f, g_if) = simd_calc_i_g_x4(v_be, params.vt_nf, params.i_s, limit);
            let (i_r, g_ir) = simd_calc_i_g_x4(v_bc, params.vt_nr, params.i_s, limit);

            let denom = float64x2x2_t(
                vsubq_f64(vsubq_f64(one, vdivq_f64(v_be.0, params.va_r.0)), vdivq_f64(v_bc.0, params.va_f.0)),
                vsubq_f64(vsubq_f64(one, vdivq_f64(v_be.1, params.va_r.1)), vdivq_f64(v_bc.1, params.va_f.1)),
            );
            let q_1 = math::simd::vdivq_f64x2x4(one, math::simd::vmaxq_f64x4x2(denom, g_min));
            let q_2 = math::simd::vaddq_f64x4(
                math::simd::vdivq_f64x4(i_f, params.ikf),
                math::simd::vdivq_f64x4(i_r, params.ikr)
            );
            let inner = float64x2x2_t(vfmaq_f64(one, q_2.0, four), vfmaq_f64(one, q_2.1, four));
            let sqrt = math::simd::vsqrtq_f64x4(math::simd::vmaxq_f64x4x2(inner, zero));
            let qb = float64x2x2_t(
                vmulq_f64(vdivq_f64(q_1.0, two), vaddq_f64(one, sqrt.0)),
                vmulq_f64(vdivq_f64(q_1.1, two), vaddq_f64(one, sqrt.1)),
            );

            let i_bei = math::simd::vdivq_f64x4(i_f, params.beta_f);
            let i_bci = math::simd::vdivq_f64x4(i_r, params.beta_r);
            let i_t = math::simd::vdivq_f64x4(math::simd::vsubq_f64x4(i_f, i_r), qb);

            let g_bei = math::simd::vdivq_f64x4(g_if, params.beta_f);
            let g_bci = math::simd::vdivq_f64x4(g_ir, params.beta_r);

            let (i_ben, g_ben) = simd_calc_i_g_x4(v_be, params.vt_ne, params.is_be, limit);
            let (i_bcn, g_bcn) = simd_calc_i_g_x4(v_bc, params.vt_nc, params.is_bc, limit);

            let i_be = math::simd::vaddq_f64x4(i_bei, i_ben);
            let g_pi = math::simd::vmaxq_f64x4x2(math::simd::vaddq_f64x4(g_bei, g_ben), g_min);

            let i_bc = math::simd::vaddq_f64x4(i_bci, i_bcn);
            let g_mu = math::simd::vmaxq_f64x4x2(math::simd::vaddq_f64x4(g_bci, g_bcn), g_min);

            let dqb_dvbe = math::simd::vmulq_f64x4(
                q_1,
                math::simd::vaddq_f64x4(
                    math::simd::vdivq_f64x4(qb, params.va_r),
                    math::simd::vdivq_f64x4(g_if, math::simd::vmulq_f64x4(params.ikf, sqrt))
                )
            );
            let dqb_dvbc = math::simd::vmulq_f64x4(
                q_1,
                math::simd::vaddq_f64x4(
                    math::simd::vdivq_f64x4(qb, params.va_f),
                    math::simd::vdivq_f64x4(g_ir, math::simd::vmulq_f64x4(params.ikr, sqrt))
                )
            );

            let g_o_raw = math::simd::vdivq_f64x4(math::simd::vfmaq_f64x4(g_ir, i_t, dqb_dvbc), qb);
            let g_o = math::simd::vmaxq_f64x4x2(g_o_raw, g_min);
            let g_m = math::simd::vsubq_f64x4(
                math::simd::vdivq_f64x4(math::simd::vfmsq_f64x4(g_if, i_t, dqb_dvbe), qb),
                g_o_raw
            );

            let i_be_eq = math::simd::transmute_f64x4(
                math::simd::vmulq_f64x4(math::simd::vfmsq_f64x4(i_be, g_pi, v_be), params.sign)
            );

            let i_bc_eq = math::simd::transmute_f64x4(
                math::simd::vmulq_f64x4(math::simd::vfmsq_f64x4(i_bc, g_mu, v_bc), params.sign)
            );

            let i_ce_eq = math::simd::transmute_f64x4(
                math::simd::vmulq_f64x4(
                    math::simd::vfmsq_f64x4(
                        math::simd::vfmsq_f64x4(i_t, g_m, v_be),
                        g_o,
                        v_ce,
                    ),
                    params.sign
                )
            );

            let g_mu = math::simd::transmute_f64x4(g_mu);
            let g_pi = math::simd::transmute_f64x4(g_pi);
            let g_o = math::simd::transmute_f64x4(g_o);
            let g_m = math::simd::transmute_f64x4(g_m);

            SimdGummelPoon {
                i_be_eq,
                i_bc_eq,
                i_ce_eq,
                g_mu,
                g_pi,
                g_o,
                g_m,
                v_be: math::simd::transmute_f64x4(v_be),
                v_bc: math::simd::transmute_f64x4(v_bc),
            }
        }
    }
}

// =========================================================================
// Ebers-Moll
// =========================================================================

impl Transistor {
    pub fn ebers_moll(self, v_b: f64, v_c: f64, v_e: f64, v_be_prev: f64, v_bc_prev: f64) -> EbersMoll {
        match self {
            Self::MPSA63 => MPSA63.ebers_moll(v_b, v_c, v_e, v_be_prev, v_bc_prev),
            Self::MPSA70 => MPSA70.ebers_moll(v_b, v_c, v_e, v_be_prev, v_bc_prev),
            Self::MPSA20 => MPSA20.ebers_moll(v_b, v_c, v_e, v_be_prev, v_bc_prev),
            Self::QMPSA20 => QMPSA20.ebers_moll(v_b, v_c, v_e, v_be_prev, v_bc_prev),
        }
    }
}

pub struct EbersMoll {
    pub ic_eq: f64,
    pub ib_eq: f64,

    /// dIc/dVbe
    pub g_m: f64,
    /// dIb/dVbe
    pub g_pi: f64,
    /// dIb/dVbc
    pub g_mu: f64,
    /// dIc/dVbc
    pub g_mr: f64,

    pub det_inv: f64,

    // --- for pnjlim ---
    pub v_be: f64,
    pub v_bc: f64,
}

impl Params {
    #[inline]
    fn ebers_moll(&self, v_b: f64, v_c: f64, v_e: f64, v_be_prev: f64, v_bc_prev: f64) -> EbersMoll {
        let sign = self.polarity.sign();

        let v_be_nodal = v_b - v_e;
        let v_ce_nodal = v_c - v_e;

        let v_be = v_be_nodal * sign;
        let v_bc = v_be - v_ce_nodal * sign;

        let v_be = pnjlim(v_be, v_be_prev, VT);
        let v_bc = pnjlim(v_bc, v_bc_prev, VT);

        let (i_f, g_be) = calc_i_g(v_be, VT, self.i_s);
        let (i_r, g_bc) = calc_i_g(v_bc, VT, self.i_s);

        let if_bf = i_f / self.beta_f;
        let ir_br = i_r / self.beta_r;

        let alpha_r = self.beta_r + 1.0;

        let i_b = if_bf + ir_br;
        let i_c = i_f - ir_br * alpha_r;

        let dib_dvbe = (g_be / self.beta_f).max(1e-12);
        let dib_dvbc = (g_bc / self.beta_r).max(1e-12);
        let dic_dvbe = g_be.max(1e-12);
        let dic_dvbc = -g_bc / alpha_r / self.beta_r;

        let det_inv = 1.0 / (dib_dvbe * dic_dvbc - dic_dvbe * dib_dvbc);

        let ic_eq = (i_c - dic_dvbe * v_be - dic_dvbc * v_bc) * sign;
        let ib_eq = (i_b - dib_dvbe * v_be - dib_dvbc * v_bc) * sign;

        EbersMoll {
            ic_eq,
            ib_eq,
            g_pi: dib_dvbe,
            g_mu: dib_dvbc,
            g_m: dic_dvbe,
            g_mr: dic_dvbc,
            det_inv,
            v_be,
            v_bc,
        }
    }
}

// =========================================================================
// Simd Ebers-Moll
// =========================================================================

pub struct SimdEbersMoll<const N: usize> {
    pub ic_eq: [f64; N],
    pub ib_eq: [f64; N],

    /// dIc/dVbe
    pub g_m: [f64; N],
    /// dIc/dVce
    pub g_o: [f64; N],
    /// dIb/dVbe
    pub g_pi: [f64; N],
    /// dIb/dVbc
    pub g_mu: [f64; N],
    /// dIc/dVbc
    pub g_mr: [f64; N],

    // --- for pnjlim ---
    pub v_be: [f64; N],
    pub v_bc: [f64; N],
}

#[cfg(target_feature = "neon")]
impl SimdEbersMoll<4> {
    #[inline(always)]
    pub fn calc4(
        params: &SimdParams<4>,
        v_b: [f64; 4],
        v_c: [f64; 4],
        v_e: [f64; 4],
        v_be_prev: [f64; 4],
        v_bc_prev: [f64; 4],
    ) -> Self {
        unsafe {
            let v_b_vec = vld1q_f64_x2(v_b.as_ptr());
            let v_c_vec = vld1q_f64_x2(v_c.as_ptr());
            let v_e_vec = vld1q_f64_x2(v_e.as_ptr());

            let v_be_nodal = math::simd::vsubq_f64x4(v_b_vec, v_e_vec);
            let v_ce_nodal = math::simd::vsubq_f64x4(v_c_vec, v_e_vec);
            let v_bc_nodal = math::simd::vsubq_f64x4(v_be_nodal, v_ce_nodal);

            Self::simd4_inner(
                params.as_neon_params_x4(),
                v_be_nodal,
                v_ce_nodal,
                v_bc_nodal,
                vld1q_f64_x2(v_be_prev.as_ptr()),
                vld1q_f64_x2(v_bc_prev.as_ptr())
            )
        }
    }

    #[inline(always)]
    fn simd4_inner(
        params: NeonParamsx4,
        v_be_nodal: float64x2x2_t,
        v_ce_nodal: float64x2x2_t,
        v_bc_nodal: float64x2x2_t,
        v_be_prev: float64x2x2_t,
        v_bc_prev: float64x2x2_t,
    ) -> Self {
        unsafe {
            let limit = vdupq_n_f64(0.8);
            let zero = vdupq_n_f64(0.0);
            let one = vdupq_n_f64(1.0);
            let guard = vdupq_n_f64(1e-12);

            let v_be = math::simd::vmulq_f64x4(v_be_nodal, params.sign);
            let v_bc = math::simd::vfmsq_f64x4(v_be, v_ce_nodal, params.sign);

            let v_be = simd_pnjlim_x4(v_be, v_be_prev, params.vt_nf, limit, zero, one);
            let v_bc = simd_pnjlim_x4(v_bc, v_bc_prev, params.vt_nr, limit, zero, one);

            let (i_f, g_be) = simd_calc_i_g_x4(v_be, params.vt_nf, params.is_be, limit);
            let (i_r, g_bc) = simd_calc_i_g_x4(v_bc, params.vt_nf, params.is_bc, limit);

            let bf1_rec = math::simd::vdivq_f64x2x4(one, math::simd::vaddq_f64x4x2(params.beta_f, one));
            let i_bf_1 = math::simd::vmulq_f64x4(i_f, bf1_rec);
            let i_bf_2 = math::simd::vmulq_f64x4(params.beta_f, i_bf_1);

            let i_b = math::simd::vfmaq_f64x4(i_bf_1, i_r, bf1_rec);
            let i_c = math::simd::vsubq_f64x4(i_bf_2, i_r);

            let g_o = math::simd::vdivq_f64x4(i_bf_2, params.va_f); // safe: all bjts in use have va_f > 0
            let g_pi = math::simd::vmulq_f64x4(g_be, bf1_rec);
            let g_m = math::simd::vmulq_f64x4(params.beta_f, g_pi);
            let g_mu = math::simd::vmulq_f64x4(g_bc, bf1_rec);
            let g_mr = math::simd::vnegq_f64x4(g_bc);

            let i_c = math::simd::vmulq_f64x4(i_c, params.sign);
            let ic_eq = math::simd::vfmsq_f64x4(
                math::simd::vfmsq_f64x4(math::simd::vfmsq_f64x4(i_c, g_m, v_be_nodal), g_mr, v_bc_nodal),
                g_o,
                v_ce_nodal
            );

            let i_b = math::simd::vmulq_f64x4(i_b, params.sign);
            let ib_eq = math::simd::vfmsq_f64x4(
                math::simd::vfmsq_f64x4(i_b, g_pi, v_be_nodal),
                g_mu,
                v_bc_nodal
            );

            Self {
                ic_eq: math::simd::transmute_f64x4(ic_eq),
                ib_eq: math::simd::transmute_f64x4(ib_eq),
                g_m: math::simd::transmute_f64x4(math::simd::vmaxq_f64x4x2(g_m, guard)),
                g_o: math::simd::transmute_f64x4(math::simd::vmaxq_f64x4x2(g_o, guard)),
                g_pi: math::simd::transmute_f64x4(math::simd::vmaxq_f64x4x2(g_pi, guard)),
                g_mu: math::simd::transmute_f64x4(math::simd::vmaxq_f64x4x2(g_mu, guard)),
                g_mr: math::simd::transmute_f64x4(g_mr),
                v_be: math::simd::transmute_f64x4(v_be),
                v_bc: math::simd::transmute_f64x4(v_bc),
            }
        }
    }
}

// =========================================================================
// Simd Ebers-Moll
// =========================================================================

pub struct SimdEbersMollv2<const N: usize> {
    pub ic_eq: [f64; N],
    pub ib_eq: [f64; N],

    /// dIb/dVbe
    pub g_pi: [f64; N],
    /// dIb/dVbc
    pub g_mu: [f64; N],
    /// dIc/dVbe
    pub g_m: [f64; N],
    /// dIc/dVbc
    pub g_mr: [f64; N],

    pub det_inv: [f64; N],

    // --- for pnjlim ---
    pub v_be: [f64; N],
    pub v_bc: [f64; N],
}

#[cfg(target_feature = "neon")]
impl SimdEbersMollv2<4> {
    #[inline(always)]
    pub fn calc4(
        params: &SimdParams<4>,
        v_b: [f64; 4],
        v_c: [f64; 4],
        v_e: [f64; 4],
        v_be_prev: [f64; 4],
        v_bc_prev: [f64; 4],
    ) -> Self {
        let v_b_vec = unsafe { vld1q_f64_x2(v_b.as_ptr()) };
        let v_c_vec = unsafe { vld1q_f64_x2(v_c.as_ptr()) };
        let v_e_vec = unsafe { vld1q_f64_x2(v_e.as_ptr()) };

        let v_be_nodal = math::simd::vsubq_f64x4(v_b_vec, v_e_vec);
        let v_ce_nodal = math::simd::vsubq_f64x4(v_c_vec, v_e_vec);

        Self::simd4_inner(
            params.as_neon_params_x4(),
            v_be_nodal,
            v_ce_nodal,
            unsafe { vld1q_f64_x2(v_be_prev.as_ptr()) },
            unsafe { vld1q_f64_x2(v_bc_prev.as_ptr()) }
        )
    }

    #[inline(always)]
    fn simd4_inner(
        params: NeonParamsx4,
        v_be_nodal: float64x2x2_t,
        v_ce_nodal: float64x2x2_t,
        v_be_prev: float64x2x2_t,
        v_bc_prev: float64x2x2_t,
    ) -> Self {
        let limit = unsafe { vdupq_n_f64(0.8) };
        let zero = unsafe { vdupq_n_f64(0.0) };
        let one = unsafe { vdupq_n_f64(1.0) };
        let guard = unsafe { vdupq_n_f64(1e-12) };
        let vt = math::simd::vdupq_n_f64x4(VT);

        let v_be = math::simd::vmulq_f64x4(v_be_nodal, params.sign);
        let v_bc = math::simd::vfmsq_f64x4(v_be, v_ce_nodal, params.sign);
        let v_be = simd_pnjlim_x4(v_be, v_be_prev, vt, limit, zero, one);
        let v_bc = simd_pnjlim_x4(v_bc, v_bc_prev, vt, limit, zero, one);

        // i = i_s * (exp(v/vt) - 1)
        // g = i_s / vt * exp(v/vt)
        let (i_f, g_be) = simd_calc_i_g_x4(v_be, vt, params.i_s, limit);
        let (i_r, g_bc) = simd_calc_i_g_x4(v_bc, vt, params.i_s, limit);

        let if_bf = math::simd::vdivq_f64x4(i_f, params.beta_f);
        let ir_br = math::simd::vdivq_f64x4(i_r, params.beta_r);

        let alpha_r = math::simd::vaddq_f64x4x2(params.beta_r, one);

        let i_b = math::simd::vaddq_f64x4(if_bf, ir_br);
        let i_c = math::simd::vsubq_f64x4(i_f, math::simd::vmulq_f64x4(ir_br, alpha_r));

        let dib_dvbe = math::simd::vdivq_f64x4(g_be, params.beta_f);
        let dib_dvbc = math::simd::vdivq_f64x4(g_bc, params.beta_r);
        let dic_dvbc = math::simd::vmulq_f64x4(
            math::simd::vnegq_f64x4(g_bc),
            math::simd::vdivq_f64x4(alpha_r, params.beta_r)
        );

        let dib_dvbe = math::simd::vmaxq_f64x4x2(dib_dvbe, guard);
        let dib_dvbc = math::simd::vmaxq_f64x4x2(dib_dvbc, guard);
        let dic_dvbe = math::simd::vmaxq_f64x4x2(g_be, guard);

        let det = math::simd::vfmsq_f64x4(
            math::simd::vmulq_f64x4(dib_dvbe, dic_dvbc),
            dic_dvbe,
            dib_dvbc
        );

        let ic_eq = math::simd::vfmsq_f64x4(
            math::simd::vfmsq_f64x4(i_c, dic_dvbe, v_be),
            dic_dvbc,
            v_bc
        );

        let ib_eq = math::simd::vfmsq_f64x4(
            math::simd::vfmsq_f64x4(i_b, dib_dvbe, v_be),
            dib_dvbc,
            v_bc
        );

        Self {
            ic_eq: math::simd::transmute_f64x4(math::simd::vmulq_f64x4(params.sign, ic_eq)),
            ib_eq: math::simd::transmute_f64x4(math::simd::vmulq_f64x4(params.sign, ib_eq)),
            g_pi: math::simd::transmute_f64x4(dib_dvbe),
            g_mu: math::simd::transmute_f64x4(dib_dvbc),
            g_m: math::simd::transmute_f64x4(dic_dvbe),
            g_mr: math::simd::transmute_f64x4(dic_dvbc),
            det_inv: math::simd::transmute_f64x4(math::simd::vdivq_f64x2x4(one, det)),
            v_be: math::simd::transmute_f64x4(v_be),
            v_bc: math::simd::transmute_f64x4(v_bc),
        }
    }
}
