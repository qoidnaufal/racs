use std::sync::Arc;
use nih_plug::prelude::*;
use nih_plug_iced::*;
use nih_plug_iced::iced::*;

use mk2cp_lib::{
    coupling::{
        v1a_v1b_coupling::Stage1,
        v3b_v4a_coupling::Stage2,
        v2a_v2b_coupling::Stage3,
    },
    post_eq::PostEq,
};

const WIDTH: u32 = 700;
const HEIGHT: u32 = 300;

pub const DEFAULT_VOLUME1: f32 = 7.5;
pub const DEFAULT_TREBLE: f32 = 8.0;
pub const DEFAULT_BASS: f32 = 2.5;
pub const DEFAULT_MIDDLE: f32 = 3.3;
pub const DEFAULT_MASTER: f32 = 5.0;
pub const DEFAULT_LEAD_DRIVE: f32 = 5.0;
pub const DEFAULT_LEAD_MASTER: f32 = 5.0;

pub const DEFAULT_BASS_SHIFT: bool = false;
pub const DEFAULT_TREBLE_SHIFT: bool = true;
pub const DEFAULT_RHYTHM_BRIGHT: bool = false;
pub const DEFAULT_LEAD_BRIGHT: bool = true;
pub const DEFAULT_DEEP: bool = true;

pub const DEFAULT_LEAD: bool = true;
pub const DEFAULT_GRPAHICAL_EQ: bool = true;

use mk2cp_lib::post_eq::{
    DEFAULT_EQ80,
    DEFAULT_EQ240,
    DEFAULT_EQ750,
    DEFAULT_EQ2200,
    DEFAULT_EQ6600
};

#[derive(Params)]
pub struct Parameters {
    #[persist = "window-state"]
    pub window_state: Arc<WindowState>,
    #[id = "volume1"]
    pub volume1: FloatParam,
    #[id = "treble"]
    pub treble: FloatParam,
    #[id = "bass"]
    pub bass: FloatParam,
    #[id = "middle"]
    pub middle: FloatParam,
    #[id = "master"]
    pub master: FloatParam,
    #[id = "lead_drive"]
    pub lead_drive: FloatParam,
    #[id = "lead_master"]
    pub lead_master: FloatParam,

    #[id = "bass_shift"]
    pub bass_shift: BoolParam,
    #[id = "trebel_shift"]
    pub treble_shift: BoolParam,
    #[id = "rhythm_bright"]
    pub rhythm_bright: BoolParam,
    #[id = "lead_bright"]
    pub lead_bright: BoolParam,
    #[id = "deep"]
    pub deep: BoolParam,

    #[id = "lead"]
    pub lead: BoolParam,
    #[id = "graphical_eq"]
    pub grpahical_eq: BoolParam,

    #[id = "post_eq_80"]
    pub post_eq_80: FloatParam,
    #[id = "post_eq_240"]
    pub post_eq_240: FloatParam,
    #[id = "post_eq_750"]
    pub post_eq_750: FloatParam,
    #[id = "post_eq_2200"]
    pub post_eq_2200: FloatParam,
    #[id = "post_eq_6600"]
    pub post_eq_6600: FloatParam,
}

impl Default for Parameters {
    fn default() -> Self {
        Self {
            window_state: WindowState::from_logical_size(WIDTH, HEIGHT),
            volume1: FloatParam::new("Volume1", DEFAULT_VOLUME1, FloatRange::Linear { min: 0.0, max: 10.0 }).with_step_size(0.1),
            treble: FloatParam::new("Treble", DEFAULT_TREBLE, FloatRange::Linear { min: 0.0, max: 10.0 }).with_step_size(0.1),
            bass: FloatParam::new("Bass", DEFAULT_BASS, FloatRange::Linear { min: 0.0, max: 10.0 }).with_step_size(0.1),
            middle: FloatParam::new("Middle", DEFAULT_MIDDLE, FloatRange::Linear { min: 0.0, max: 10.0 }).with_step_size(0.1),
            master: FloatParam::new("Master", DEFAULT_MASTER, FloatRange::Linear { min: 0.0, max: 10.0 }).with_step_size(0.1),
            lead_drive: FloatParam::new("Lead Drive", DEFAULT_LEAD_DRIVE, FloatRange::Linear { min: 0.0, max: 10.0 }).with_step_size(0.1),
            lead_master: FloatParam::new("Lead Master", DEFAULT_LEAD_MASTER, FloatRange::Linear { min: 0.0, max: 10.0 }).with_step_size(0.1),
            bass_shift: BoolParam::new("Bass Shift", DEFAULT_BASS_SHIFT),
            treble_shift: BoolParam::new("Treble Shift", DEFAULT_TREBLE_SHIFT),
            rhythm_bright: BoolParam::new("Rhythm Bright", DEFAULT_RHYTHM_BRIGHT),
            lead_bright: BoolParam::new("Lead Bright", DEFAULT_LEAD_BRIGHT),
            deep: BoolParam::new("Deep", DEFAULT_DEEP),
            lead: BoolParam::new("Lead", DEFAULT_LEAD),
            grpahical_eq: BoolParam::new("Graphical Eq", DEFAULT_GRPAHICAL_EQ),
            post_eq_80: FloatParam::new("80hz", DEFAULT_EQ80 as f32, FloatRange::Linear { min: 0.0, max: 1.0 }).with_step_size(0.01),
            post_eq_240: FloatParam::new("240hz", DEFAULT_EQ240 as f32, FloatRange::Linear { min: 0.0, max: 1.0 }).with_step_size(0.01),
            post_eq_750: FloatParam::new("750hz", DEFAULT_EQ750 as f32, FloatRange::Linear { min: 0.0, max: 1.0 }).with_step_size(0.01),
            post_eq_2200: FloatParam::new("2200hz", DEFAULT_EQ2200 as f32, FloatRange::Linear { min: 0.0, max: 1.0 }).with_step_size(0.01),
            post_eq_6600: FloatParam::new("6600hz", DEFAULT_EQ6600 as f32, FloatRange::Linear { min: 0.0, max: 1.0 }).with_step_size(0.01),
        }
    }
}

