use math::Sample;

// ================================================================
// AllPass Filter
// ================================================================

#[derive(Default, Clone, Copy)]
pub struct AllPass {
    state: Sample,
    coeff: Sample,
}

impl AllPass {
    pub const fn new(coeff: Sample) -> Self {
        Self { state: 0.0, coeff }
    }

    #[inline(always)]
    pub fn process(&mut self, input: Sample) -> Sample {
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
    prev_odd: Sample, 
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
    pub fn process_pair(&mut self, even: Sample, odd: Sample) -> Sample {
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

#[derive(Debug, Clone, Copy, Default)]
pub enum OversamplingMode {
    #[default]
    None,
    X2,
    X4,
}

impl OversamplingMode {
    #[inline(always)]
    pub fn factor_u(&self) -> usize {
        match self {
            OversamplingMode::None => 1,
            OversamplingMode::X2 => 2,
            OversamplingMode::X4 => 4,
        }
    }

    #[inline(always)]
    pub fn factor_f(&self) -> Sample {
        match self {
            OversamplingMode::None => 1.0,
            OversamplingMode::X2 => 2.0,
            OversamplingMode::X4 => 4.0,
        }
    }
}

// ================================================================
// Oversampler
// ================================================================

pub struct FixedOversampler {
    pub mode: OversamplingMode,
    stage1_a: Decimator2x, 
    stage1_b: Decimator2x,
    stage2: Decimator2x,
    prev_in: Sample,
}

impl FixedOversampler {
    pub const fn new(mode: OversamplingMode) -> Self {
        Self {
            mode,
            stage1_a: Decimator2x::new(),
            stage1_b: Decimator2x::new(),
            stage2:   Decimator2x::new(),
            prev_in: 0.0,
        }
    }

    pub fn set_mode(&mut self, mode: OversamplingMode) {
        self.mode = mode
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.mode);
    }

    pub fn process(&mut self, input: Sample, mut f: impl FnMut(Sample) -> Sample) -> Sample {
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

                self.stage2.process_pair(out_1, out_2)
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

                let mid_1 = self.stage1_a.process_pair(out_1, out_2);
                let mid_2 = self.stage1_b.process_pair(out_3, out_4);

                self.stage2.process_pair(mid_1, mid_2)
            }
        }
    }
}
