#[cfg(target_feature = "neon")]
use core::arch::aarch64::*;
use core::cell::Cell;

#[cfg(target_feature = "neon")]
use math::simd::NeonContainer;

use super::diode::*;

pub const G_MIN: f64 = 1e-12;
const FRAC_PI_SQ: f64 = core::f64::consts::FRAC_1_PI * core::f64::consts::FRAC_1_PI;

pub struct BjtDevices<const N: usize> {
    pub models: [BjtModel; N],
    params: EbersMollParams<N>,
    v_be_crit: [f64; N],
    v_bc_crit: [f64; N],
    v_be_prev: Cell<[f64; N]>,
    v_bc_prev: Cell<[f64; N]>,
}

impl<const N: usize> BjtDevices<N> {
    pub fn new(models: [BjtModel; N]) -> Self {
        let v_be_crit = models.map(|q| q.params().v_be_crit());
        let v_bc_crit = models.map(|q| q.params().v_bc_crit());
        let params = EbersMollParams::new(models);

        Self {
            models,
            params,
            v_be_crit,
            v_bc_crit,
            v_be_prev: Cell::new([0f64; N]),
            v_bc_prev: Cell::new([0f64; N]),
        }
    }

    pub const fn count(&self) -> usize {
        N
    }

    // pub fn ebers_moll_params(&self) -> EbersMollParams<N> {
    //     EbersMollParams::new(self.models)
    // }

    // pub fn gummel_poon_params(&self) -> GummelPoonParams<N> {
    //     GummelPoonParams::new(self.models)
    // }

    pub fn set_device(&mut self, model: BjtModel, idx: usize) {
        let params = model.params();
        self.models[idx] = model;
        self.params.update(params, idx);
        self.v_be_crit[idx] = v_crit(params.vt_nf, params.i_s);
        self.v_bc_crit[idx] = v_crit(params.vt_nr, params.i_s);
        self.v_be_prev.get_mut()[idx] = 0.0;
        self.v_bc_prev.get_mut()[idx] = 0.0;
    }

    #[inline]
    fn get_v_be_prev_at(&self, idx: usize) -> f64 {
        unsafe { *(self.v_be_prev.as_ptr() as *mut f64).add(idx) }
    }

    #[inline]
    fn get_v_bc_prev_at(&self, idx: usize) -> f64 {
        unsafe { *(self.v_bc_prev.as_ptr() as *mut f64).add(idx) }
    }

    #[inline]
    fn v_be_prev_ptr(&self) -> *mut f64 {
        self.v_be_prev.as_ptr() as *mut f64
    }

    #[inline]
    fn v_bc_prev_ptr(&self) -> *mut f64 {
        self.v_bc_prev.as_ptr() as *mut f64
    }

    #[inline]
    fn set_v_be_prev(&self, v_be: f64, idx: usize) {
        unsafe { *self.v_be_prev_ptr().add(idx) = v_be }
    }

    #[inline]
    fn set_v_bc_prev(&self, v_bc: f64, idx: usize) {
        unsafe { *self.v_bc_prev_ptr().add(idx) = v_bc }
    }
}

#[derive(Clone, Copy)]
pub enum BjtModel {
    MPSA63A,
    MPSA63B,
    MPSA70,
    MPSA20,
    ECG159,
}

impl BjtModel {
    #[inline(always)]
    pub const fn params<'a>(self) -> &'a Params {
        match self {
            Self::MPSA63A => &MPSA63A,
            Self::MPSA63B => &MPSA63B,
            Self::MPSA70 => &MPSA70,
            Self::MPSA20 => &MPSA20,
            Self::ECG159 => &ECG159,
        }
    }

    pub const fn sign(self) -> f64 {
        self.params().polarity.sign()
    }

    pub const fn rb(self) -> f64 {
        self.params().rb
    }

    pub const fn rc(self) -> f64 {
        self.params().rc
    }

    pub const fn re(self) -> f64 {
        self.params().re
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

    /// Current for base resistance midpoint
    pub irb: f64,
    /// minimum base resistance for high Current
    pub rbm: f64,
    pub rb: f64,
    pub rc: f64,
    pub re: f64,

    pub mjc: f64,
    pub mje: f64,

    pub cjc: f64,
    pub cje: f64,

    pub xcjc: f64,
    pub vje: f64,
    pub vjc: f64,
    pub fc: f64,
    pub tf: f64,
    pub tr: f64,
    pub ptf: f64,
    pub itf: f64,
    pub vtf: f64,
    pub xtf: f64,

    vt_nf: f64,
    vt_nr: f64,
    vt_nc: f64,
    vt_ne: f64,
}

impl Params {
    fn v_be_crit(&self) -> f64 {
        v_crit(self.vt_nf, self.i_s)
    }

