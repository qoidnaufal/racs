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
    pub fn gummel_poon(self, v_b: f64, v_c: f64, v_e: f64) -> GummelPoon {
        self.params().gummel_poon(v_b, v_c, v_e)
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
// Gummel-Poon
// =========================================================================

pub struct GummelPoon {
    /// Ibe - g_pi * Vbe
    pub i_be_eq: f64,
    /// Ibc - g_mu * Vbc
    pub i_bc_eq: f64,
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
}

impl Params {
    pub fn sign(&self) -> f64 {
        self.polarity.sign()
    }

    #[inline]
    fn gummel_poon(&self, v_b: f64, v_c: f64, v_e: f64) -> GummelPoon {
        let sign = self.polarity.sign();

        let v_be = ((v_b - v_e) * sign).min(0.8);
        let v_ce = ((v_c - v_e) * sign).min(0.8);
        let v_bc = v_be - v_ce;

        let mut out = self.gummel_poon_inner(v_be, v_ce, v_bc);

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
    ) -> GummelPoon {
        let arg_vbe = v_be / self.vt_nf;
        let arg_vbc = v_bc / self.vt_nr;
    
        let (exp_vbe_m1, exp_vbe) = safe_exp_m1(arg_vbe);
        let (exp_vbc_m1, exp_vbc) = safe_exp_m1(arg_vbc);

        let dexp_vbe = exp_vbe / self.vt_nf;
        let dexp_vbc = exp_vbc / self.vt_nr;

        let i_f = self.i_s * exp_vbe_m1;
        let i_r = self.i_s * exp_vbc_m1;

        let q1 = 1.0 / (1.0 - v_be / self.va_r - v_bc / self.va_f).max(G_MIN);
        let q2 = i_f / self.ikf + i_r / self.ikr;
        let inner = q2.mul_add(4.0, 1.0);
        let sqrt = inner.sqrt();
        let qb = q1 / 2.0 * (1.0 + sqrt);

        let i_bei = i_f / self.beta_f;
        let i_bci = i_r / self.beta_r;
        let i_t = (i_f - i_r) / qb;

        let g_if = self.i_s * dexp_vbe;
        let g_ir = self.i_s * dexp_vbc;
        let g_bei = g_if / self.beta_f;
        let g_bci = g_ir / self.beta_r;

        let (i_ben, g_ben) = {
            let (e_m1, e) = safe_exp_m1(v_be / self.vt_ne);
            (self.is_be * e_m1, self.is_be / self.vt_ne * e)
        };

        let i_be = i_bei + i_ben;
        let g_pi = g_bei + g_ben + G_MIN;

        let (i_bcn, g_bcn) = if self.is_bc > 0.0 {
            let (e_m1, e) = safe_exp_m1(v_bc / self.vt_nc);
            (self.is_bc * e_m1, self.is_bc / self.vt_nc * e)
        } else {
            (0.0, 0.0)
        };

        let i_bc = i_bci + i_bcn;
        let g_mu = g_bci + g_bcn + G_MIN;

        let d_qb_d_vbe = q1 * (qb / self.va_r + g_if / (self.ikf * sqrt));
        let d_qb_d_vbc = q1 * (qb / self.va_f + g_ir / (self.ikr * sqrt));

        let g_o_raw = 1.0 / qb * d_qb_d_vbc.mul_add(i_t, g_ir);
        let g_o = g_o_raw + G_MIN;
        let g_m = 1.0 / qb * (g_if - i_t * d_qb_d_vbe) - g_o_raw;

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
        }
    }
}

#[inline]
fn safe_exp_m1(x: f64) -> (f64, f64) {
    const LIMIT: f64 = 50.0;
    if x > LIMIT {
        let e = LIMIT.exp();
        (e.mul_add(x - LIMIT, LIMIT.exp_m1()), e)
    } else {
        (x.exp_m1(), x.exp())
    }
}

// =========================================================================
// Neon simd Gummel-Poon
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
}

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
}

#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;

