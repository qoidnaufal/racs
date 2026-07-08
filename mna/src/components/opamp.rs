use core::cell::Cell;

#[derive(Clone, Copy, Debug)]
pub enum OpAmpKind {
    TL072,
    NE5532,
    OPA2134,
}

impl OpAmpKind {
    #[inline]
    pub const fn params<'a>(self) -> &'a OpAmpParams {
        match self {
            Self::TL072 => &TL072,
            Self::NE5532 => &NE5532,
            Self::OPA2134 => &OPA2134,
        }
    }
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

pub struct OpAmp {
    pub kind: OpAmpKind,
    max_delta: f64,
    pub v_out: Cell<f64>,
    v_max: f64,
}

impl OpAmp {
    pub const fn new(sample_rate: f64, v_cc: f64, v_ee: f64, kind: OpAmpKind) -> Self {
        let params = kind.params();
        let dt = sample_rate.recip();
        let v_max = (v_cc - 0.5) - (v_ee + 0.5);
        Self {
            kind: OpAmpKind::TL072,
            max_delta: params.slew_rate * 1e6 * dt / v_max,
            v_out: Cell::new(0.0),
            v_max,
        }
    }

    pub const fn tl072(sample_rate: f64, v_cc: f64, v_ee: f64) -> Self {
        Self::new(sample_rate, v_cc, v_ee, OpAmpKind::TL072)
    }

    pub const fn ne5532(sample_rate: f64, v_cc: f64, v_ee: f64) -> Self {
        Self::new(sample_rate, v_cc, v_ee, OpAmpKind::NE5532)
    }

    pub const fn opa2134(sample_rate: f64, v_cc: f64, v_ee: f64) -> Self {
        Self::new(sample_rate, v_cc, v_ee, OpAmpKind::OPA2134)
    }

    pub const fn params<'a>(&'a self) -> &'a OpAmpParams {
        self.kind.params()
    }

    pub fn update_sample_rate(&mut self, sample_rate: f64) {
        let params = self.params();
        self.max_delta = params.slew_rate * 1e6 * sample_rate.recip() / self.v_max;
    }

    #[inline]
    pub fn slew_limit(&self, mut v: f64) -> f64 {
        let v_out = self.v_out.get();
        let delta = v - v_out;
        if delta.abs() > self.max_delta {
            v = v_out + self.max_delta * delta.signum();
        }
        self.v_out.set(v);
        v
    }
}

pub struct OpAmpState {
    pub v_eq: f64,
    /// dVout/d(Vp - Vn)
    pub g: f64,
}

impl OpAmpState {
    pub fn calc(op_amp: &OpAmp, v_p: f64, v_n: f64) -> Self {
        use core::f64::consts::{FRAC_2_PI, FRAC_PI_2};

        let params = op_amp.params();
        let a = params.a_ol;
        let v_delta = v_p - v_n;

        let arg = FRAC_PI_2 * a * v_delta / op_amp.v_max;

        let v_out = op_amp.v_max * FRAC_2_PI * arg.atan();
        let g = a / (1.0 + arg.powi(2));
        let v_eq = g * v_delta - v_out;

        Self {
            v_eq,
            g,
        }
    }
}
