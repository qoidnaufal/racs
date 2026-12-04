pub mod circuit;
pub mod components;
pub mod state;
pub mod state2;
pub mod solver;
pub mod macros;

pub mod stats;

pub trait VoltageRecorder: Clone + Copy {
    fn new() -> Self;
    fn variable_counts() -> usize;
    fn record(&mut self, x: &[f64], idx: usize);
    fn fmt_width(&self, widths: &mut [usize]);

    fn fmt_space(&self, val: f64) -> usize {
        let val = format!("{val:.2e}");
        // let s = val.starts_with('-') as usize;
        let digits = val.len();
        // let s = val.is_sign_negative() as usize;
        // let vabs = val.abs() as usize;
        // let digits = if vabs != 0 { vabs.ilog10() } else { 0 };
        // digits as usize + s
        digits
    }

    fn fmt_string(
        &self,
        min: f64,
        max: f64,
        width: usize,
        prefix: impl core::fmt::Display,
        suffix: impl core::fmt::Display,
    ) -> String {
        let min_space = self.fmt_space(min);
        let max_space = self.fmt_space(max);
        let min_width = width.saturating_sub(min_space);
        let max_width = width.saturating_sub(max_space);
        format!("\x1B[1;32m[{prefix}_{suffix}]\x1B[0m min: {:min_width$}\x1B[1;34m{min:.2e}\x1B[0m, max: {:max_width$}\x1B[1;34m{max:.2e}\x1B[0m", "", "")
    }

    fn write(&self, f: &mut core::fmt::Formatter<'_>, width: &[usize], idx: usize) -> core::fmt::Result;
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
        writeln!(f, "\x1B[1;33m{}\x1B[0m {{", self.name)?;
        let mut widths = vec![0usize; T::variable_counts()];
        for i in 0..N {
            self.inner[i].fmt_width(&mut widths);
        }
        for i in 0..N {
            write!(f, "{:>4}", "")?;
            self.inner[i].write(f, &widths, i)?;
            writeln!(f, "")?;
        }
        write!(f, "}}")
    }
}