#[cfg(target_feature = "neon")]
impl SimdGummelPoon<4> {
    #[inline]
    pub fn calc4(
        params: &SimdParams<4>,
        v_b: [f64; 4],
        v_c: [f64; 4],
        v_e: [f64; 4],
    ) -> SimdGummelPoon<4> {
        unsafe {
            let sign = vld1q_f64_x2(params.sign.as_ptr());

            let v_b_vec = vld1q_f64_x2(v_b.as_ptr());
            let v_c_vec = vld1q_f64_x2(v_c.as_ptr());
            let v_e_vec = vld1q_f64_x2(v_e.as_ptr());

            let v_be = float64x2x2_t(
                vmulq_f64(sign.0, vsubq_f64(v_b_vec.0, v_e_vec.0)),
                vmulq_f64(sign.1, vsubq_f64(v_b_vec.1, v_e_vec.1)),
            );
            let v_ce = float64x2x2_t(
                vmulq_f64(sign.0, vsubq_f64(v_c_vec.0, v_e_vec.0)),
                vmulq_f64(sign.1, vsubq_f64(v_c_vec.1, v_e_vec.1)),
            );
            let v_bc = float64x2x2_t(vsubq_f64(v_be.0, v_ce.0), vsubq_f64(v_be.1, v_ce.1));

            Self::simd_4_inner(
                params,
                sign,
                v_be,
                v_ce,
                v_bc
            )
        }
    }

