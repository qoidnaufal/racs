pub mod preamp;
pub mod preamp2;

mod consts {
    pub(crate) const VA: f64 = 339.0;
    pub(crate) const VB: f64 = 347.0;
    pub(crate) const VC: f64 = 366.0;

    pub(crate) const GAIN: f64 = 500e3;
    pub(crate) const TREBLE: f64 = 250e3;
    pub(crate) const BASS: f64 = 1e6;
    pub(crate) const MID: f64 = 25e3;
    pub(crate) const MASTER: f64 = 1e6;
}

pub trait PreampTrait: mna::state2::MnaCircuit {
    fn set_gain1(&mut self, scale: f64);
    fn set_gain2(&mut self, scale: f64);
    fn set_bass(&mut self, scale: f64);
    fn set_mid(&mut self, scale: f64);
    fn set_treble(&mut self, scale: f64);
    fn set_master1(&mut self, scale: f64);
    fn set_master2(&mut self, scale: f64);
    fn set_presence(&mut self, scale: f64);
    fn toggle_od(&mut self, active: bool);
    fn toggle_crunch(&mut self, active: bool);
    fn toggle_bright(&mut self, active: bool);
}

impl PreampTrait for preamp::Preamp {
    fn set_gain1(&mut self, scale: f64) {
        self.gain1.update(consts::GAIN, scale);
    }

    fn set_gain2(&mut self, scale: f64) {
        self.gain2.update(consts::GAIN, scale);
    }

    fn set_bass(&mut self, scale: f64) {
        self.bass.update(consts::BASS, scale);
    }

    fn set_mid(&mut self, scale: f64) {
        self.mid.update(consts::MID, scale);
    }

    fn set_treble(&mut self, scale: f64) {
        self.treble.update(consts::TREBLE, scale);
    }

    fn set_master1(&mut self, scale: f64) {
        self.master1.update(consts::MASTER, scale);
    }

    fn set_master2(&mut self, scale: f64) {
        self.master2.update(consts::MASTER, scale);
    }

    fn set_presence(&mut self, scale: f64) {
        let _ = scale;
    }

    fn toggle_od(&mut self, active: bool) {
        self.od = active;
    }

    fn toggle_crunch(&mut self, active: bool) {
        self.crunch = active;
    }

    fn toggle_bright(&mut self, active: bool) {
        self.bright = active;
    }
}

impl PreampTrait for preamp2::Preamp {
    fn set_gain1(&mut self, scale: f64) {
        self.gain1.update(consts::GAIN, scale);
    }

    fn set_gain2(&mut self, scale: f64) {
        self.gain2.update(consts::GAIN, scale);
    }

    fn set_bass(&mut self, scale: f64) {
        self.bass.update(consts::BASS, scale);
    }

    fn set_mid(&mut self, scale: f64) {
        self.mid.update(consts::MID, scale);
    }

    fn set_treble(&mut self, scale: f64) {
        self.treble.update(consts::TREBLE, scale);
    }

    fn set_master1(&mut self, scale: f64) {
        self.master1.update(consts::MASTER, scale);
    }

    fn set_master2(&mut self, scale: f64) {
        self.master2.update(consts::MASTER, scale);
    }

    fn set_presence(&mut self, scale: f64) {
        let _ = scale;
    }

    fn toggle_od(&mut self, active: bool) {
        self.od = active;
    }

    fn toggle_crunch(&mut self, active: bool) {
        self.crunch = active;
    }

    fn toggle_bright(&mut self, active: bool) {
        self.bright = active;
    }
}
