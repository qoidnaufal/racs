use mna::components::filter::Envelope;
use mna::components::filter::HiPass;

pub struct PowerAmp {
    sag: f64,
    envelope: Envelope,
    dc_blocker: HiPass,
}

impl PowerAmp {
    /// sag: 0-1
    /// cut_off: freq to cut-off
    pub fn new(sag: f64, cut_off: f64, sample_rate: f64) -> Self {
        let sag = sag.clamp(0.0, 1.0);
        Self {
            sag,
            envelope: Envelope::from_ms(15.0, 150.0, sample_rate),
            dc_blocker: HiPass::new(cut_off, sample_rate),
        }
    }

    pub fn process(&mut self, input: f64) -> f64 {
        // input * gain.mul_add(3.0, 1.0);
        let input = input * 4.0;
        let input_sq = input * input;
        let filter_output = self.envelope.process(input);

        if filter_output.abs() < 1e-20 {
            self.envelope.reset();
        }

        let ceiling = (self.sag * filter_output)
            .mul_add(-0.5, 1.0)
            .max(0.1);

        let x = input * input_sq / 0.1f64.mul_add(0.1, input_sq);
        let clipped = (x / ceiling).tanh() * ceiling;
        self.dc_blocker.process(clipped)
    }
}