    #[inline]
    fn simd_4_inner(
        params: &SimdParams<4>,
        sign: float64x2x2_t,
        v_be: float64x2x2_t,
        v_ce: float64x2x2_t,
        v_bc: float64x2x2_t,
    ) -> SimdGummelPoon<4> {
        unsafe {
            let vt_nf = vld1q_f64_x2(params.vt_nf.as_ptr());
            let vt_nr = vld1q_f64_x2(params.vt_nr.as_ptr());
            let vt_ne = vld1q_f64_x2(params.vt_ne.as_ptr());
            let vt_nc = vld1q_f64_x2(params.vt_nc.as_ptr());

            let arg_vbe = float64x2x2_t(vdivq_f64(v_be.0, vt_nf.0), vdivq_f64(v_be.1, vt_nf.1));
            let arg_vbc = float64x2x2_t(vdivq_f64(v_bc.0, vt_nr.0), vdivq_f64(v_bc.1, vt_nr.1));

            let arg_vbe_vtne = float64x2x2_t(vdivq_f64(v_be.0, vt_ne.0), vdivq_f64(v_be.1, vt_ne.1));
            let arg_vbc_vtnc = float64x2x2_t(vdivq_f64(v_bc.0, vt_nc.0), vdivq_f64(v_bc.1, vt_nc.1));

            let (exp_vbe_m1, exp_vbe) = simd_exp_f64x2x2(arg_vbe);
            let (exp_vbc_m1, exp_vbc) = simd_exp_f64x2x2(arg_vbc);
            let (exp_vbe_vtne_m1, exp_vbe_vtne) = simd_exp_f64x2x2(arg_vbe_vtne);
            let (exp_vbc_vtnc_m1, exp_vbc_vtnc) = simd_exp_f64x2x2(arg_vbc_vtnc);

            let dexp_vbe = float64x2x2_t(vdivq_f64(exp_vbe.0, vt_nf.0), vdivq_f64(exp_vbe.1, vt_nf.1));
            let dexp_vbc = float64x2x2_t(vdivq_f64(exp_vbc.0, vt_nr.0), vdivq_f64(exp_vbc.1, vt_nr.1));

            let i_s = vld1q_f64_x2(params.i_s.as_ptr());
            let va_f = vld1q_f64_x2(params.va_f.as_ptr());
            let va_r = vld1q_f64_x2(params.va_r.as_ptr());
            let ikf = vld1q_f64_x2(params.ikf.as_ptr());
            let ikr = vld1q_f64_x2(params.ikr.as_ptr());

            let i_f = float64x2x2_t(vmulq_f64(i_s.0, exp_vbe_m1.0), vmulq_f64(i_s.1, exp_vbe_m1.1));
            let i_r = float64x2x2_t(vmulq_f64(i_s.0, exp_vbc_m1.0), vmulq_f64(i_s.1, exp_vbc_m1.1));

            let zero = vdupq_n_f64(0.0);
            let one = vdupq_n_f64(1.0);
            let two = vdupq_n_f64(2.0);
            let four = vdupq_n_f64(4.0);
            let g_min = vdupq_n_f64(G_MIN); // 1e-12

            let denom = float64x2x2_t(
                vsubq_f64(vsubq_f64(one, vdivq_f64(v_be.0, va_r.0)), vdivq_f64(v_bc.0, va_f.0)),
                vsubq_f64(vsubq_f64(one, vdivq_f64(v_be.1, va_r.1)), vdivq_f64(v_bc.1, va_f.1)),
            );
            let q_1 = float64x2x2_t(
                vdivq_f64(one, vmaxq_f64(denom.0, g_min)),
                vdivq_f64(one, vmaxq_f64(denom.1, g_min)),
            );
            let q_2 = float64x2x2_t(
                vaddq_f64(vdivq_f64(i_f.0, ikf.0), vdivq_f64(i_r.0, ikr.0)),
                vaddq_f64(vdivq_f64(i_f.1, ikf.1), vdivq_f64(i_r.1, ikr.1)),
            );
            let inner = float64x2x2_t(vfmaq_f64(one, q_2.0, four), vfmaq_f64(one, q_2.1, four));
            let sqrt = float64x2x2_t(
                vsqrtq_f64(vmaxq_f64(inner.0, zero)),
                vsqrtq_f64(vmaxq_f64(inner.1, zero))
            );
            let qb = float64x2x2_t(
                vmulq_f64(vdivq_f64(q_1.0, two), vaddq_f64(one, sqrt.0)),
                vmulq_f64(vdivq_f64(q_1.1, two), vaddq_f64(one, sqrt.1)),
            );

            let beta_f = vld1q_f64_x2(params.beta_f.as_ptr());
            let beta_r = vld1q_f64_x2(params.beta_r.as_ptr());

            let i_bei = float64x2x2_t(vdivq_f64(i_f.0, beta_f.0), vdivq_f64(i_f.1, beta_f.1));
            let i_bci = float64x2x2_t(vdivq_f64(i_r.0, beta_r.0), vdivq_f64(i_r.1, beta_r.1));
            let i_t = float64x2x2_t(
                vdivq_f64(vsubq_f64(i_f.0, i_r.0), qb.0),
                vdivq_f64(vsubq_f64(i_f.1, i_r.1), qb.1),
            );

            let g_if = float64x2x2_t(vmulq_f64(i_s.0, dexp_vbe.0), vmulq_f64(i_s.1, dexp_vbe.1));
            let g_ir = float64x2x2_t(vmulq_f64(i_s.0, dexp_vbc.0), vmulq_f64(i_s.1, dexp_vbc.1));
            let g_bei = float64x2x2_t(vdivq_f64(g_if.0, beta_f.0), vdivq_f64(g_if.1, beta_f.1));
            let g_bci = float64x2x2_t(vdivq_f64(g_ir.0, beta_r.0), vdivq_f64(g_ir.1, beta_r.1));

            let is_be = vld1q_f64_x2(params.is_be.as_ptr());
            let is_bc = vld1q_f64_x2(params.is_bc.as_ptr());

            let i_ben = float64x2x2_t(
                vmulq_f64(is_be.0, exp_vbe_vtne_m1.0),
                vmulq_f64(is_be.1, exp_vbe_vtne_m1.1),
            );
            let g_ben = float64x2x2_t(
                vmulq_f64(exp_vbe_vtne.0, vdivq_f64(is_be.0, vt_ne.0)),
                vmulq_f64(exp_vbe_vtne.1, vdivq_f64(is_be.1, vt_ne.1)),
            );

            let i_be = float64x2x2_t(vaddq_f64(i_bei.0, i_ben.0), vaddq_f64(i_bei.1, i_ben.1));
            let g_pi_vec = float64x2x2_t(
                vaddq_f64(vaddq_f64(g_bei.0, g_ben.0), g_min),
                vaddq_f64(vaddq_f64(g_bei.1, g_ben.1), g_min),
            );

            let i_bcn = float64x2x2_t(
                vmulq_f64(is_bc.0, exp_vbc_vtnc_m1.0),
                vmulq_f64(is_bc.1, exp_vbc_vtnc_m1.1),
            );
            let g_bcn = float64x2x2_t(
                vmulq_f64(exp_vbc_vtnc.0, vdivq_f64(is_bc.0, vt_nc.0)),
                vmulq_f64(exp_vbc_vtnc.1, vdivq_f64(is_bc.1, vt_nc.1)),
            );

            let i_bc = float64x2x2_t(vaddq_f64(i_bci.0, i_bcn.0), vaddq_f64(i_bci.1, i_bcn.1));
            let g_mu_vec = float64x2x2_t(
                vaddq_f64(vaddq_f64(g_bci.0, g_bcn.0), g_min),
                vaddq_f64(vaddq_f64(g_bci.1, g_bcn.1), g_min),
            );

            let d_qb_d_vbe = float64x2x2_t(
                vmulq_f64(q_1.0, vaddq_f64(vdivq_f64(qb.0, va_r.0), vdivq_f64(g_if.0, vmulq_f64(ikf.0, sqrt.0)))),
                vmulq_f64(q_1.1, vaddq_f64(vdivq_f64(qb.1, va_r.1), vdivq_f64(g_if.1, vmulq_f64(ikf.1, sqrt.1)))),
            );
            let d_qb_d_vbc = float64x2x2_t(
                vmulq_f64(q_1.0, vaddq_f64(vdivq_f64(qb.0, va_f.0), vdivq_f64(g_ir.0, vmulq_f64(ikr.0, sqrt.0)))),
                vmulq_f64(q_1.1, vaddq_f64(vdivq_f64(qb.1, va_f.1), vdivq_f64(g_ir.1, vmulq_f64(ikr.1, sqrt.1)))),
            );

            let g_o_raw = float64x2x2_t(
                vdivq_f64(vfmaq_f64(g_ir.0, i_t.0, d_qb_d_vbc.0), qb.0),
                vdivq_f64(vfmaq_f64(g_ir.1, i_t.1, d_qb_d_vbc.1), qb.1),
            );
            let g_o_vec = float64x2x2_t(vaddq_f64(g_o_raw.0, g_min), vaddq_f64(g_o_raw.1, g_min));
            let g_m_vec = float64x2x2_t(
                vsubq_f64(vdivq_f64(vfmsq_f64(g_if.0, i_t.0, d_qb_d_vbe.0), qb.0), g_o_raw.0),
                vsubq_f64(vdivq_f64(vfmsq_f64(g_if.1, i_t.1, d_qb_d_vbe.1), qb.1), g_o_raw.1),
            );

            let i_be_eq = math::simd_neon::transmute4(
                float64x2x2_t(
                    vmulq_f64(vfmsq_f64(i_be.0, g_pi_vec.0, v_be.0), sign.0),
                    vmulq_f64(vfmsq_f64(i_be.1, g_pi_vec.1, v_be.1), sign.1),
                )
            );

            let i_bc_eq = math::simd_neon::transmute4(
                float64x2x2_t(
                    vmulq_f64(vfmsq_f64(i_bc.0, g_mu_vec.0, v_bc.0), sign.0),
                    vmulq_f64(vfmsq_f64(i_bc.1, g_mu_vec.1, v_bc.1), sign.1),
                )
            );

            let i_ce_eq = math::simd_neon::transmute4(
                float64x2x2_t(
                    vmulq_f64(vfmsq_f64(vfmsq_f64(i_t.0, g_m_vec.0, v_be.0), g_o_vec.0, v_ce.0), sign.0),
                    vmulq_f64(vfmsq_f64(vfmsq_f64(i_t.1, g_m_vec.1, v_be.1), g_o_vec.1, v_ce.1), sign.1),
                )
            );

            let g_mu = math::simd_neon::transmute4(g_mu_vec);
            let g_pi = math::simd_neon::transmute4(g_pi_vec);
            let g_o = math::simd_neon::transmute4(g_o_vec);
            let g_m = math::simd_neon::transmute4(g_m_vec);

            SimdGummelPoon {
                i_be_eq,
                i_bc_eq,
                i_ce_eq,
                g_mu,
                g_pi,
                g_o,
                g_m,
            }
        }
    }
}