pub struct Preamp {
    pub stage1: Stage1,
    pub stage2: Stage2,
    pub stage3: Stage3,
    pub post_eq: PostEq,
}

impl Preamp {
    pub fn new(sample_rate: f64) -> Self {
        Self {
            stage1: Stage1::with_sample_rate(sample_rate),
            stage2: Stage2::with_sample_rate(sample_rate),
            stage3: Stage3::with_sample_rate(sample_rate),
            post_eq: PostEq::with_sample_rate(sample_rate),
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.stage1.set_sample_rate(sample_rate, 1.0);
        self.stage2.set_sample_rate(sample_rate, 1.0);
        self.stage3.set_sample_rate(sample_rate, 1.0);
        self.post_eq.set_sample_rate(sample_rate, 1.0);
    }

    pub fn process(&mut self, input: f64) -> f64 {
        let out1 = self.stage1.process(input);
        let out2 = self.stage2.process(out1);
        let out3 = self.stage3.process(out2);
        self.post_eq.process(out3)
    }
}

pub struct Mocca {
    pub preamp: Option<Preamp>,
    pub params: Arc<Parameters>,
    pub notifier: PollSubNotifier,
    pub in_buf: Vec<f32>,
    pub out_buf: Vec<f32>,
}

impl Default for Mocca {
    fn default() -> Self {
        Self {
            preamp: None,
            params: Arc::new(Parameters::default()),
            notifier: PollSubNotifier::new(),
            in_buf: vec![],
            out_buf: vec![]
        }
    }
}

impl Mocca {
    pub fn set_buffer_size(&mut self, size: usize) {
        self.in_buf.resize(size, 0.0);
        self.out_buf.resize(size, 0.0);
    }

    pub fn process_buffered(&mut self, input: &[f32], output: &mut [f32]) {
        if let Some(preamp) = self.preamp.as_mut() {
            input.iter().zip(output).for_each(|(i, o)| {
                *o = preamp.process(*i as f64) as f32;
            });
        }
        // let input = self.in_buf.as_ptr();
        // let output = self.out_buf.as_mut_ptr();

        // unsafe {
        //     for i in 0..num_samples {
        //         *output.add(i) = self.process(*input.add(i) as f64) as f32;
        //     }
        // }
    }
}

impl Plugin for Mocca {
    const NAME: &'static str = "mocca";

    const VENDOR: &'static str = "amico";

    const URL: &'static str = "https://github.com/qoidnaufal";

    const EMAIL: &'static str = "qoidnaufal@gmail.com";

    const VERSION: &'static str = "1.0.0";

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            aux_input_ports: &[],
            aux_output_ports: &[],
            names: PortNames::const_default(),
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            aux_input_ports: &[],
            aux_output_ports: &[],
            names: PortNames::const_default(),
        }
    ];

    type SysExMessage = ();

    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        todo!()
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        let sample_rate = buffer_config.sample_rate;
        let buffer_size = buffer_config.max_buffer_size;

        self.preamp = Some(Preamp::new(sample_rate as f64));
        self.set_buffer_size(buffer_size as usize);

        true
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let num_samples = buffer.samples();
        let input_buf = &mut self.in_buf[..num_samples];
        let out_buf = &mut self.out_buf[..num_samples];

        {
            let channel_slice = buffer.as_slice_immutable();
            if !channel_slice.is_empty() {
                let scale = 1.0 / channel_slice.len() as f32;
            }
        }

        ProcessStatus::Normal
    }
}
