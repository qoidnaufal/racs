//! # Gummel-Poon Bipolar Transistor Model — Unified NPN + PNP
//! 
//! Devices modelled with real SPICE parameters:
//!
//!   PNP — MPSA63  (Darlington, 30V/0.5A — uses internal QPWR model)
//!   PNP — MPSA70  (Siemens, 20V/0.5A   — Siemens SPICE model)
//!   NPN — MPSA20  (Zetex,   80V/0.1A   — two source variants shown)
//!
//! Note on MPSA63: It is a two-transistor Darlington internally.
//! We simulate Q1/Q2 as a composite using the QPWR transistor
//! parameters — the effective β is ≈ β²+2β ≈ 65000 at low currents.
//!
//! Note on "MPSA20-5": the "-5" suffix is a gain-group mark used
//! by some distributors (hFE ≥ 400). The Zetex SPICE BF=400
//! naturally represents this grade.
//!
//! Sign convention (IEEE / SPICE):
//!   NPN forward active:  I_C > 0,  I_B > 0,  I_E < 0
//!   PNP forward active:  I_C < 0,  I_B > 0,  I_E > 0
//!   All currents positive = INTO the terminal.
//!
//! # Sources:
//!   MPSA63  — Oregano SPICE lib (github.com/drahnr/oregano)
//!   MPSA70  — Oregano SPICE lib (Siemens, github.com/drahnr/oregano)
//!   MPSA20  — Zetex SPICE lib   (KiCad-Spice-Library) &
//!              National SPICE lib (techlib.com AIM-Spice)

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
    pub fn calc(self, vb: f64, vc: f64, ve: f64) -> State {
        match self {
            Transistor::MPSA63 => MPSA63.calculate(ve - vb, vc - vb),
            Transistor::MPSA70 => MPSA70.calculate(ve - vb, vc - vb),
            Transistor::MPSA20 => MPSA20.calculate(vb - ve, vb - vc),
            Transistor::MPSA20National => MPSA20_NATIONAL.calculate(vb - ve, vb - vc),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Polarity { PNP, NPN }

#[derive(Debug, Clone)]
pub struct Params {
    pub polarity: Polarity,
    // DC current gain
    pub is:  f64,   // Transport saturation current (A)
    pub bf:  f64,   // Ideal max forward beta
    pub br:  f64,   // Ideal max reverse beta
    pub nf:  f64,   // Forward emission coefficient
    pub nr:  f64,   // Reverse emission coefficient
    // Early effect
    pub vaf: f64,   // Forward Early voltage (V)
    pub var: f64,   // Reverse Early voltage (V)
    // High-injection knee currents
    pub ikf: f64,   // Forward knee current (A)
    pub ikr: f64,   // Reverse knee current (A)
    // Leakage (non-ideal base currents)
    pub ise: f64,   // B-E leakage saturation current (A)
    pub isc: f64,   // B-C leakage saturation current (A)
    pub ne:  f64,   // B-E leakage emission coefficient
    pub nc:  f64,   // B-C leakage emission coefficient
}

pub const MPSA63: Params = Params {
    polarity: Polarity::PNP,
    is:  600e-15,
    bf:  255.0,
    br:  4.0,
    nf:  1.0,
    nr:  1.0,
    vaf: 98.6,
    var: 40.0,
    ikf: 0.24,
    ikr: 0.36,
    ise: 14.8e-12,
    isc: 1.0e-15,
    ne:  2.0,
    nc:  2.0,
};

pub const MPSA70: Params = Params {
    polarity: Polarity::PNP,
    is:  28.0e-15,
    bf:  284.436,
    br:  4.8,
    nf:  1.0,
    nr:  1.005,
    vaf: 43.0,
    var: 6.96,
    ikf: 0.380,
    ikr: 0.932,
    ise: 24.903e-15,
    isc: 0.125e-12,
    ne:  2.234,
    nc:  2.074,
};

pub const MPSA20: Params = Params {
    polarity: Polarity::NPN,
    is:  18.0e-15,
    bf:  400.0,
    br:  35.5,
    nf:  0.9955,
    nr:  1.005,
    vaf: 80.0,
    var: 12.5,
    ikf: 0.14,
    ikr: 0.03,
    ise: 50.0e-15,
    isc: 0.172e-12,
    ne:  1.46,
    nc:  1.27,
};

pub const MPSA20_NATIONAL: Params = Params {
    polarity: Polarity::NPN,
    is:  1.949e-15,
    bf:  873.5,
    br:  3.237,
    nf:  1.0,
    nr:  1.0,
    vaf: 30.7,
    var: 10.0,
    ikf: 73.69e-3,
    ikr: 0.0,
    ise: 2.059e-15,
    isc: 0.0,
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
        let icc = self.is * ((v_be / (self.nf * VT)).exp() - 1.0);
        let iec = self.is * ((v_bc / (self.nr * VT)).exp() - 1.0);

        let q1 = 1.0 / (1.0 - v_bc / self.vaf - v_be / self.var);

        let ikr_safe = if self.ikr > 0.0 { self.ikr } else { f64::INFINITY };
        let q2 = icc / self.ikf + iec / ikr_safe;

        let qb = (q1 / 2.0) * (1.0 + (1.0 + 4.0 * q2).sqrt());

        let i_transport = (icc - iec) / qb;

        let ibe_leak = self.ise * ((v_be / (self.ne * VT)).exp() - 1.0);
        let isc_safe = if self.isc > 0.0 { self.isc } else { 0.0 };
        let ibc_leak = isc_safe * ((v_bc / (self.nc * VT)).exp() - 1.0);

        let ic_npn = i_transport - iec / self.br - ibc_leak;
        let ib_npn = icc / self.bf + iec / self.br + ibe_leak + ibc_leak;
        let ie_npn = -(ic_npn + ib_npn);

        let (i_c, i_b, i_e) = match self.polarity {
            Polarity::PNP => (-ic_npn, -ib_npn, -ie_npn),
            Polarity::NPN => (ic_npn, ib_npn, ie_npn),
        };

        // --- derivatives ---

        let d_icc_be = (icc + self.is) / (self.nf * VT);
        let d_iec_bc = (iec + self.is) / (self.nr * VT);

        let dq1_be = q1 * q1 / self.var;
        let dq1_bc = q1 * q1 / self.vaf;

        let dq2_be = d_icc_be / self.ikf;
        let dq2_bc = if self.ikr > 0.0 { d_iec_bc / self.ikr } else { 0.0 };

        let sq = (1.0 + 4.0 * q2).sqrt();
        let dqb_be = 0.5 * (dq1_be * (1.0 + sq) + q1 * 2.0 * dq2_be / sq);
        let dqb_bc = 0.5 * (dq1_bc * (1.0 + sq) + q1 * 2.0 * dq2_bc / sq);

        let qb2 = qb * qb;
        let icc_minus_iec = icc - iec;
        let dit_be = (d_icc_be * qb - icc_minus_iec * dqb_be) / qb2;
        let dit_bc = (-d_iec_bc * qb - icc_minus_iec * dqb_bc) / qb2;

        let d_ibe_be = (ibe_leak + self.ise) / (self.ne * VT);
        let d_ibc_bc = if isc_safe > 0.0 { (ibc_leak + isc_safe) / (self.nc * VT) } else { 0.0 };

        let dic_be = dit_be;
        let dic_bc = dit_bc - d_iec_bc / self.br - d_ibc_bc;
        let dib_be = d_icc_be / self.bf + d_ibe_be;
        let dib_bc = d_iec_bc / self.br + d_ibc_bc;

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
