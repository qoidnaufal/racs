pub enum OpAmpModel {
    TL072,
    NE5532,
    OPA2134,
}

impl OpAmpModel {
    #[inline(always)]
    pub fn params<'a>(&'a self) -> &'a OpAmp {
        match self {
            OpAmpModel::TL072 => &TL072,
            OpAmpModel::NE5532 => &NE5532,
            OpAmpModel::OPA2134 => &OPA2134,
        }
    }

    #[inline(always)]
    pub fn derived(&self) -> OpAmpDerived {
        self.params().derived()
    }
}

pub struct OpAmp {
    pub open_loop_gain: f64,
    pub slew_rate: f64,
    pub gbw: f64,
    pub r_out: f64,
}

pub const TL072: OpAmp = OpAmp {
    open_loop_gain: 200e5,
    slew_rate: 13.0,
    gbw: 3e6,
    r_out: 200.0,
};

pub const NE5532: OpAmp = OpAmp {
    open_loop_gain: 100e5,
    slew_rate: 9.0,
    gbw: 10e6,
    r_out: 70.0,
};

pub const OPA2134: OpAmp = OpAmp {
    open_loop_gain: 1.2e6,
    slew_rate: 20.0,
    gbw: 8e6,
    r_out: 10.0,
};

pub struct OpAmpDerived {
    pub gm: f64,
    pub cc: f64,
    pub g_int: f64,
    pub g_out: f64,
}

impl OpAmp {
    #[inline(always)]
    pub fn derived(&self) -> OpAmpDerived {
        let g_int = 1.0 / 1e6;
        let gm = self.open_loop_gain * g_int;
        let cc = gm / (2.0 * core::f64::consts::PI * self.gbw);

        OpAmpDerived {
            gm,
            cc,
            g_int,
            g_out: self.r_out.recip(),
        }
    }
}
