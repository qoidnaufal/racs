//! # Linearized plate Current
//! Ia-linear = Ia0 + gm1(Vg1(1) - Vg1(0)) + gds(Va(1) - Va(0)) + gm2(Vg2(1) - Vg2(0))
//! I-offset = Ia(0) - (gm * Vg1(0)) - (gds * Va(0)) - (gm2 * Vg2(0))
//!
//! # Transformer Equations
//! Vprimary - (n * Vsecondary) = 0 => (VN021 - VN013) - (n * (VN014 - VGND)) = 0

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PentodeModel {
    GC6L6,
    EL34
}

pub const CAG_PENTODE: f64 = 0.4e-12;
pub const CAK_PENTODE: f64 = 12e-12;
pub const CGK_PENTODE: f64 = 10e-12;

pub struct Params {
    pub mu: f64,
    pub kp: f64,
    pub kvb: f64,
    pub kg1: f64,
    pub kg2: f64,
    pub x: f64,
}

pub const GC6L6: Params = Params {
    mu: 8.7,
    kp: 48.0,
    kvb: 12.0,
    kg1: 1060.0,
    kg2: 4500.0,
    x: 1.35,
};

pub const EL34: Params = Params {
    mu: 11.0,
    kp: 48.0,
    kvb: 12.0,
    kg1: 650.0,
    kg2: 4500.0,
    x: 1.35,
};

pub struct State {
    /// Grid current
    pub ig: f64,
    /// Plate current
    pub ip: f64,
    /// dIg/dVg
    pub g_grid: f64,
    /// dIp/dVp
    pub g_plate: f64,
    /// dIp/dVg1
    pub g_m1: f64,
    /// dIp/dVg2
    pub g_m2: f64,
}

impl PentodeModel {
    pub fn calc(self, v_p: f64, v_g1: f64, v_g2: f64) -> State {
        match self {
            PentodeModel::GC6L6 => GC6L6.calc(v_p, v_g1, v_g2),
            PentodeModel::EL34 => EL34.calc(v_p, v_g1, v_g2),
        }
    }
}

use core::f64::consts::FRAC_2_PI;

impl Params {
    pub fn calc(&self, v_p: f64, v_g1: f64, v_g2: f64) -> State {
        let v_g2 = v_g2.max(1e-6);

        let arg = self.kp * (self.mu.recip() + v_g1 / v_g2);
        let softplus = softplus(arg);
        let e1 = ((v_g2 / self.kp) * softplus).max(0.0);

        let atan_term = (v_p/self.kvb).atan();
        let e1_pow_x = e1.powf(self.x);
        let e1px_kg1 = e1_pow_x * self.kg1.recip();
        let ip_arg = e1px_kg1 * FRAC_2_PI;
        let ip = (ip_arg * atan_term).max(0.0);
        let ig = v_g2.powf(self.x) / self.kg2;

        let de1_dvg1 = sigmoid(arg);
        let de1_dvg2 = softplus / self.kp - (v_g1 / v_g2) * de1_dvg1;

        let mask = (e1 > 1e-12) as u8 as f64;
        let g_plate = mask * (ip_arg * self.kvb / (self.kvb * self.kvb + v_p * v_p));
        let g_m1 = mask * (self.x * ip / e1 * de1_dvg1);
        let g_m2 = mask * (self.x * ip / e1 * de1_dvg2);

        let g_grid = self.x * ig / v_g2;

        State {
            ig,
            ip,
            g_grid,
            g_plate,
            g_m1,
            g_m2,
        }
    }
}

const EXP_LIMIT: f64 = 80.0;

#[inline(always)]
fn softplus(x: f64) -> f64 {
    if x > EXP_LIMIT {
        x
    } else if x < -EXP_LIMIT {
        1e-12
    } else {
        x.exp().ln_1p()
    }
}

#[inline(always)]
fn sigmoid(x: f64) -> f64 {
    if x > EXP_LIMIT {
        1.0
    } else if x < -EXP_LIMIT {
        1e-12
    } else {
        let e = x.exp();
        e / (1.0 + e)
    }
}
