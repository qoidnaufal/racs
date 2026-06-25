// use crate::NodeId;

#[derive(Clone, Copy, Debug)]
pub enum OpAmpKind {
    TL072,
    NE5532,
    OPA2134,
}

impl OpAmpKind {
    pub const fn params(self) -> &'static OpAmpParams {
        match self {
            OpAmpKind::TL072 => &TL072,
            OpAmpKind::NE5532 => &NE5532,
            OpAmpKind::OPA2134 => &OPA2134,
        }
    }
}

pub struct OpAmp {
    kind: OpAmpKind,
    max_delta: f64,
    pub v_out: f64,
}

pub struct OpAmpParams {
    pub a_ol: f64,
    pub r_out: f64,
    pub r_in: f64,
    pub slew_rate: f64,
}

pub const TL072: OpAmpParams = OpAmpParams {
    a_ol: 2e5,
    r_out: 100.0,
    r_in: 1e12,
    slew_rate: 13.0,
};

pub const NE5532: OpAmpParams = OpAmpParams {
    a_ol: 1e5,
    r_out: 70.0,
    r_in: 1e12,
    slew_rate: 9.0,
};

pub const OPA2134: OpAmpParams = OpAmpParams {
    a_ol: 1e6,
    r_out: 10.0,
    r_in: 1e13,
    slew_rate: 20.0,
};

impl OpAmp {
    pub const fn tl072(sample_rate: f64) -> Self {
        let params = &TL072;
        let dt = sample_rate.recip();
        Self {
            kind: OpAmpKind::TL072,
            max_delta: params.slew_rate * 1e6 * dt,
            v_out: 0.0,
        }
    }

    pub const fn ne5532(sample_rate: f64) -> Self {
        let params = &NE5532;
        let dt = sample_rate.recip();
        Self {
            kind: OpAmpKind::NE5532,
            max_delta: params.slew_rate * 1e6 * dt,
            v_out: 0.0,
        }
    }

    pub const fn opa2134(sample_rate: f64) -> Self {
        let params = &OPA2134;
        let dt = sample_rate.recip();
        Self {
            kind: OpAmpKind::OPA2134,
            max_delta: params.slew_rate * 1e6 * dt,
            v_out: 0.0,
        }
    }

    pub const fn params(&self) -> &'static OpAmpParams {
        match self.kind {
            OpAmpKind::TL072 => &TL072,
            OpAmpKind::NE5532 => &NE5532,
            OpAmpKind::OPA2134 => &OPA2134,
        }
    }

    pub fn update_sample_rate(&mut self, sample_rate: f64) {
        let params = self.params();
        self.max_delta = params.slew_rate * 1e6 * sample_rate.recip();
    }

    #[inline]
    pub fn update_v_out(
        &mut self,
        v_p: f64,
        v_n: f64,
        v_cc: f64,
        v_ee: f64,
    ) -> f64 {
        let v_target = (v_p - v_n).max(v_ee + 0.5).min(v_cc - 0.5);
        let change = (v_target - self.v_out).clamp(-self.max_delta, self.max_delta);
        self.v_out += change;
        self.v_out
    }

    #[inline]
    pub fn calc_i_g(&self, v: f64, v_cc: f64, v_ee: f64) -> (f64, f64) {
        let (mut i, mut g) = calc_i_g_inner(v, v_cc, v_ee);
        let delta = v - self.v_out;
        if delta.abs() > self.max_delta {
            i += (delta.signum() * self.max_delta - delta) * 1e-3;
            g += 1e-3;
        }
        (i, g)
    }
}

const G_CLAMP: f64 = 0.007;
const K_KNEE: f64 = 0.5;
const LIMIT: f64 = 20.0;

#[inline]
fn calc_i_g_inner(v: f64, v_cc: f64, v_ee: f64) -> (f64, f64) {
    let v1 = (v - v_cc) / K_KNEE;
    let v2 = (v - v_ee) / K_KNEE;

    let v_hi = K_KNEE * softplus(v1);
    let v_lo = K_KNEE * softplus(-v2);
    let i = (v_hi - v_lo) * G_CLAMP;

    let g_hi = 1.0 / (1.0 + (-v1).exp());
    let g_lo = 1.0 / (1.0 + v2.exp());
    let g = (g_hi + g_lo) * G_CLAMP;

    (i, g)
}

#[inline]
pub fn softplus(x: f64) -> f64 {
    if x > LIMIT {
        x
    } else if x < -LIMIT {
        0.0
    } else {
        x.exp().ln_1p()
    }
}
