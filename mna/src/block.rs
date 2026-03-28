use math::vector::VecF;

use crate::state::{MnaState, StampMode};

pub trait Block<const NS: usize, const VS: usize, const M: usize, const LEN: usize> {
    const IS_LINEAR: bool = false;
    const INIT: Self;

    /// stamp only the linear components (eg: resistor, capacitor)
    fn stamp_linear(&self, mna: &mut MnaState<NS, VS, M, LEN>);

    /// stamp the cap-z-state & parasitic capacitance (always change)
    fn stamp_dynamic(&self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64);

    /// stamp the non-linear components (eg: triodes)
    fn stamp_non_linear(&self, x: &VecF<M>, mna: &mut MnaState<NS, VS, M, LEN>, mode: StampMode);

    /// solve using Newton-Raphson method, and update the cap-z-state
    fn process(&mut self, mna: &mut MnaState<NS, VS, M, LEN>, v_in: f64) -> f64;
}

#[macro_export]
macro_rules! sub_circuit {
    ($name:ident, $inner:ident, $ns:literal, $vs:literal) => {
        pub type $name = ToneStack<$inner, $ns, $vs, { $ns + $vs }, { ($ns + $vs) * ($ns + $vs) }>;
    };
}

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

#[derive(Debug, Clone, Copy, Default)]
pub enum OversamplingMode {
    #[default]
    None,
    X2,
    X4,
}

impl OversamplingMode {
    #[inline(always)]
    pub fn factor(&self) -> usize {
        match self {
            OversamplingMode::None => 1,
            OversamplingMode::X2 => 2,
            OversamplingMode::X4 => 4,
        }
    }
}

pub struct FixedOversampler {
    pub mode: OversamplingMode,
    stage1_a: Decimator2x, 
    stage1_b: Decimator2x,
    stage2:   Decimator2x,
}

impl FixedOversampler {
    pub const fn new(mode: OversamplingMode) -> Self {
        Self {
            mode,
            stage1_a: Decimator2x::new(),
            stage1_b: Decimator2x::new(),
            stage2:   Decimator2x::new(),
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.mode);
    }
}

pub struct ToneStack<T, const NS: usize, const VS: usize, const M: usize, const LEN: usize> {
    pub block: T,
    pub mna: MnaState<NS, VS, M, LEN>,
    sample_rate: f64,
    pub oversampler: FixedOversampler,
    pub prev_in: f64,
}

impl<T, const NS: usize, const VS: usize, const M: usize, const LEN: usize>
ToneStack<T, NS, VS, M, LEN>
where
    T: Block<NS, VS, M, LEN>
{
    pub const fn new() -> Self {
        Self {
            prev_in: 0.0,
            block: T::INIT,
            mna: MnaState::DEFAULT,
            sample_rate: 48e3,
            oversampler: FixedOversampler::new(OversamplingMode::X2)
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        let factor = match self.oversampler.mode {
            OversamplingMode::None => 1.0,
            OversamplingMode::X2   => 2.0,
            OversamplingMode::X4   => 4.0,
        };
        self.mna.set_sample_rate(sample_rate * factor);
    }

    pub fn set_oversampling(&mut self, mode: OversamplingMode, sample_rate: f64) {
        self.sample_rate = sample_rate;
        self.oversampler.mode = mode;
        self.oversampler.reset();
        
        let factor = match mode {
            OversamplingMode::None => 1.0,
            OversamplingMode::X2   => 2.0,
            OversamplingMode::X4   => 4.0,
        };
        self.mna.set_sample_rate(sample_rate * factor);
    }

    #[inline(always)]
    pub fn set_dirty(&mut self) {
        self.mna.is_dirty = true;
    }

    #[inline(always)]
    pub fn process(&mut self, input: f64) -> f64 {
        match self.oversampler.mode {
            OversamplingMode::None => {
                self.block.process(&mut self.mna, input)
            }
            OversamplingMode::X2 => {
                let in_1 = (self.prev_in + input) * 0.5;
                let in_2 = input;
                self.prev_in = input;

                let out_1 = self.block.process(&mut self.mna, in_1);
                let out_2 = self.block.process(&mut self.mna, in_2);

                self.oversampler.stage2.process_pair(out_1, out_2)
            }
            OversamplingMode::X4 => {
                let delta = (input - self.prev_in) * 0.25;
                let in_1 = self.prev_in + delta;
                let in_2 = self.prev_in + delta * 2.0;
                let in_3 = self.prev_in + delta * 3.0;
                let in_4 = input;
                self.prev_in = input;

                let out_1 = self.block.process(&mut self.mna, in_1);
                let out_2 = self.block.process(&mut self.mna, in_2);
                let out_3 = self.block.process(&mut self.mna, in_3);
                let out_4 = self.block.process(&mut self.mna, in_4);

                let mid_1 = self.oversampler.stage1_a.process_pair(out_1, out_2);
                let mid_2 = self.oversampler.stage1_b.process_pair(out_3, out_4);

                self.oversampler.stage2.process_pair(mid_1, mid_2)
            }
        }
    }
}

// pub struct ToneStack<T, const NS: usize, const VS: usize, const M: usize, const LEN: usize> {
//     pub prev: f64,
//     pub block: T,
//     pub mna: MnaState<NS, VS, M, LEN>
// }

// impl<T, const NS: usize, const VS: usize, const M: usize, const LEN: usize>
// ToneStack<T, NS, VS, M, LEN>
// where
//     T: Block<NS, VS, M, LEN>
// {
//     pub const fn new() -> Self {
//         Self {
//             prev: 0.0,
//             block: T::INIT,
//             mna: MnaState::DEFAULT,
//         }
//     }

//     pub fn set_sample_rate(&mut self, sample_rate: f64) {
//         self.mna.set_sample_rate(sample_rate);
//     }

//     #[inline(always)]
//     pub fn set_dirty(&mut self) {
//         self.mna.is_dirty = true;
//     }

//     #[inline(always)]
//     pub fn process(&mut self, input: f64, oversampling: usize) -> f64 {
//         if oversampling > 1 {
//             let mut acc = 0.0;
//             for i in 0..oversampling {
//                 let alpha = i as f64 / 2.0;
//                 let sub_sample_in = self.prev + alpha * (input  - self.prev);
//                 let sub_sample_out = self.block.process(&mut self.mna, sub_sample_in);
//                 acc += sub_sample_out;
//             }
//             self.prev = input;
//             acc / oversampling as f64
//         } else {
//             self.block.process(&mut self.mna, input)
//         }
//     }
// }
