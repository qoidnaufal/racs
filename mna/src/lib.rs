pub mod circuit;
pub mod components;
pub mod state;
pub mod state2;
pub mod solver;
pub mod macros;

pub mod stats;

pub trait VoltageRecorder: Clone + Copy {
    fn new() -> Self;
    fn record(&mut self, x: &[f64], idx: usize);
    fn write(&self, f: &mut core::fmt::Formatter<'_>, idx: usize) -> core::fmt::Result;
}

pub struct DeviceVoltages<const N: usize, T: VoltageRecorder> {
    name: &'static str,
    inner: [T; N]
}

impl<const N: usize, T: VoltageRecorder> DeviceVoltages<N, T> {
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            inner: [T::new(); N]
        }
    }

    pub fn record(&mut self, x: &[f64]) {
        self.inner
            .iter_mut()
            .enumerate()
            .for_each(|(idx, recorder)| recorder.record(x, idx));
    }
}

impl<const N: usize, T: VoltageRecorder> core::fmt::Debug for DeviceVoltages<N, T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{} {{", self.name)?;
        for i in 0..N {
            write!(f, "    ")?;
            self.inner[i].write(f, i)?;
            writeln!(f, "")?;
        }
        write!(f, "}}")
    }
}