    fn v_bc_crit(&self) -> f64 {
        v_crit(self.vt_nr, self.i_s)
    }
}

// .SUBCKT MPSA63 1 2 3
// * TERMINALS: C B E
// * 30 Volt .5 Amp PNP Darlington Transistor 08-16-1995
// Q1 1 2 4 QPWR .1
// Q2 1 4 3 QPWR
// .MODEL QPWR PNP (IS=600F NF=1 BF=255 VAF=98.6 IKF=.24 ISE=14.8P NE=2
// + BR=4 NR=1 VAR=40 IKR=.36 RE=.8 RB=3.2 RC=.32 XTB=1.5
// + CJE=132P VJE=.74 MJE=.45 CJC=6.96P VJC=1.1 MJC=.24 TF=60.3N TR=2.6U)
// .ENDS
// * MPSA63, NATIONAL SEMICONDUCTOR DISCRETE SEMICONDUCTOR
pub const MPSA63A: Params = Params {
    polarity: Polarity::Pnp,
    i_s: 600e-15 * 0.1,
    beta_f: 255.0,
    beta_r: 4.0,
    va_f: 98.6,
    va_r: 40.0,
    ikf: 0.24 * 0.1,
    ikr: 0.36 * 0.1,
    is_be: 14.8e-12 * 0.1,
    is_bc: 0.0 * 0.1,

    irb: f64::INFINITY, // should be affected by area
    rbm: 0.0,
    rb: 3.2 / 0.1,
    rc: 0.32 / 0.1,
    re: 0.8 / 0.1,

    mjc: 0.24,
    mje: 0.45,

    cjc: 6.96e-12 * 0.1,
    cje: 132e-12 * 0.1,

    xcjc: 1.0,
    vje: 0.74,
    vjc: 1.1,
    fc: 0.5,
    tf: 60.3e-9,
    tr: 2.6e-6,
    ptf: 0.0,
    itf: 0.0,
    vtf: f64::INFINITY,
    xtf: 0.0,

    vt_nf: VT * 1.0,
    vt_nr: VT * 1.0,
    vt_nc: VT * 2.0,
    vt_ne: VT * 2.0,
};

pub const MPSA63B: Params = Params {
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

    irb: f64::INFINITY,
    rbm: 0.0,
    rb: 3.2,
    rc: 0.32,
    re: 0.8,

    mjc: 0.24,
    mje: 0.45,

    cjc: 6.96e-12,
    cje: 132e-12,

    xcjc: 0.0,
    vje: 0.74,
    vjc: 1.1,
    fc: 0.0,
    tf: 60.3e-9,
    tr: 2.6e-6,
    ptf: 0.0,
    itf: 0.0,
    vtf: 0.0,
    xtf: 0.0,

    vt_nf: VT * 1.0,
    vt_nr: VT * 1.0,
    vt_nc: VT * 2.0,
    vt_ne: VT * 2.0,
};

// .model MPSA70 PNP(IS=28.000E-15 ISE=24.903E-15 ISC=0.125E-12 XTI=3.300
// + BF=284.436 BR=4.800 IKF=0.380 IKR=0.932 XTB=1.600
// + VAF=43.0 VAR=6.960 VJE=1.0 VJC=0.900
// + RE=0.300 RC=2.251 RB=2.200 RBM=1.500 IRB=0.100E-3
// + CJE=11.800E-12 CJC=8.700E-12 XCJC=0.650 FC=0.750
// + NF=1.0 NR=1.005 NE=2.234 NC=2.074 MJE=0.435 MJC=0.600
// + TF=0.600E-9 TR=2.604E-9 PTF=1.0 ITF=0.314 VTF=2.0 XTF=6.500
// + EG=1.110 KF=1E-9 AF=1 MFG=SIEMENS)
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

    irb: 0.1e-3,
    rbm: 1.5e3,
    rb: 2.2,
    rc: 2.251,
    re: 0.3,

    mjc: 0.6,
    mje: 0.435,

    cjc: 8.7e-12,
    cje: 11.8e-12,

    xcjc: 0.65,
    vje: 1.0,
    vjc: 0.9,
    fc: 0.75,
    tf: 0.6e-9,
    tr: 2.604e-9,
    ptf: 1.0,
    itf: 0.314,
    vtf: 2.0,
    xtf: 6.5,

    vt_nf: VT * 1.0,
    vt_nr: VT * 1.005,
    vt_nc: VT * 2.074,
    vt_ne: VT * 2.234,
};

// .model MPSA20 NPN(IS=45.000E-15 ISE=55.668E-15 ISC=1.084E-12 XTI=3.200
// + BF=516.544 BR=7.745 IKF=0.708 IKR=1.0 XTB=1.400
// + VAF=74.0 VAR=14.0 VJE=0.690 VJC=0.750
// + RE=0.350 RC=1.445 RB=9.0 RBM=4.500 IRB=0.100E-3
// + CJE=13.050E-12 CJC=4.100E-12 XCJC=0.650 FC=0.750
// + NF=1.010 NR=1.015 NE=2.567 NC=4.063 MJE=0.375 MJC=0.420
// + TF=0.620E-9 TR=50.72E-9 PTF=1.0 ITF=0.720 VTF=1.0 XTF=68.0
// + EG=1.110 KF=1E-9 AF=1
// + VCEO=40 ICRATING=100M MFG=SIEMENS)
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

    irb: 0.1e-3,
    rbm: 4.5e3,
    rb: 9.0,
    rc: 1.445,
    re: 0.35,

    mjc: 0.42,
    mje: 0.375,

    cjc: 4.1e-12,
    cje: 13.05e-12,

    xcjc: 0.65,
    vje: 0.69,
    vjc: 0.75,
    fc: 0.75,
    tf: 0.62e-9,
    tr: 50.72e-9,
    ptf: 1.0,
    itf: 0.72,
    vtf: 1.0,
    xtf: 68.0,

    vt_nf: VT * 1.010,
    vt_nr: VT * 1.015,
    vt_nc: VT * 4.063,
    vt_ne: VT * 2.567,
};

