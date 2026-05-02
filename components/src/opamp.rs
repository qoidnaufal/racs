pub struct OpAmp {
    pub a_ol: f64,
    pub r_out: f64,
    // pub slew_rate: f64,
    // pub gbw: f64,
    // pub r_in: f64,
    // pub v_out: f64,
}

pub struct State {
    pub gm: f64,
    pub cc: f64,
    pub g_int: f64,
    pub g_out: f64,
}

impl OpAmp {
    pub const TL072: OpAmp = OpAmp {
        a_ol: 2e5,
        r_out: 100.0,
        // slew_rate: 13.0,
        // gbw: 3e6,
        // r_in: 1e12,
        // v_out: 0.0,
    };

    pub const NE5532: OpAmp = OpAmp {
        a_ol: 1e5,
        r_out: 70.0,
        // slew_rate: 9.0,
        // gbw: 10e6,
        // r_in: 0.0,
        // v_out: 0.0,
    };

    pub const OPA2134: OpAmp = OpAmp {
        a_ol: 1e6,
        r_out: 0.01,
        // slew_rate: 20.0,
        // gbw: 8e6,
        // r_in: 1e13,
        // v_out: 0.0,
    };

    // #[inline(always)]
    // pub fn v_out(&mut self, v_p: f64, v_n: f64, sample_rate: f64) -> f64 {
    //     let v_target = (v_p - v_n)
    //         .max(V_MIN + 0.5)
    //         .min(V_MAX - 0.5);

    //     if self.slew_rate > 0.0 {
    //         let max_change = self.slew_rate * 1e6 * sample_rate;
    //         let change = (v_target - self.v_out).clamp(-max_change, max_change);
    //         self.v_out += change
    //     } else {
    //         self.v_out = v_target
    //     }

    //     self.v_out
    // }

    // #[inline(always)]
    // pub fn calc(&self) -> State {
    //     let g_int = 1.0 / self.r_out;
    //     let gm = self.a_ol * g_int;
    //     let cc = gm / (2.0 * core::f64::consts::PI * self.gbw);

    //     State {
    //         gm,
    //         cc,
    //         g_int,
    //         g_out: self.r_out.recip(),
    //     }
    // }
}

const V_MIN: f64 = -12.0;
const V_MAX: f64 = 12.0;
const G_CLAMP: f64 = 0.007;

const K_KNEE: f64 = 0.5;
const LIMIT: f64 = 20.0;

#[inline(always)]
pub fn calc_i_g(v: f64) -> (f64, f64) {
    let v1 = (v - V_MAX) / K_KNEE;
    let v2 = (v - V_MIN) / K_KNEE;

    let hi_arg = softplus(v1);
    let lo_arg = softplus(-v2);

    let i_hi = K_KNEE * hi_arg;
    let i_lo = K_KNEE * lo_arg;
    let i = (i_hi - i_lo) * G_CLAMP;

    let g_hi = 1.0 / (1.0 + (-v1).exp());
    let g_lo = 1.0 / (1.0 + v2.exp());
    let g = (g_hi + g_lo) * G_CLAMP;

    (i, g)
}

#[inline(always)]
pub fn soft_clamp_i(v: f64, v_min: f64, v_max: f64, g_clamp: f64) -> f64 {
    let hi_arg = softplus((v - v_max) / K_KNEE);
    let lo_arg = softplus(-(v - v_min) / K_KNEE);
    let i_hi = K_KNEE * hi_arg;
    let i_lo = K_KNEE * lo_arg;
    (i_hi - i_lo) * g_clamp
}

#[inline(always)]
pub fn soft_clamp_g(v: f64, v_min: f64, v_max: f64, g_clamp: f64) -> f64 {
    let g_hi = 1.0 / (1.0 + (-(v - v_max) / K_KNEE).exp());
    let g_lo = 1.0 / (1.0 + ((v - v_min) / K_KNEE).exp());
    (g_hi + g_lo) * g_clamp
}

#[inline(always)]
pub fn softplus(x: f64) -> f64 {
    if x > LIMIT {
        x
    } else if x < -LIMIT {
        0.0
    } else {
        x.exp().ln_1p()
    }
}
