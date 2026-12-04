#[derive(Default)]
pub struct Envelope {
    pub attack: f64,
    pub decay: f64,
    pub sustain: f64,
    pub release: f64,
}

#[derive(Clone, Copy, PartialEq)]
pub enum State {
    Attack(f64),
    Decay(f64),
    Sustain,
    Release(f64),
    Stop,
}

pub struct ADSR {
    pub envelope: Envelope,
    pub state: State,
    sample_rate: f64,
}

impl ADSR {
    pub fn new(sample_rate: f64) -> Self {
        Self {
            envelope: Envelope::default(),
            state: State::Attack(0.0),
            sample_rate,
        }
    }

    pub fn update_sample_rate(&mut self, new_sample_rate: f64) {
        self.sample_rate = new_sample_rate;
    }

    pub fn process(&mut self) -> f64 {
        match self.state {
            State::Attack(sample) => {
                let a = self.envelope.attack * self.sample_rate;
                self.state = if sample >= a {
                    State::Decay(0.0)
                } else {
                    State::Attack(sample + 1.0)
                };
                sample / a
            },
            State::Decay(sample) => {
                let d = self.envelope.decay * self.sample_rate;
                self.state = if sample >= d {
                    State::Sustain
                } else {
                    State::Decay(sample + 1.0)
                };
                1.0 - (1.0 - self.envelope.sustain) * (sample / d)
            },
            State::Sustain => self.envelope.sustain,
            State::Release(sample) => {
                let r = self.envelope.release * self.sample_rate;
                self.state = if sample >= r {
                    State::Stop
                } else {
                    State::Release(sample + 1.0)
                };
                self.envelope.sustain * (1.0 - sample / r)
            },
            State::Stop => 0.0,
        }
    }
}