// =========================================================================
// Neon simd helper
// =========================================================================

#[inline]
#[cfg(target_feature = "neon")]
fn simd_exp_m1(x: float64x2_t) -> (float64x2_t, float64x2_t) {
    unsafe {
        let limit = vdupq_n_f64(80.0);
        let zero = vdupq_n_f64(0.0);
        let one = vdupq_n_f64(1.0);

        let x_c = vminq_f64(x, limit);
        let delta_x = vmaxq_f64(vsubq_f64(x, limit), zero);
        let e = math::simd_neon::simd_exp_remez(x_c);
        let e_m1 = vfmaq_f64(vsubq_f64(e, one), e, delta_x);

        (e_m1, e)
    }
}

#[inline]
#[cfg(target_feature = "neon")]
fn simd_exp_f64x2x2(x: float64x2x2_t) -> (float64x2x2_t, float64x2x2_t) {
    let (e_m1_0, e_0) = simd_exp_m1(x.0);
    let (e_m1_1, e_1) = simd_exp_m1(x.1);
    (float64x2x2_t(e_m1_0, e_m1_1), float64x2x2_t(e_0, e_1))
}

// =========================================================================
// Ebers-Moll
// =========================================================================

impl Transistor {
    pub fn ebers_moll(self, v_be: f64, v_bc: f64) -> EbersMoll {
        match self {
            Self::MPSA63 => MPSA63.ebers_moll(v_be, v_bc),
            Self::MPSA70 => MPSA70.ebers_moll(v_be, v_bc),
            Self::MPSA20 => MPSA20.ebers_moll(v_be, v_bc),
            Self::QMPSA20 => QMPSA20.ebers_moll(v_be, v_bc)
        }
    }
}