// * SPICE Model for NTE159/ECG159 (PNP, 80V, 500mA, 150MHz)
// .model ECG159 PNP(IS=3.83E-14 ISE=1.22E-14 ISC=2.85E-14 XTI=3.000
// + BF=227.3 BR=6.121 IKF=1.074 IKR=0.073 XTB=1.500
// + VAF=110.0 VAR=36.14 VJE=0.429 VJC=0.552
// + RE=0.180 RC=0.835 RB=1.190 RBM=0.005 IRB=5.52E-5
// + CJE=17.50E-12 CJC=19.90E-12 XCJC=0.700 FC=0.732
// + NF=1.008 NR=1.006 NE=1.528 NC=1.288 MJE=0.298 MJC=0.334
// + TF=0.414E-9 TR=52.10E-9 PTF=65.0 ITF=0.750 VTF=1.70 XTF=130.0
// + EG=1.110 KF=1E-9 AF=1
// + VCEO=80 ICRATING=500M MFG=GENERIC)
pub const ECG159: Params = Params {
    polarity: Polarity::Pnp,
    i_s: 3.83e-14,
    beta_f: 227.3,
    beta_r: 6.121,
    va_f: 110.0,
    va_r: 36.14,
    ikf: 1.074,
    ikr: 0.073,
    is_be: 1.22e-14,
    is_bc: 2.85e-14,
    irb: 5.52e-5,
    rbm: 0.005,
    rb: 1.190,
    rc: 0.835,
    re: 0.180,
    mjc: 0.334,
    mje: 0.298,
    cjc: 19.9e-12,
    cje: 17.5e-12,
    xcjc: 0.7,
    vje: 0.429,
    vjc: 0.552,
    fc: 0.732,
    tf: 0.414e-9,
    tr: 52.1e-9,
    ptf: 65.0,
    itf: 0.75,
    vtf: 1.7,
    xtf: 130.0,
    vt_nf: 1.008 * VT,
    vt_nr: 1.006 * VT,
    vt_nc: 1.288 * VT,
    vt_ne: 1.528 * VT,
};

// =========================================================================
// Gummel-Poon
// =========================================================================

pub struct GummelPoonOutput {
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
}

pub struct GummelPoonOutput2 {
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
    /// dIt/dVbe
    pub g_mf: f64,
    /// dIt/dVbc
    pub g_mr: f64,

    pub rbb: f64,
}

impl Params {
    pub fn sign(&self) -> f64 {
        self.polarity.sign()
    }
}

impl<const N: usize> BjtDevices<N> {
    #[inline]
    pub fn gummel_poon(&self, v_b: f64, v_c: f64, v_e: f64, idx: usize) -> GummelPoonOutput2 {
        let model = self.models[idx];
        let params = model.params();
        let sign = params.sign();

        let v_be = (v_b - v_e) * sign;
        let v_ce = (v_c - v_e) * sign;
        let v_bc = v_be - v_ce;

        let v_be_prev = self.get_v_be_prev_at(idx);
        let v_bc_prev = self.get_v_bc_prev_at(idx);
        let v_be = pnjlim(v_be, v_be_prev, self.v_be_crit[idx], params.vt_nf);
        let v_bc = pnjlim(v_bc, v_bc_prev, self.v_bc_crit[idx], params.vt_nr);

        self.set_v_be_prev(v_be, idx);
        self.set_v_bc_prev(v_bc, idx);

        model.gummel_poon_inner(
            params,
            v_be,
            v_bc,
        )
    }
}

