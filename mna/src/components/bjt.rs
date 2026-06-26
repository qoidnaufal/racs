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
    pub is: f64,
    /// Forward Current gain
    pub beta_f: f64,
    /// Reverse Current gain
    pub beta_r: f64,
    /// Forward emission coefficient
    pub nf: f64,
    /// Reverse emission coefficient
    pub nr: f64,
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
    /// B-E leakage emission coefficient
    pub ne: f64,
    /// B-C leakage emission coefficient
    pub nc: f64,

    pub rb: f64,
    pub rc: f64,
    pub re: f64,
}

/// MPSA63 PNP
/// + IS=600E-15 NF=1 BF=255 VAF=98.6 IKF=.24 ISE=14.8P NE=2
/// + BR=4 NR=1 VAR=40 IKR=.36 RE=.8 RB=3.2 RC=.32 XTB=1.5
/// + CJE=132P VJE=.74 MJE=.45 CJC=6.96P VJC=1.1 MJC=.24 TF=60.3N TR=2.6U
pub const MPSA63: Params = Params {
    polarity: Polarity::Pnp,
    is: 600e-15,
    beta_f: 255.0,
    beta_r: 4.0,
    nf: 1.0,
    nr: 1.0,
    va_f: 98.6,
    va_r: 40.0,
    ikf: 0.24,
    ikr: 0.36,
    is_be: 14.8e-12,
    is_bc: 0.0,
    ne: 2.0,
    nc: 2.0,

    rb: 3.2,
    rc: 0.32,
    re: 0.8,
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
    is: 28.0e-15,
    beta_f: 284.436,
    beta_r: 4.8,
    nf: 1.0,
    nr: 1.005,
    va_f: 43.0,
    va_r: 6.96,
    ikf: 0.380,
    ikr: 0.932,
    is_be: 24.903e-15,
    is_bc: 0.125e-12,
    ne: 2.234,
    nc: 2.074,

    rb: 2.2,
    rc: 2.251,
    re: 0.3,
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
    is: 45.0e-15,
    beta_f: 516.544,
    beta_r: 7.745,
    nf: 1.010,
    nr: 1.015,
    va_f: 74.0,
    va_r: 14.0,
    ikf: 0.708,
    ikr: 1.0,
    is_be: 55.668e-15,
    is_bc: 1.084e-12,
    ne: 2.567,
    nc: 4.063,

    rb: 9.0,
    rc: 1.445,
    re: 0.35,
};

/// QMPSA20 NPN
/// + IS=1.8E-14 BF=400 NF=0.9955 VAF=80 IKF=0.14 ISE=5E-14 
/// + NE=1.46 BR=35.5 NR=1.005 VAR=12.5 IKR=0.03 ISC=1.72E-13 NC=1.27 RB=0.56 
/// + RE=0.6 RC=0.25 CJE=1.3E-11 TF=6.4E-10 CJC=4E-12 VJC=0.54 TR=5.072E-8
pub const QMPSA20: Params = Params {
    polarity: Polarity::Npn,
    is: 1.8e-14,
    beta_f: 400.0,
    beta_r: 35.5,
    nf: 0.9955,
    nr: 1.005,
    va_f: 80.0,
    va_r: 12.5,
    ikf: 0.14,
    ikr: 0.03,
    is_be: 5e-14,
    is_bc: 1.72e-13,
    ne: 1.46,
    nc: 1.27,

    rb: 0.56,
    rc: 0.25,
    re: 0.6,
};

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
    #[inline]
    fn gummel_poon(&self, v_b: f64, v_c: f64, v_e: f64) -> GummelPoon {
        let sign = self.polarity.sign();

        let v_be = ((v_b - v_e) * sign).max(0.8);
        let v_ce = ((v_c - v_e) * sign).max(0.8);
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
        let vt_nf = VT * self.nf;
        let vt_nr = VT * self.nr;
        let vt_ne = VT * self.ne;
        let vt_nc = VT * self.nc;

        let arg_vbe = v_be / vt_nf;
        let arg_vbc = v_bc / vt_nr;
    
        let (exp_vbe_m1, exp_vbe) = safe_exp_m1(arg_vbe);
        let (exp_vbc_m1, exp_vbc) = safe_exp_m1(arg_vbc);

        let dexp_vbe = exp_vbe / vt_nf;
        let dexp_vbc = exp_vbc / vt_nr;

        let i_f = self.is * exp_vbe_m1;
        let i_r = self.is * exp_vbc_m1;

        // let q1 = 1.0 + v_be / self.va_r + v_bc / self.va_f;
        let q1 = 1.0 / (1.0 - v_be / self.va_r - v_bc / self.va_f);
        let q2 = i_f / self.ikf + i_r / self.ikr;
        let inner = q2.mul_add(4.0, 1.0);
        let sqrt = inner.sqrt();
        let qb = q1 / 2.0 * (1.0 + sqrt);

        let i_bei = i_f / self.beta_f;
        let i_bci = i_r / self.beta_r;
        let i_t = (i_f - i_r) / qb;

        let g_if = self.is * dexp_vbe;
        let g_ir = self.is * dexp_vbc;
        let g_bei = g_if / self.beta_f;
        let g_bci = g_ir / self.beta_r;

        let (i_ben, g_ben) = {
            let (e_m1, e) = safe_exp_m1(v_be / vt_ne);
            (self.is_be * e_m1, self.is_be / vt_ne * e)
        };

        let i_be = i_bei + i_ben;
        let g_pi = g_bei + g_ben + G_MIN;

        let (i_bcn, g_bcn) = if self.is_bc > 0.0 {
            let (e_m1, e) = safe_exp_m1(v_bc / vt_nc);
            (self.is_bc * e_m1, self.is_bc / vt_nc * e)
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

// #[inline]
// fn safe_exp(x: f64) -> (f64, f64) {
//     const LIMIT: f64 = 40.0;
//     if x > LIMIT {
//         let e = LIMIT.exp();
//         (e + e * (x - LIMIT), e)
//     } else {
//         let e = x.exp();
//         (e, e)
//     }
// }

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

        let vt_nf = VT * self.nf;
        let vt_nr = VT * self.nr;
        
        let v_be_vt = v_be_eff / vt_nf;
        let v_bc_vt = v_bc_eff / vt_nr;
        
        let is_bf = self.is / self.beta_f;
        let is_br = self.is / self.beta_r;
        
        let (exp_m1_vbe, dexp_vbe) = safe_exp_m1(v_be_vt);
        let (exp_m1_vbc, dexp_vbc) = safe_exp_m1(v_bc_vt);

        let i_be = is_bf * exp_m1_vbe;
        let i_bc = is_br * exp_m1_vbc;
        let i_cc = self.is * (exp_m1_vbe - exp_m1_vbc);

        let i_b = (i_be + i_bc) * sign;
        let i_c = (i_cc - i_bc) * sign;

        let gbe = (is_bf / vt_nf) * dexp_vbe + G_MIN;
        let gbc0 = (is_br / vt_nr) * dexp_vbc;
        let gbc = gbc0 + G_MIN;
        
        let gm = (self.is / vt_nf) * dexp_vbe;
        let go = -(self.is / vt_nr) * dexp_vbc - gbc0;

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
