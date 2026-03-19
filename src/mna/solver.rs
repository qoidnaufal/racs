use crate::matrix::*;
use crate::vector::VecF64;
use crate::{vecf64, mat};

pub const GND: usize = usize::MAX;

#[derive(Clone, Copy)]
pub enum StampMode {
    AB,
    B,
}

#[cfg(feature = "stats")]
pub struct Stats {
    pub m_samples: usize,
    pub converged: usize,
    pub diverged: usize,
    pub failed: usize,
}

pub struct MnaSolver<const NS: usize, const VS: usize, const M: usize, const LEN: usize> {
    pub a: Matrix<M, LEN>,
    pub x: VecF64<M>,
    pub b: VecF64<M>,
    pub a_linear: Matrix<M, LEN>,
    pub b_linear: VecF64<M>,
    pub is_dirty: bool,
    pub lu: LUMatrix<M, LEN>,
    pub sample_rate: f64,

    // --- debug stats ---
    #[cfg(feature = "stats")]
    pub stats: Stats
    // pub m_samples: usize,
    // pub converged: usize,
    // pub diverged: usize,
    // pub failed: usize,
}

impl<const NS: usize, const VS: usize, const M: usize, const LEN: usize>
Default for MnaSolver<NS, VS, M, LEN> {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl<const NS: usize, const VS: usize, const M: usize, const LEN: usize>
MnaSolver<NS, VS, M, LEN> {
    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        self.is_dirty = true;
    }

    #[inline(always)]
    pub fn stamp_resistor_linear(&mut self, n1: usize, n2: usize, r: f64) {
        let conductance = r.recip();
        if n1 != GND { self.a_linear[n1][n1] += conductance }
        if n2 != GND { self.a_linear[n2][n2] += conductance }
        if n1 != GND && n2 != GND {
            self.a_linear[n1][n2] -= conductance;
            self.a_linear[n2][n1] -= conductance;
        }
    }

    #[inline(always)]
    pub fn stamp_capacitor_a(&mut self, n1: usize, n2: usize, capacitance: f64) {
        let gc = 2.0 * self.sample_rate * capacitance;
        if n1 != GND { self.a_linear[n1][n1] += gc }
        if n2 != GND { self.a_linear[n2][n2] += gc }
        if n1 != GND && n2 != GND {
            self.a_linear[n1][n2] -= gc;
            self.a_linear[n2][n1] -= gc;
        }
    }

    #[inline(always)]
    pub fn stamp_capacitor_b(&mut self, n1: usize, n2: usize, z_state: f64) {
        // The z_state *is* the history current source I_eq.
        // Current flows from n2 to n1.
        if n1 != GND { self.b[n1] += z_state }
        if n2 != GND { self.b[n2] -= z_state }
    }

    // Updates the capacitor's history state 'z' for the next time step.
    #[inline(always)]
    pub fn update_capacitor_state(
        &mut self,
        v_n1: f64,
        v_n2: f64,
        capacitance: f64,
        z_state: &mut f64,
    ) {
        let gc = 2.0 * self.sample_rate * capacitance;
        let vc = v_n1 - v_n2; // Current voltage across the capacitor
        *z_state = 2.0 * gc * vc - *z_state;
    }

    #[inline(always)]
    pub fn stamp_voltage_source_a(&mut self, n_p: usize, n_n: usize, v_idx: usize) {
        let idx = NS + v_idx;
        if n_p != GND {
            self.a_linear[n_p][idx] += 1.0;
            self.a_linear[idx][n_p] += 1.0;
        }
        if n_n != GND {
            self.a_linear[n_n][idx] -= 1.0;
            self.a_linear[idx][n_n] -= 1.0;
        }
    }

    #[inline(always)]
    pub fn stamp_voltage_source_b(&mut self, v_idx: usize, voltage: f64) {
        // Use '=' instead of '+=' as it's the only source here
        self.b[NS + v_idx] = voltage;
    }

    #[inline(always)]
    pub fn stamp_conductance(&mut self, n1: usize, n2: usize, g: f64) {
        if n1 != GND { self.a[n1][n1] += g }
        if n2 != GND { self.a[n2][n2] += g }
        if n1 != GND && n2 != GND {
            self.a[n1][n2] -= g;
            self.a[n2][n1] -= g;
        }
    }

    #[inline(always)]
    pub fn stamp_current_source(&mut self, n1: usize, n2: usize, i: f64) {
        if n1 != GND { self.b[n1] -= i };
        if n2 != GND { self.b[n2] += i };
    }
}

impl<const NS: usize, const VS: usize, const M: usize, const LEN: usize>
MnaSolver<NS, VS, M, LEN> {
    pub const DEFAULT: Self = Self {
        a: mat!(),
        x: vecf64!(),
        b: vecf64!(),
        a_linear: mat!(),
        b_linear: vecf64!(),
        is_dirty: true,
        lu: LUMatrix::INIT,
        sample_rate: 48e3,

        #[cfg(feature = "stats")]
        stats: Stats {
            m_samples: 0,
            converged: 0,
            diverged: 0,
            failed: 0,
        }
    };

    #[cfg(feature = "stats")]
    #[inline(always)]
    pub fn reset_stats(&mut self) {
        self.stats.m_samples = 0;
        self.stats.converged = 0;
        self.stats.diverged = 0;
        self.stats.failed = 0;
    }

    #[cfg(feature = "stats")]
    #[inline(always)]
    pub fn add_samples(&mut self) {
        self.stats.m_samples += 1
    }

    #[cfg(feature = "stats")]
    #[inline(always)]
    pub fn converged(&mut self) {
        self.stats.converged += 1;
    }

    #[cfg(feature = "stats")]
    #[inline(always)]
    pub fn diverged(&mut self) {
        self.stats.diverged += 1;
    }

    #[cfg(feature = "stats")]
    #[inline(always)]
    pub fn failed(&mut self) {
        self.stats.failed += 1;
    }

    #[cfg(feature = "stats")]
    #[inline(always)]
    pub fn print_stats(&self, name: &str) {
        println!("--- Stats of {name} ---");
        println!(" > converged : {} => {:.2} %", self.stats.converged, 100.0 * self.stats.converged as f64 / self.stats.m_samples as f64);
        println!(" > diverged  : {} => {:.2} %", self.stats.diverged, 100.0 * self.stats.diverged as f64 / self.stats.m_samples as f64);
        println!(" > failed    : {} => {:.2} %", self.stats.failed, 100.0 * self.stats.failed as f64 / self.stats.m_samples as f64);
        println!();
    }
}