impl BjtModel {
    #[inline(always)]
    fn gummel_poon_inner(
        &self,
        params: &Params,
        v_be: f64,
        v_bc: f64,
    ) -> GummelPoonOutput2 {
        let sign = params.sign();

        let (i_f, g_if) = calc_i_g(v_be, params.vt_nf, params.i_s);
        let (i_r, g_ir) = calc_i_g(v_bc, params.vt_nr, params.i_s);

        let q1 = 1.0 / (1.0 - v_be / params.va_r - v_bc / params.va_f).max(G_MIN);
        let q2 = i_f / params.ikf + i_r / params.ikr;
        let inner = q2.mul_add(4.0, 1.0);
        let sqrt = inner.sqrt();
        let qb = q1 / 2.0 * (1.0 + sqrt);

        let i_bei = i_f / params.beta_f;
        let i_bci = i_r / params.beta_r;
        let i_t = (i_f - i_r) / qb;

        let g_bei = g_if / params.beta_f;
        let g_bci = g_ir / params.beta_r;

        let (i_ben, g_ben) = calc_i_g(v_be, params.vt_ne, params.is_be);

        let i_be = i_bei + i_ben;
        let g_pi = (g_bei + g_ben).max(G_MIN);

        let (i_bcn, g_bcn) = calc_i_g(v_bc, params.vt_nc, params.is_bc);

        let i_bc = i_bci + i_bcn;
        let g_mu = (g_bci + g_bcn).max(G_MIN);

        let i_b = i_be + i_bc;

        let dqb_dvbe = q1 * (qb / params.va_r + g_if / (params.ikf * sqrt));
        let dqb_dvbc = q1 * (qb / params.va_f + g_ir / (params.ikr * sqrt));

        let g_mf = (g_if - i_t * dqb_dvbe) / qb;
        let g_mr = -(g_ir + i_t * dqb_dvbc) / qb;

        let rbb = if params.irb.is_infinite() {
            params.rbm + (params.rb - params.rbm) / qb
        } else {
            let ib_irb = i_b / params.irb;
            let numerator = ((1.0 + 144.0 * FRAC_PI_SQ) * (ib_irb - 1.0)).sqrt();
            let denom = 24.0 * FRAC_PI_SQ * ib_irb.sqrt();
            let z = numerator / denom;
            let tan_z = z.tan();

            params.rbm + 3.0 * (params.rb - params.rbm) * (tan_z - z) / (z * tan_z * tan_z)
        };

        let i_be_eq = (i_be - g_pi * v_be) * sign;
        let i_bc_eq = (i_bc - g_mu * v_bc) * sign;
        let i_ce_eq = (i_t - g_mf * v_be + g_mr * v_bc) * sign;

        GummelPoonOutput2 {
            i_be_eq,
            i_bc_eq,
            i_ce_eq,
            g_mu,
            g_pi,
            g_mf,
            g_mr,
            rbb,
        }
    }
}

// =========================================================================
// Gummel-Poon Simd Params
// =========================================================================

pub struct GummelPoonParams<const N: usize> {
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
struct NeonParamsGP<T: NeonContainer> {
    sign: T,
    i_s: T,
    beta_f: T,
    beta_r: T,
    va_f: T,
    va_r: T,
    ikf: T,
    ikr: T,
    is_be: T,
    is_bc: T,

    vt_nf: T,
    vt_nr: T,
    vt_nc: T,
    vt_ne: T,
}

impl<const N: usize> GummelPoonParams<N> {
    pub fn new(models: [BjtModel; N]) -> Self {
        let mut this = Self {
            sign: [0f64; N],
            i_s: [0f64; N],
            beta_f: [0f64; N],
            beta_r: [0f64; N],
            va_f: [0f64; N],
            va_r: [0f64; N],
            ikf: [0f64; N],
            ikr: [0f64; N],
            is_be: [0f64; N],
            is_bc: [0f64; N],
            vt_nf: [0f64; N],
            vt_nr: [0f64; N],
            vt_nc: [0f64; N],
            vt_ne: [0f64; N],
        };

        models.iter().enumerate().for_each(|(i, model)| {
            let params = model.params();
            this.sign[i] = params.sign();
            this.i_s[i] = params.i_s;
            this.beta_f[i] = params.beta_f;
            this.beta_r[i] = params.beta_r;
            this.va_f[i] = params.va_f;
            this.va_r[i] = params.va_r;
            this.ikf[i] = params.ikf;
            this.ikr[i] = params.ikr;
            this.is_be[i] = params.is_be;
            this.is_bc[i] = params.is_bc;
            this.vt_nf[i] = params.vt_nf;
            this.vt_nr[i] = params.vt_nr;
            this.vt_nc[i] = params.vt_nc;
            this.vt_ne[i] = params.vt_ne;
        });

        this
    }

    #[inline]
    #[cfg(target_feature = "neon")]
    fn as_neon_params<T: NeonContainer>(&self) -> NeonParamsGP<T> {
        NeonParamsGP {
            sign: T::load_slice(&self.sign),
            i_s: T::load_slice(&self.i_s),
            beta_f: T::load_slice(&self.beta_f),
            beta_r: T::load_slice(&self.beta_r),
            va_f: T::load_slice(&self.va_f),
            va_r: T::load_slice(&self.va_r),
            ikf: T::load_slice(&self.ikf),
            ikr: T::load_slice(&self.ikr),
            is_be: T::load_slice(&self.is_be),
            is_bc: T::load_slice(&self.is_bc),
            vt_nf: T::load_slice(&self.vt_nf),
            vt_nr: T::load_slice(&self.vt_nr),
            vt_nc: T::load_slice(&self.vt_nc),
            vt_ne: T::load_slice(&self.vt_ne),
        }
    }
}

// =========================================================================
// Neon simd Gummel-Poon
// =========================================================================

pub struct SimdGummelPoonOutput<const N: usize> {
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
impl SimdGummelPoonOutput<4> {
    #[inline(always)]
    pub fn calc4(
        devices: &BjtDevices<4>,
        params: &GummelPoonParams<4>,
        v_b: [f64; 4],
        v_c: [f64; 4],
        v_e: [f64; 4],
    ) -> SimdGummelPoonOutput<4> {
        unsafe {
            let params = params.as_neon_params();

            let v_b_vec = vld1q_f64_x2(v_b.as_ptr());
            let v_c_vec = vld1q_f64_x2(v_c.as_ptr());
            let v_e_vec = vld1q_f64_x2(v_e.as_ptr());

            let v_be = math::simd::fmul64_4x4(params.sign, math::simd::fsub64_4x4(v_b_vec, v_e_vec));
            let v_ce = math::simd::fmul64_4x4(params.sign, math::simd::fsub64_4x4(v_c_vec, v_e_vec));
            let v_bc = math::simd::fsub64_4x4(v_be, v_ce);

            Self::simd_4_inner(
                params,
                v_be,
                v_ce,
                v_bc,
                vld1q_f64_x2(devices.v_be_crit.as_ptr()),
                vld1q_f64_x2(devices.v_bc_crit.as_ptr()),
                devices.v_be_prev_ptr(),
                devices.v_bc_prev_ptr(),
            )
        }
    }

