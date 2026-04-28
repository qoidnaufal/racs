const BOLTZMANN: f64 = 1.380649e-23;
const CHARGE: f64 = 1.602176634e-19;
const TEMPERATURE: f64 = 300.0;
const VT: f64 = BOLTZMANN * TEMPERATURE / CHARGE;

#[derive(Clone, Copy)]
pub enum Transistor {
    MPSA63,
    MPSA70,
    MPSA20,
    MPSA20National,
}

impl Transistor {
    #[inline(always)]
    pub fn calc(self, v_b: f64, v_c: f64, v_e: f64) -> State {
        match self {
            Transistor::MPSA63 => MPSA63.calculate(v_b - v_e, v_b - v_c),
            Transistor::MPSA70 => MPSA70.calculate(v_b - v_e, v_b - v_c),
            Transistor::MPSA20 => MPSA20.calculate(v_b - v_e, v_b - v_c),
            Transistor::MPSA20National => MPSA20_NATIONAL.calculate(v_b - v_e, v_b - v_c),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Polarity {
    NPN = 1,
    PNP = -1,
}

#[derive(Debug, Clone)]
pub struct Params {
    pub polarity: Polarity,

    /// Transport saturation current (A)
    pub is: f64,
    pub beta_f: f64,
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
    
    pub is_be: f64,
    pub is_bc: f64,
    /// B-E leakage emission coefficient
    pub ne: f64,
    /// B-C leakage emission coefficient
    pub nc: f64,
}

pub const MPSA63: Params = Params {
    polarity: Polarity::PNP,
    is:  600e-15,
    beta_f:  255.0,
    beta_r:  4.0,
    nf:  1.0,
    nr:  1.0,
    va_f: 98.6,
    va_r: 40.0,
    ikf: 0.24,
    ikr: 0.36,
    is_be: 14.8e-12,
    is_bc: 1.0e-15,
    ne:  2.0,
    nc:  2.0,
};

pub const MPSA70: Params = Params {
    polarity: Polarity::PNP,
    is:  28.0e-15,
    beta_f:  284.436,
    beta_r:  4.8,
    nf:  1.0,
    nr:  1.005,
    va_f: 43.0,
    va_r: 6.96,
    ikf: 0.380,
    ikr: 0.932,
    is_be: 24.903e-15,
    is_bc: 0.125e-12,
    ne:  2.234,
    nc:  2.074,
};

pub const MPSA20: Params = Params {
    polarity: Polarity::NPN,
    is:  18.0e-15,
    beta_f:  400.0,
    beta_r:  35.5,
    nf:  0.9955,
    nr:  1.005,
    va_f: 80.0,
    va_r: 12.5,
    ikf: 0.14,
    ikr: 0.03,
    is_be: 50.0e-15,
    is_bc: 0.172e-12,
    ne:  1.46,
    nc:  1.27,
};

pub const MPSA20_NATIONAL: Params = Params {
    polarity: Polarity::NPN,
    is:  1.949e-15,
    beta_f:  873.5,
    beta_r:  3.237,
    nf:  1.0,
    nr:  1.0,
    va_f: 30.7,
    va_r: 10.0,
    ikf: 73.69e-3,
    ikr: 0.0,
    is_be: 2.059e-15,
    is_bc: 0.0,
    ne:  1.203,
    nc:  2.0,
};

#[derive(Debug, Clone, PartialEq)]
pub enum Region {
    ForwardActive,
    Saturation,
    Cutoff,
    ReverseActive
}

// impl Region {
//     fn get(v_be: f64, v_bc: f64, params: &Params) -> Self {
//         const TH: f64 = 0.1;
//         match (v_be > TH, v_bc > TH) {
//             (true,  false) => Self::ForwardActive,
//             (true,  true)  => Self::Saturation,
//             (false, false) => Self::Cutoff,
//             (false, true)  => Self::ReverseActive,
//         }
//     }
// }

pub struct State {
    pub v_be: f64,
    pub v_bc: f64,
    pub icc: f64,
    pub iec: f64,
    pub q1: f64,
    pub q2: f64,
    pub qb: f64,
    pub i_transport: f64,
    pub i_c: f64,
    pub i_b: f64,
    pub i_e: f64,

    pub gm:  f64,
    pub go:  f64,
    pub gpi: f64,
}

impl Params {
    pub fn calculate(&self, v_be: f64, v_bc: f64) -> State {
        let nc_vt = self.nc * VT;
        let ne_vt = self.ne * VT;
        let nf_vt = self.nf * VT;

        let icc = self.is * ((v_be / nf_vt).exp() - 1.0);
        let iec = self.is * ((v_bc / nf_vt).exp() - 1.0);

        let q1 = 1.0 / (1.0 - v_bc / self.va_f - v_be / self.va_r);

        let ikr_safe = if self.ikr > 0.0 { self.ikr } else { f64::INFINITY };
        let q2 = icc / self.ikf + iec / ikr_safe;

        let qb = (q1 / 2.0) * (1.0 + (1.0 + 4.0 * q2).sqrt());

        let i_transport = (icc - iec) / qb;

        let ibe_leak = self.is_be * ((v_be / ne_vt).exp() - 1.0);
        let isc_safe = if self.is_bc > 0.0 { self.is_bc } else { 0.0 };
        let ibc_leak = isc_safe * ((v_bc / nc_vt).exp() - 1.0);

        let ic_npn = i_transport - iec / self.beta_r - ibc_leak;
        let ib_npn = icc / self.beta_f + iec / self.beta_r + ibe_leak + ibc_leak;
        let ie_npn = -(ic_npn + ib_npn);

        let (i_c, i_b, i_e) = match self.polarity {
            Polarity::PNP => (-ic_npn, -ib_npn, -ie_npn),
            Polarity::NPN => (ic_npn, ib_npn, ie_npn),
        };

        // --- derivatives ---

        let d_icc_be = (icc + self.is) / nf_vt;
        let d_iec_bc = (iec + self.is) / (self.nr * VT);

        let q1_sq = q1 * q1;
        let dq1_be = q1_sq / self.va_r;
        let dq1_bc = q1_sq / self.va_f;

        let dq2_be = d_icc_be / self.ikf;
        let dq2_bc = if self.ikr > 0.0 { d_iec_bc / self.ikr } else { 0.0 };

        let sq = (1.0 + 4.0 * q2).sqrt();
        let dqb_be = 0.5 * (dq1_be * (1.0 + sq) + q1 * 2.0 * dq2_be / sq);
        let dqb_bc = 0.5 * (dq1_bc * (1.0 + sq) + q1 * 2.0 * dq2_bc / sq);

        let qb2 = qb * qb;
        let icc_minus_iec = icc - iec;
        let dit_be = (d_icc_be * qb - icc_minus_iec * dqb_be) / qb2;
        let dit_bc = (-d_iec_bc * qb - icc_minus_iec * dqb_bc) / qb2;

        let d_ibe_be = (ibe_leak + self.is_be) / ne_vt;
        let d_ibc_bc = if isc_safe > 0.0 { (ibc_leak + isc_safe) / nc_vt } else { 0.0 };

        let dic_be = dit_be;
        let dic_bc = dit_bc - d_iec_bc / self.beta_r - d_ibc_bc;
        let dib_be = d_icc_be / self.beta_f + d_ibe_be;
        let dib_bc = d_iec_bc / self.beta_r + d_ibc_bc;

        let gm = dic_be + dic_bc;
        let go = -dic_bc;
        let gpi = dib_be + dib_bc;

        State {
            v_be,
            v_bc,
            icc,
            iec,
            q1,
            q2,
            qb,
            i_transport,
            i_c,
            i_b,
            i_e,
            gm,
            go,
            gpi,
        }
    }
}
