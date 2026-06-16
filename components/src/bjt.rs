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
}

impl Transistor {
    pub fn calc(self, v_be: f64, v_bc: f64) -> State {
        match self {
            Transistor::MPSA63 => MPSA63.calculate(v_be, v_bc),
            Transistor::MPSA70 => MPSA70.calculate(v_be, v_bc),
            Transistor::MPSA20 => MPSA20.calculate(v_be, v_bc),
        }
    }

    pub fn params(self) -> &'static Params {
        match self {
            Transistor::MPSA63 => &MPSA63,
            Transistor::MPSA70 => &MPSA70,
            Transistor::MPSA20 => &MPSA20,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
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

#[derive(Debug, Clone)]
pub struct Params {
    pub polarity: Polarity,

    /// Transport saturation current (A)
    pub is: f64,
    /// Forward current gain
    pub beta_f: f64,
    /// Reverse current gain
    pub beta_r: f64,
    /// Forward emission coefficient
    pub nf: f64,
    /// Reverse emission coefficient
    pub nr: f64,
    
    /// Forward Early voltage (V)
    pub va_f: f64,
    /// Reverse Early voltage (V)
    pub va_r: f64,
    
    /// Forward knee current (A)
    pub ikf: f64,
    /// Reverse knee current (A)
    pub ikr: f64,
    
    /// Base-emitter saturation current
    pub is_be: f64,
    /// Base-collector saturation current
    pub is_bc: f64,

    /// B-E leakage emission coefficient
    pub ne: f64,
    /// B-C leakage emission coefficient
    pub nc: f64,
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
    is_bc: 1.0e-15,
    ne: 2.0,
    nc: 2.0,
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
};

// #[derive(Debug, Clone, PartialEq)]
// pub enum Region {
//     Saturation,
//     Cutoff,
//     ForwardActive,
//     ReverseActive
// }

// impl Region {
//     pub const fn get(v_be: f64, v_bc: f64, params: &Params) -> Self {
//         let vt_nf = -5.0 * params.nf * VT;
//         let vt_nr = -5.0 * params.nr * VT;

//         match (v_be > vt_nf, v_bc > vt_nr) {
//             (true, true)   => Self::Saturation,
//             (false, false) => Self::Cutoff,
//             (true, false)  => Self::ForwardActive,
//             (false, true)  => Self::ReverseActive,
//         }
//     }
// }

pub struct State {
    pub i_c: f64,
    pub i_b: f64,

    pub gm: f64,
    pub go: f64,
    pub gbe: f64,
    pub gbc: f64,
}

impl Params {
    /// Ebers-Moll model
    pub fn calculate(&self, v_be: f64, v_bc: f64) -> State {
        let sign = self.polarity.sign();

        let v_be_eff = v_be.min(0.8) * sign;
        let v_bc_eff = v_bc.min(0.8) * sign;

        let vt_nf = VT * self.nf;
        let vt_nr = VT * self.nr;
        
        let v_be_vt = v_be_eff / vt_nf;
        let v_bc_vt = v_bc_eff / vt_nr;
        
        let is_bf = self.is / self.beta_f;
        let is_br = self.is / self.beta_r;
        
        let exp_m1_vbe = safe_exp_m1(v_be_vt);
        let exp_m1_vbc = safe_exp_m1(v_bc_vt);

        let i_be = is_bf * exp_m1_vbe;
        let i_bc = is_br * exp_m1_vbc;
        let i_cc = self.is * (exp_m1_vbe - exp_m1_vbc);

        let i_b = (i_be + i_bc) * sign;
        let i_c = (i_cc - i_bc) * sign;

        let exp_vbe = safe_exp(v_be_vt);
        let exp_vbc = safe_exp(v_bc_vt);

        let gbe = (is_bf / vt_nf) * exp_vbe + G_MIN;
        let gbc = (is_br / vt_nr) * exp_vbc + G_MIN;
        
        let gm = (self.is / vt_nf) * exp_vbe;
        let go = -(self.is / vt_nr) * exp_vbc - gbc;

        State {
            i_c,
            i_b,
            gm,
            go,
            gbe,
            gbc,
        }
    }
}

#[inline]
fn safe_exp_m1(x: f64) -> f64 {
    const LIMIT: f64 = 500.0;
    if x > LIMIT {
        LIMIT.exp_m1()
    } else {
        x.exp_m1()
    }
}

#[inline]
fn safe_exp(x: f64) -> f64 {
    const LIMIT: f64 = 500.0;
    if x > LIMIT {
        LIMIT.exp()
    } else {
        x.exp()
    }
}
