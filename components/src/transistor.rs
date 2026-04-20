#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Transistor {
    PNP,
    NPN,
}

pub struct TransistorState {
    pub ib: f64,
    pub ic: f64,
    pub g_m: f64,
    pub g_pi: f64,
    pub g_o: f64,
}

pub struct Params {}

const PNP: Params = Params {};
const NPN: Params = Params {};

impl Transistor {
    pub fn calc(self, vbe: f64, vce: f64) -> TransistorState {
        match self {
            Self::PNP => PNP.calc_pnp(vbe, vce),
            Self::NPN => NPN.calc_npn(vbe, vce),
        }
    }
}

impl Params {
    fn calc_pnp(&self, _vbe: f64, _vce: f64) -> TransistorState {
        todo!()
    }

    fn calc_npn(&self, _vbe: f64, _vce: f64) -> TransistorState {
        todo!()
    }
}
