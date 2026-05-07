// ================================================================
// AllPass Filter
// ================================================================

#[derive(Default, Clone, Copy)]
pub struct AllPass {
    state: f64,
    coeff: f64,
}

impl AllPass {
    pub const fn new(coeff: f64) -> Self {
        Self { state: 0.0, coeff }
    }

    #[inline(always)]
    pub fn process(&mut self, input: f64) -> f64 {
        let out = input * self.coeff + self.state;
        self.state = input - out * self.coeff;
        out
    }
}

// ================================================================
// Decimator 2x
// ================================================================

#[derive(Clone, Copy)]
pub struct Decimator2x {
    ap0_0: AllPass,
    ap0_1: AllPass,
    ap1_0: AllPass,
    ap1_1: AllPass,
    prev_odd: f64, 
}

impl Decimator2x {
    pub const fn new() -> Self {
        Self {
            ap0_0: AllPass::new(0.07986642623635751),
            ap0_1: AllPass::new(0.5453536510211129),
            
            ap1_0: AllPass::new(0.28382934487410993),
            ap1_1: AllPass::new(0.8344118914802941),
            
            prev_odd: 0.0,
        }
    }

    #[inline(always)]
    pub fn process_pair(&mut self, even: f64, odd: f64) -> f64 {
        let mut y0 = self.ap0_0.process(even);
        y0 = self.ap0_1.process(y0);

        let mut y1 = self.ap1_0.process(self.prev_odd);
        y1 = self.ap1_1.process(y1);
        
        self.prev_odd = odd;

        0.5 * (y0 + y1)
    }
}

// ================================================================
// Oversampling mode
// ================================================================

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OversamplingMode {
    #[default]
    None = 1,
    X2 = 2,
    X4 = 4,
}

impl OversamplingMode {
    #[inline(always)]
    pub const fn factor(&self) -> f64 {
        match self {
            OversamplingMode::None => 1.0,
            OversamplingMode::X2 => 2.0,
            OversamplingMode::X4 => 4.0,
        }
    }
}

impl From<f32> for OversamplingMode {
    fn from(value: f32) -> Self {
        let value = value as u8;
        match value {
            0..=1 => Self::None,
            2..=3 => Self::X2,
            _ => Self::X4,
        }
    }
}

impl From<u8> for OversamplingMode {
    fn from(value: u8) -> Self {
        match value {
            0..=1 => Self::None,
            2..=3 => Self::X2,
            _ => Self::X4,
        }
    }
}

impl From<OversamplingMode> for f32 {
    fn from(value: OversamplingMode) -> Self {
        match value {
            OversamplingMode::None => 1.0,
            OversamplingMode::X2 => 2.0,
            OversamplingMode::X4 => 4.0,
        }
    }
}

impl core::fmt::Display for OversamplingMode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let txt = match self {
            OversamplingMode::None => "x1",
            OversamplingMode::X2 => "x2",
            OversamplingMode::X4 => "x4",
        };

        write!(f, "{txt}")
    }
}

// ================================================================
// Oversampler
// ================================================================

pub struct FixedOversampler {
    pub mode: OversamplingMode,
    stage1a: Decimator2x, 
    stage1b: Decimator2x,
    stage02: Decimator2x,
    prev_in: f64,
}

impl FixedOversampler {
    pub const fn new(mode: OversamplingMode) -> Self {
        Self {
            mode,
            stage1a: Decimator2x::new(),
            stage1b: Decimator2x::new(),
            stage02: Decimator2x::new(),
            prev_in: 0.0,
        }
    }

    pub fn set_mode(&mut self, mode: OversamplingMode) {
        self.mode = mode
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.mode);
    }

    pub fn process(&mut self, input: f64, mut f: impl FnMut(f64) -> f64) -> f64 {
        match self.mode {
            OversamplingMode::None => {
                f(input)
            }
            OversamplingMode::X2 => {
                let in_1 = (self.prev_in + input) * 0.5;
                let in_2 = input;
                self.prev_in = input;

                let out_1 = f(in_1);
                let out_2 = f(in_2);

                self.stage02.process_pair(out_1, out_2)
            }
            OversamplingMode::X4 => {
                let delta = (input - self.prev_in) * 0.25;
                let in_1 = self.prev_in + delta;
                let in_2 = self.prev_in + delta * 2.0;
                let in_3 = self.prev_in + delta * 3.0;
                let in_4 = input;
                self.prev_in = input;

                let out_1 = f(in_1);
                let out_2 = f(in_2);
                let out_3 = f(in_3);
                let out_4 = f(in_4);

                let mid_1 = self.stage1a.process_pair(out_1, out_2);
                let mid_2 = self.stage1b.process_pair(out_3, out_4);

                self.stage02.process_pair(mid_1, mid_2)
            }
        }
    }
}