pub struct EbersMoll {
    pub i_c: f64,
    pub i_b: f64,

    /// dIc/dV_be
    pub g_m: f64,
    /// dIc/dV_bc -> dIc/dV_ce = -dIc/dV_bc
    pub g_o: f64,
    /// dIb/dV_be
    pub g_pi: f64,
    /// dIb/dV_bc
    pub g_mu: f64,
}

impl Params {
    /// Ebers-Moll model
    fn ebers_moll(&self, v_be: f64, v_bc: f64) -> EbersMoll {
        let sign = self.polarity.sign();

        let v_be_eff = v_be * sign;
        let v_bc_eff = v_bc * sign;

        let v_be_vt = v_be_eff / self.vt_nf;
        let v_bc_vt = v_bc_eff / self.vt_nr;
        
        let is_bf = self.i_s / self.beta_f;
        let is_br = self.i_s / self.beta_r;
        
        let (exp_m1_vbe, dexp_vbe) = safe_exp_m1(v_be_vt);
        let (exp_m1_vbc, dexp_vbc) = safe_exp_m1(v_bc_vt);

        let i_be = is_bf * exp_m1_vbe;
        let i_bc = is_br * exp_m1_vbc;
        let i_cc = self.i_s * (exp_m1_vbe - exp_m1_vbc);

        let i_b = (i_be + i_bc) * sign;
        let i_c = (i_cc - i_bc) * sign;

        let gbe = (is_bf / self.vt_nf) * dexp_vbe + G_MIN;
        let gbc0 = (is_br / self.vt_nr) * dexp_vbc;
        let gbc = gbc0 + G_MIN;
        
        let gm = (self.i_s / self.vt_nf) * dexp_vbe;
        let go = -(self.i_s / self.vt_nr) * dexp_vbc - gbc0;

        EbersMoll {
            i_c,
            i_b,
            g_m: gm,
            g_o: go,
            g_pi: gbe,
            g_mu: gbc,
        }
    }
}
