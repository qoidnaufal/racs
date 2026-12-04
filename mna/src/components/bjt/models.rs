use crate::components::diode::VT;
use super::Polarity;

pub struct Params {
    pub(crate) polarity: Polarity,
    /// Transport saturation Current
    pub i_s: f64,
    /// Forward Current gain (1/βf)
    pub beta_f_inv: f64,
    /// Reverse Current gain (1/βr)
    pub beta_r_inv: f64,
    /// Forward early Voltage
    pub va_f_inv: f64,
    /// Reverse early Voltage
    pub va_r_inv: f64,
    /// Forward knee Current
    pub ikf_inv: f64,
    /// Reverse knee Current
    pub ikr_inv: f64,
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

    pub(crate) vt_nf: f64,
    pub(crate) vt_nr: f64,
    pub(crate) vt_nc: f64,
    pub(crate) vt_ne: f64,
}

impl Params {
    pub fn sign(&self) -> f64 {
        self.polarity.sign()
    }

    pub(crate) fn v_be_crit(&self) -> f64 {
        crate::components::diode::v_crit(self.vt_nf, self.i_s)
    }

    pub(crate) fn v_bc_crit(&self) -> f64 {
        crate::components::diode::v_crit(self.vt_nr, self.i_s)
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
    beta_f_inv: 1.0 / 255.0,
    beta_r_inv: 1.0 / 4.0,
    va_f_inv: 1.0 / 98.6,
    va_r_inv: 1.0 / 40.0,
    ikf_inv: 1.0 / (0.24 * 0.1),
    ikr_inv: 1.0 / (0.36 * 0.1),
    is_be: 14.8e-12 * 0.1,
    is_bc: 0.0 * 0.1,

    irb: f64::INFINITY,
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
    beta_f_inv: 1.0 / 255.0,
    beta_r_inv: 1.0 / 4.0,
    va_f_inv: 1.0 / 98.6,
    va_r_inv: 1.0 / 40.0,
    ikf_inv: 1.0 / 0.24,
    ikr_inv: 1.0 / 0.36,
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
    beta_f_inv: 1.0 / 284.436,
    beta_r_inv: 1.0 / 4.8,
    va_f_inv: 1.0 / 43.0,
    va_r_inv: 1.0 / 6.96,
    ikf_inv: 1.0 / 0.380,
    ikr_inv: 1.0 / 0.932,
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
    beta_f_inv: 1.0 / 516.544,
    beta_r_inv: 1.0 / 7.745,
    va_f_inv: 1.0 / 74.0,
    va_r_inv: 1.0 / 14.0,
    ikf_inv: 1.0 / 0.708,
    ikr_inv: 1.0,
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
    beta_f_inv: 1.0 / 227.3,
    beta_r_inv: 1.0 / 6.121,
    va_f_inv: 1.0 / 110.0,
    va_r_inv: 1.0 / 36.14,
    ikf_inv: 1.0 / 1.074,
    ikr_inv: 1.0 / 0.073,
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

// BC550C NPN
// Is=7.049f
// Xti=3
// Eg=1.11
// Vaf=23.89
// Bf=493.2
// Ise=99.2f
// Ne=1.829
// Ikf=.1542
// Nk=.6339
// Xtb=1.5
// Br=2.886
// Isc=7.371p
// Nc=1.508
// Ikr=5.426
// Rc=1.175
// Cjc=5.5p
// Mjc=.3132
// Vjc=.4924
// Fc=.5
// Cje=11.5p
// Mje=.6558
// Vje=.5
// Tr=10n
// Tf=420.3p
// Itf=1.374
// Xtf=39.42
// Vtf=10
// Vceo=30
// Icrating=100m

// .MODEL BC550_Cordell npn IS=45f BF=689 VAF=162 IKF=0.09 ISE=4600f NE=2 NF=0.9965 RB=167 RC=1 RE=0.04 CJE=18.7p MJE=0.35 VJE=0.75 CJC=6.2p MJC=0.25 VJC=0.4 FC=0.5 TF=595p XTF=10 VTF=10 ITF=1 TR=10n BR=12.2 IKR=0.34 EG=1.2 XTB=1.65 XTI=3 NC=0.996 NR=1.0 VAR=120 IRB=7e-5 RBM=1.1 XCJC=0.6 ISC=5f mfg=CA030111

pub const BC550C: Params = Params {
    polarity: Polarity::Npn,
    i_s: 7.049e-15,
    beta_f_inv: 1.0 / 493.2,
    beta_r_inv: 1.0 / 2.886,
    va_f_inv: 1.0 / 23.89,
    va_r_inv: 0.0,
    ikf_inv: 1.0 / 0.1542,
    ikr_inv: 1.0 / 5.426,
    is_be: 99.2e-15,
    is_bc: 7.371e-12,

    irb: f64::INFINITY,
    rbm: 0.0,
    rb: 0.0,
    rc: 1.175,
    re: 0.0,

    mjc: 0.3132,
    mje: 0.6558,

    cjc: 5.5e-12,
    cje: 11.5e-12,

    xcjc: 0.0,
    vje: 0.5,
    vjc: 0.4924,
    fc: 0.5,
    tf: 420.3e-12,
    tr: 10e-9,
    ptf: 0.0,
    itf: 1.374,
    vtf: 10.0,
    xtf: 39.42,

    vt_nf: VT * 1.010,
    vt_nr: VT * 1.015,
    vt_nc: VT * 4.063,
    vt_ne: VT * 2.567,
};

// .model BC560C PNP(Is=1.02f Xti=3 Eg=1.11 Vaf=34.62 Bf=401.6 Ise=38.26p Ne=5.635 Ikf=74.73m Nk=.512 Xtb=1.5 Br=9.011 Isc=1.517f Nc=1.831 Ikr=.1469 Rc=1.151 Cjc=9.81p Mjc=.332 Vjc=.4865 Fc=.5 Cje=30p Mje=.3333 Vje=.5 Tr=10n Tf=524p Itf=.9847 Xtf=17.71 Vtf=10 Vceo=30 Icrating=100m mfg=Philips)
