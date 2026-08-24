pub mod em;
pub mod gp;
pub mod models;

use models::{MPSA63A, MPSA63B, MPSA70, MPSA20, ECG159};

pub(crate) const G_MIN: f64 = 1e-12;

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
    pub const fn params<'a>(self) -> &'a models::Params {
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
pub(crate) enum Polarity {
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