    #[inline]
    fn simd_4_inner(
        params: NeonParamsGP<float64x2x2_t>,
        v_be: float64x2x2_t,
        v_ce: float64x2x2_t,
        v_bc: float64x2x2_t,
        v_be_crit: float64x2x2_t,
        v_bc_crit: float64x2x2_t,
        v_be_prev: *mut f64,
        v_bc_prev: *mut f64,
    ) -> SimdGummelPoonOutput<4> {
        unsafe {
            let one = vdupq_n_f64(1.0);
            let two = vdupq_n_f64(2.0);
            let four = vdupq_n_f64(4.0);
            let g_min = vdupq_n_f64(G_MIN); // 1e-12

            let v_be = simd_pnjlim_x4(v_be, vld1q_f64_x2(v_be_prev), v_be_crit, params.vt_nf);
            let v_bc = simd_pnjlim_x4(v_bc, vld1q_f64_x2(v_bc_prev), v_bc_crit, params.vt_nr);

            let (i_f, g_if) = simd_calc_i_g_x4(v_be, params.vt_nf, params.i_s);
            let (i_r, g_ir) = simd_calc_i_g_x4(v_bc, params.vt_nr, params.i_s);

            let denom = float64x2x2_t(
                vsubq_f64(vsubq_f64(one, vdivq_f64(v_be.0, params.va_r.0)), vdivq_f64(v_bc.0, params.va_f.0)),
                vsubq_f64(vsubq_f64(one, vdivq_f64(v_be.1, params.va_r.1)), vdivq_f64(v_bc.1, params.va_f.1)),
            );
            let q_1 = math::simd::fdiv64_2x4(one, math::simd::fmax64_4x2(denom, g_min));
            let q_2 = math::simd::fadd64_4x4(
                math::simd::fdiv64_4x4(i_f, params.ikf),
                math::simd::fdiv64_4x4(i_r, params.ikr)
            );
            let inner = float64x2x2_t(vfmaq_f64(one, q_2.0, four), vfmaq_f64(one, q_2.1, four));
            let sqrt = math::simd::fsqrt64_4(math::simd::fmax64_4x2(inner, vdupq_n_f64(0.0)));
            let qb = float64x2x2_t(
                vmulq_f64(vdivq_f64(q_1.0, two), vaddq_f64(one, sqrt.0)),
                vmulq_f64(vdivq_f64(q_1.1, two), vaddq_f64(one, sqrt.1)),
            );

            let i_bei = math::simd::fdiv64_4x4(i_f, params.beta_f);
            let i_bci = math::simd::fdiv64_4x4(i_r, params.beta_r);
            let i_t = math::simd::fdiv64_4x4(math::simd::fsub64_4x4(i_f, i_r), qb);

            let g_bei = math::simd::fdiv64_4x4(g_if, params.beta_f);
            let g_bci = math::simd::fdiv64_4x4(g_ir, params.beta_r);

            let (i_ben, g_ben) = simd_calc_i_g_x4(v_be, params.vt_ne, params.is_be);
            let (i_bcn, g_bcn) = simd_calc_i_g_x4(v_bc, params.vt_nc, params.is_bc);

            let i_be = math::simd::fadd64_4x4(i_bei, i_ben);
            let g_pi = math::simd::fmax64_4x2(math::simd::fadd64_4x4(g_bei, g_ben), g_min);

            let i_bc = math::simd::fadd64_4x4(i_bci, i_bcn);
            let g_mu = math::simd::fmax64_4x2(math::simd::fadd64_4x4(g_bci, g_bcn), g_min);

            let dqb_dvbe = math::simd::fmul64_4x4(
                q_1,
                math::simd::fadd64_4x4(
                    math::simd::fdiv64_4x4(qb, params.va_r),
                    math::simd::fdiv64_4x4(g_if, math::simd::fmul64_4x4(params.ikf, sqrt))
                )
            );
            let dqb_dvbc = math::simd::fmul64_4x4(
                q_1,
                math::simd::fadd64_4x4(
                    math::simd::fdiv64_4x4(qb, params.va_f),
                    math::simd::fdiv64_4x4(g_ir, math::simd::fmul64_4x4(params.ikr, sqrt))
                )
            );

            let g_o_raw = math::simd::fdiv64_4x4(math::simd::fma64_4x4x4(g_ir, i_t, dqb_dvbc), qb);
            let g_o = math::simd::fmax64_4x2(g_o_raw, g_min);
            let g_m = math::simd::fsub64_4x4(
                math::simd::fdiv64_4x4(math::simd::fms64_4x4x4(g_if, i_t, dqb_dvbe), qb),
                g_o_raw
            );

            let i_be_eq = math::simd::ftransmute64_4(
                math::simd::fmul64_4x4(math::simd::fms64_4x4x4(i_be, g_pi, v_be), params.sign)
            );

            let i_bc_eq = math::simd::ftransmute64_4(
                math::simd::fmul64_4x4(math::simd::fms64_4x4x4(i_bc, g_mu, v_bc), params.sign)
            );

            let i_ce_eq = math::simd::ftransmute64_4(
                math::simd::fmul64_4x4(
                    math::simd::fms64_4x4x4(
                        math::simd::fms64_4x4x4(i_t, g_m, v_be),
                        g_o,
                        v_ce,
                    ),
                    params.sign
                )
            );

            let g_mu = math::simd::ftransmute64_4(g_mu);
            let g_pi = math::simd::ftransmute64_4(g_pi);
            let g_o = math::simd::ftransmute64_4(g_o);
            let g_m = math::simd::ftransmute64_4(g_m);

            vst1q_f64_x2(v_be_prev, v_be);
            vst1q_f64_x2(v_bc_prev, v_bc);

            SimdGummelPoonOutput {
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
// Ebers-Moll
// =========================================================================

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
}

impl<const N: usize> BjtDevices<N> {
    #[inline]
    pub fn ebers_moll(&self, v_b: f64, v_c: f64, v_e: f64, idx: usize) -> EbersMoll {
        let model = self.models[idx];
        let params = model.params();
        let sign = params.sign();

        let v_be_nodal = v_b - v_e;
        let v_ce_nodal = v_c - v_e;

        let v_be = v_be_nodal * sign;
        let v_bc = v_be - v_ce_nodal * sign;
        let v_be_prev = self.get_v_be_prev_at(idx);
        let v_bc_prev = self.get_v_bc_prev_at(idx);

        let v_be = pnjlim(v_be, v_be_prev, self.v_be_crit[idx], params.vt_nf);
        let v_bc = pnjlim(v_bc, v_bc_prev, self.v_bc_crit[idx], params.vt_nr);

        self.set_v_be_prev(v_be, idx);
        self.set_v_bc_prev(v_bc, idx);

        model.ebers_moll_inner(v_be, v_bc)
    }
}

impl BjtModel {
    #[inline]
    fn ebers_moll_inner(&self, v_be: f64, v_bc: f64) -> EbersMoll {
        let params = self.params();
        let sign = params.sign();

        let (i_f, g_be) = calc_i_g(v_be, params.vt_nf, params.i_s);
        let (i_r, g_bc) = calc_i_g(v_bc, params.vt_nr, params.i_s);

        let i_be = i_f / params.beta_f;
        let i_bc = i_r / params.beta_r;

        // let alpha_r = params.beta_r + 1.0;

        let i_b = i_be + i_bc;
        // let i_c = i_f - i_bc * alpha_r;
        let i_c = (i_f - i_r) - i_bc;
        // let i_e = delta_i + i_be;

        let dib_dvbe = g_be / params.beta_f + G_MIN;
        let dib_dvbc = g_bc / params.beta_r;
        let dic_dvbe = g_be + G_MIN;
        let dic_dvbc = -(g_bc + dib_dvbc);
        let dib_dvbc = dib_dvbc + G_MIN;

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
        }
    }
}

// =========================================================================
// Ebers-Moll Simd Params
// =========================================================================

pub struct EbersMollParams<const N: usize> {
    sign: [f64; N],
    i_s: [f64; N],
    beta_f: [f64; N],
    beta_r: [f64; N],
    vt_nf: [f64; N],
    vt_nr: [f64; N],
}

#[cfg(target_feature = "neon")]
struct NeonParams<T: NeonContainer> {
    sign: T,
    i_s: T,
    beta_f: T,
    beta_r: T,
    vt_nf: T,
    vt_nr: T,
}

impl<const N: usize> EbersMollParams<N> {
    pub fn new(models: [BjtModel; N]) -> Self {
        let mut this = Self {
            sign: [0f64; N],
            i_s: [0f64; N],
            beta_f: [0f64; N],
            beta_r: [0f64; N],
            vt_nf: [0f64; N],
            vt_nr: [0f64; N],
        };

        models.iter().enumerate().for_each(|(i, model)| {
            let params = model.params();
            this.sign[i] = model.sign();
            this.i_s[i] = params.i_s;
            this.beta_f[i] = params.beta_f;
            this.beta_r[i] = params.beta_r;
            this.vt_nf[i] = params.vt_nf;
            this.vt_nr[i] = params.vt_nr;
        });

        this
    }

    fn update(&mut self, params: &Params, idx: usize) {
        self.sign[idx] = params.sign();
        self.i_s[idx] = params.i_s;
        self.beta_f[idx] = params.beta_f;
        self.beta_r[idx] = params.beta_r;
        self.vt_nf[idx] = params.vt_nf;
        self.vt_nr[idx] = params.vt_nr;
    }

    fn as_neon_params<T: NeonContainer>(&self) -> NeonParams<T> {
        NeonParams {
            sign: T::load_slice(&self.sign),
            i_s: T::load_slice(&self.i_s),
            beta_f: T::load_slice(&self.beta_f),
            beta_r: T::load_slice(&self.beta_r),
            vt_nf: T::load_slice(&self.vt_nf),
            vt_nr: T::load_slice(&self.vt_nr),
        }
    }
}

// =========================================================================
// Simd Ebers-Moll
// =========================================================================

pub struct SimdEbersMoll<const N: usize> {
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
}

#[cfg(target_feature = "neon")]
impl SimdEbersMoll<4> {
    #[inline(always)]
    pub fn calc_x4(
        devices: &BjtDevices<4>,
        v_b: [f64; 4],
        v_c: [f64; 4],
        v_e: [f64; 4],
    ) -> Self {
        unsafe {
            let params = devices.params.as_neon_params();

            let v_b_vec = vld1q_f64_x2(v_b.as_ptr());
            let v_c_vec = vld1q_f64_x2(v_c.as_ptr());
            let v_e_vec = vld1q_f64_x2(v_e.as_ptr());

            let v_be_nodal = math::simd::fsub64_4x4(v_b_vec, v_e_vec);
            let v_ce_nodal = math::simd::fsub64_4x4(v_c_vec, v_e_vec);
            let v_be_prev = devices.v_be_prev_ptr();
            let v_bc_prev = devices.v_bc_prev_ptr();
            let v_be_crit = vld1q_f64_x2(devices.v_be_crit.as_ptr());
            let v_bc_crit = vld1q_f64_x2(devices.v_bc_crit.as_ptr());

            let v_be = math::simd::fmul64_4x4(v_be_nodal, params.sign);
            let v_bc = math::simd::fms64_4x4x4(v_be, v_ce_nodal, params.sign);
            let v_be = simd_pnjlim_x4(v_be, vld1q_f64_x2(v_be_prev), v_be_crit, params.vt_nf);
            let v_bc = simd_pnjlim_x4(v_bc, vld1q_f64_x2(v_bc_prev), v_bc_crit, params.vt_nr);

            vst1q_f64_x2(v_be_prev, v_be);
            vst1q_f64_x2(v_bc_prev, v_bc);

            Self::simd4_inner(params, v_be, v_bc)
        }
    }

    #[inline]
    fn simd4_inner(
        params: NeonParams<float64x2x2_t>,
        v_be: float64x2x2_t,
        v_bc: float64x2x2_t,
    ) -> Self {
        let one = unsafe { vdupq_n_f64(1.0) };
        let gmin = unsafe { vdupq_n_f64(G_MIN) };

        // i = i_s * (exp(v/vt) - 1)
        // g = i_s / vt * exp(v/vt)
        let (i_f, g_be) = simd_calc_i_g_x4(v_be, params.vt_nf, params.i_s);
        let (i_r, g_bc) = simd_calc_i_g_x4(v_bc, params.vt_nr, params.i_s);

        let if_bf = math::simd::fdiv64_4x4(i_f, params.beta_f);
        let ir_br = math::simd::fdiv64_4x4(i_r, params.beta_r);

        // let alpha_r = math::simd::vaddq_f64x4x2(params.beta_r, one);

        let i_b = math::simd::fadd64_4x4(if_bf, ir_br);
        let i_c = math::simd::fsub64_4x4(math::simd::fsub64_4x4(i_f, i_r), ir_br);
        // let i_c = math::simd::vsubq_f64x4(i_f, math::simd::vmulq_f64x4(ir_br, alpha_r));

        let dib_dvbe = math::simd::fdiv64_4x4(g_be, params.beta_f);
        let dib_dvbc = math::simd::fdiv64_4x4(g_bc, params.beta_r);
        let dic_dvbc = math::simd::fneg64_4(math::simd::fadd64_4x4(g_bc, dib_dvbc));
        // let dic_dvbc = math::simd::vmulq_f64x4(math::simd::vnegq_f64x4(dib_dvbc), alpha_r);

        let dib_dvbe = math::simd::fadd64_4x2(dib_dvbe, gmin);
        let dib_dvbc = math::simd::fadd64_4x2(dib_dvbc, gmin);
        let dic_dvbe = math::simd::fadd64_4x2(g_be, gmin);

        let det = math::simd::fms64_4x4x4(
            math::simd::fmul64_4x4(dib_dvbe, dic_dvbc),
            dic_dvbe,
            dib_dvbc
        );

        let ic_eq = math::simd::fms64_4x4x4(
            math::simd::fms64_4x4x4(i_c, dic_dvbe, v_be),
            dic_dvbc,
            v_bc
        );

        let ib_eq = math::simd::fms64_4x4x4(
            math::simd::fms64_4x4x4(i_b, dib_dvbe, v_be),
            dib_dvbc,
            v_bc
        );

        Self {
            ic_eq: math::simd::ftransmute64_4(math::simd::fmul64_4x4(params.sign, ic_eq)),
            ib_eq: math::simd::ftransmute64_4(math::simd::fmul64_4x4(params.sign, ib_eq)),
            g_pi: math::simd::ftransmute64_4(dib_dvbe),
            g_mu: math::simd::ftransmute64_4(dib_dvbc),
            g_m: math::simd::ftransmute64_4(dic_dvbe),
            g_mr: math::simd::ftransmute64_4(dic_dvbc),
            det_inv: math::simd::ftransmute64_4(math::simd::fdiv64_2x4(one, det)),
        }
    }
}

#[cfg(target_feature = "neon")]
impl SimdEbersMoll<6> {
    #[inline]
    pub fn calc_x6(
        devices: &BjtDevices<6>,
        params: &EbersMollParams<6>,
        v_b: [f64; 6],
        v_c: [f64; 6],
        v_e: [f64; 6],
    ) -> Self {
        unsafe {
            let params = params.as_neon_params();

            let v_b_vec = vld1q_f64_x3(v_b.as_ptr());
            let v_c_vec = vld1q_f64_x3(v_c.as_ptr());
            let v_e_vec = vld1q_f64_x3(v_e.as_ptr());

            let v_be_nodal = math::simd::fsub64_6x6(v_b_vec, v_e_vec);
            let v_ce_nodal = math::simd::fsub64_6x6(v_c_vec, v_e_vec);
            let v_be_prev = devices.v_be_prev_ptr();
            let v_bc_prev = devices.v_bc_prev_ptr();
            let v_be_crit = vld1q_f64_x3(devices.v_be_crit.as_ptr());
            let v_bc_crit = vld1q_f64_x3(devices.v_bc_crit.as_ptr());

            let v_be = math::simd::fmul64_6x6(v_be_nodal, params.sign);
            let v_bc = math::simd::fms64_6x6x6(v_be, v_ce_nodal, params.sign);
            let v_be = simd_pnjlim_x6(v_be, vld1q_f64_x3(v_be_prev), v_be_crit, params.vt_nf);
            let v_bc = simd_pnjlim_x6(v_bc, vld1q_f64_x3(v_bc_prev), v_bc_crit, params.vt_nr);

            vst1q_f64_x3(v_be_prev, v_be);
            vst1q_f64_x3(v_bc_prev, v_bc);

            Self::simd_x6(params, v_be, v_bc)
        }
    }

    #[inline]
    fn simd_x6(
        params: NeonParams<float64x2x3_t>,
        v_be: float64x2x3_t,
        v_bc: float64x2x3_t,
    ) -> Self {
        let one = unsafe { vdupq_n_f64(1.0) };
        let guard = unsafe { vdupq_n_f64(1e-12) };

        let (i_f, g_be) = simd_calc_i_g_x6(v_be, params.vt_nf, params.i_s);
        let (i_r, g_bc) = simd_calc_i_g_x6(v_bc, params.vt_nr, params.i_s);

        let if_bf = math::simd::fdiv64_6x6(i_f, params.beta_f);
        let ir_br = math::simd::fdiv64_6x6(i_r, params.beta_r);

        // let alpha_r = math::simd::vaddq_f64x6x2(params.beta_r, one);

        let i_b = math::simd::fadd64_6x6(if_bf, ir_br);
        let i_c = math::simd::fsub64_6x6(math::simd::fsub64_6x6(i_f, i_r), ir_br);
        // let i_c = math::simd::vsubq_f64x6(i_f, math::simd::vmulq_f64x6(ir_br, alpha_r));

        let dib_dvbe = math::simd::fdiv64_6x6(g_be, params.beta_f);
        let dib_dvbc = math::simd::fdiv64_6x6(g_bc, params.beta_r);
        let dic_dvbc = math::simd::fneg64_6(math::simd::fadd64_6x6(g_bc, dib_dvbc));
        // let dic_dvbc = math::simd::vmulq_f64x6(
        //     math::simd::vnegq_f64x6(g_bc),
        //     math::simd::vdivq_f64x6(alpha_r, params.beta_r)
        // );

        let dib_dvbe = math::simd::fadd64_6x2(dib_dvbe, guard);
        let dib_dvbc = math::simd::fadd64_6x2(dib_dvbc, guard);
        let dic_dvbe = math::simd::fadd64_6x2(g_be, guard);

        let ic_eq = math::simd::fms64_6x6x6(
            math::simd::fms64_6x6x6(i_c, dic_dvbe, v_be),
            dic_dvbc,
            v_bc
        );

        let ib_eq = math::simd::fms64_6x6x6(
            math::simd::fms64_6x6x6(i_b, dib_dvbe, v_be),
            dib_dvbc,
            v_bc
        );

        let det = math::simd::fms64_6x6x6(
            math::simd::fmul64_6x6(dib_dvbe, dic_dvbc),
            dic_dvbe,
            dib_dvbc
        );

        Self {
            ic_eq: math::simd::ftransmute64_6(math::simd::fmul64_6x6(params.sign, ic_eq)),
            ib_eq: math::simd::ftransmute64_6(math::simd::fmul64_6x6(params.sign, ib_eq)),
            g_pi: math::simd::ftransmute64_6(dib_dvbe),
            g_mu: math::simd::ftransmute64_6(dib_dvbc),
            g_m: math::simd::ftransmute64_6(dic_dvbe),
            g_mr: math::simd::ftransmute64_6(dic_dvbc),
            det_inv: math::simd::ftransmute64_6(math::simd::fdiv64_2x6(one, det)),
        }
    }
}
