use crate::unit::*;
use crate::matrix::*;
use crate::vector::{VecF64, VecU32};
use crate::{vecf64, mat, GND};

pub enum StampMode {
    AB,
    B,
}

/// N: Node count
/// M: Matrix size = Node Count + Voltage Source
/// P: Padding
pub struct MNA<const N: usize, const M: usize, const P: usize> {
    /// State
    pub a: PaddedMatrix<M, P>,

    /// Solution vector (node volatages, vsrc currents, etc)
    pub x: VecF64<M>,

    /// Sources vector
    pub b: VecF64<M>,

    /// A matrix containing only the contributions from linear components (R & C conductance)
    pub a_linear: PaddedMatrix<M, P>,
    pub b_linear: VecF64<M>,
    pub is_dirty: bool,

    /// LU factorization state
    pub a_lu: PaddedMatrix<M, P>,
    pub pivot: VecU32<M>,

    pub sample_rate: f64,
}

impl<const N: usize, const M: usize, const P: usize> Default for MNA<N, M, P> {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl<const N: usize, const M: usize, const P: usize> MNA<N, M, P> {
    pub fn prepare(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        self.x = vecf64!();
        self.is_dirty = true;
    }

    pub fn stamp_resistor(&mut self, n1: usize, n2: usize, r: Resistance) {
        let conductance = r.conductance_value();
        if n1 != GND { self.a[n1][n1] += conductance }
        if n2 != GND { self.a[n2][n2] += conductance }
        if n1 != GND && n2 != GND {
            self.a[n1][n2] -= conductance;
            self.a[n2][n1] -= conductance;
        }
    }

    pub fn stamp_resistor_linear(&mut self, n1: usize, n2: usize, r: Resistance) {
        let conductance = r.conductance_value();
        if n1 != GND { self.a_linear[n1][n1] += conductance }
        if n2 != GND { self.a_linear[n2][n2] += conductance }
        if n1 != GND && n2 != GND {
            self.a_linear[n1][n2] -= conductance;
            self.a_linear[n2][n1] -= conductance;
        }
    }

    // Stamps the capacitor's conductance and its history-dependent current source.
    pub fn stamp_capacitor(&mut self, n1: usize, n2: usize, capacitance: Capacitance, z_state: f64) {
        let gc = 2.0 * self.sample_rate * capacitance.0;

        // Stamp the conductance Gc = 2C/T
        if n1 != GND { self.a[n1][n1] += gc };
        if n2 != GND { self.a[n2][n2] += gc };
        if n1 != GND && n2 != GND {
            self.a[n1][n2] -= gc;
            self.a[n2][n1] -= gc;
        }

        // Stamp the history current source I_eq = z_state
        // Note the direction: current flows from n2 to n1
        if n1 != GND { self.b[n1] += z_state };
        if n2 != GND { self.b[n2] -= z_state };
    }

    pub fn stamp_capacitor_a(&mut self, n1: usize, n2: usize, capacitance: Capacitance) {
        let gc = 2.0 * self.sample_rate * capacitance.0;
        if n1 != GND { self.a_linear[n1][n1] += gc }
        if n2 != GND { self.a_linear[n2][n2] += gc }
        if n1 != GND && n2 != GND {
            self.a_linear[n1][n2] -= gc;
            self.a_linear[n2][n1] -= gc;
        }
    }

    pub fn stamp_capacitor_b(&mut self, n1: usize, n2: usize, z_state: Capacitance) {
        // The z_state *is* the history current source I_eq.
        // Current flows from n2 to n1.
        if n1 != GND { self.b[n1] += z_state.0 }
        if n2 != GND { self.b[n2] -= z_state.0 }
    }

    // Updates the capacitor's history state 'z' for the next time step.
    pub fn update_capacitor_state(
        &mut self,
        v_n1: f64,
        v_n2: f64,
        capacitance: Capacitance,
        z_state: &mut f64,
    ) {
        let gc = 2.0 * self.sample_rate * capacitance.0;
        let vc = v_n1 - v_n2; // Current voltage across the capacitor
        *z_state = 2.0 * gc * vc - *z_state;
    }

    pub fn stamp_voltage_source_a(&mut self, n_p: usize, n_n: usize, v_idx: usize) {
        let idx = N + v_idx;
        if n_p != GND {
            self.a_linear[n_p][idx] += 1.0;
            self.a_linear[idx][n_p] += 1.0;
        }
        if n_n != GND {
            self.a_linear[n_n][idx] -= 1.0;
            self.a_linear[idx][n_n] -= 1.0;
        }
    }

    pub fn stamp_voltage_source_b(&mut self, v_idx: usize, voltage: Voltage) {
        // Use '=' instead of '+=' as it's the only source here
        self.b[N + v_idx] = voltage.0;
    }

    pub fn stamp_current_source(&mut self, n1: usize, n2: usize, i: Current) {
        if n1 != GND { self.b[n1] -= i.0 };
        if n2 != GND { self.b[n2] += i.0 };
    }

    pub fn stamp_conductance(&mut self, n1: usize, n2: usize, g: Conductance) {
        if n1 != GND { self.a[n1][n1] += g.0 }
        if n2 != GND { self.a[n2][n2] += g.0 }
        if n1 != GND && n2 != GND {
            self.a[n1][n2] -= g.0;
            self.a[n2][n1] -= g.0;
        }
    }
}

impl<const N: usize, const M: usize, const P: usize> MNA<N, M, P> {
    pub const DEFAULT: Self = Self {
        a: mat!(),
        x: vecf64!(),
        b: vecf64!(),
        a_linear: mat!(),
        b_linear: vecf64!(),
        is_dirty: true,
        a_lu: mat!(),
        pivot: crate::vecu32!(),
        sample_rate: 48e3,
    };

    pub fn lu_decompose(&mut self) -> bool {
        self.a_lu = self.a;

        (0..M).for_each(|i| self.pivot[i] = i as u32);

        for i in 0..M {
            let mut max_val = 0.0;
            let mut max_row = i;

            for k in i..M {
                let tmp = self.a_lu[k][i].abs();
                if tmp > max_val {
                    max_val = tmp;
                    max_row = k;
                }
            }

            if max_val < 1e-12 { return false }

            if i != max_row {
                self.a_lu.data.swap(i, max_row);
                self.pivot.data.swap(i, max_row);
            }

            let diag_recip = self.a_lu[i][i].recip();

            for j in i + 1..M {
                let multiplier = self.a_lu[j][i] * diag_recip;
                self.a_lu[j][i] = multiplier;

                for k in i + 1..N {
                    self.a_lu[j][k] -= multiplier * self.a_lu[i][k];
                }
            }
        }

        true
    }

    pub fn lu_solve_residual(&self, rhs: &VecF64<M>, result: &mut VecF64<M>) {
        let mut tmp: VecF64<M> = vecf64!();
        for i in 0..M { tmp[i] = rhs[self.pivot[i] as usize] }
        for i in 0..M {
            let mut sum = tmp[i];
            for j in 0..i { sum -= self.a_lu[i][j] * result[j] }
            result[i] = sum;
        }
        for i in 0..M {
            let idx = M - 1 - i;
            let mut sum = result[idx];
            for j in idx + 1..M { sum -= self.a_lu[idx][j] * result[j] }
            result[idx] = sum / self.a_lu[i][i];
        }
    }
}

// pub struct MNA<const N: usize, const M: usize, const P: usize> {
//     pub a: PaddedMatrix<M, P>,
//     pub x: VecF64<M>,
//     pub b: VecF64<M>,
//     pub a_linear: PaddedMatrix<M, P>,
//     pub b_linear: VecF64<M>,
//     pub is_dirty: bool,
//     pub lu: Option<PaddedLU<M, P>>,
//     pub sample_rate: f64,
// }

// impl<const N: usize, const M: usize, const P: usize> MNA<N, M, P> {
//     pub const DEFAULT: Self = Self {
//         a: mat!(),
//         x: vecf64!(),
//         b: vecf64!(),
//         a_linear: mat!(),
//         b_linear: vecf64!(),
//         is_dirty: true,
//         lu: None,
//         sample_rate: 48e3,
//     };
//     /// Factor `a` and cache the result. Returns false if singular.
//     pub fn lu_decompose(&mut self) -> bool {
//         let lu = self.a.lu_factor();
//         if lu.is_singular(1e-12) {
//             self.lu = None;
//             return false;
//         }
//         self.lu = Some(lu);
//         true
//     }

//     /// Solve A·delta = residual using the cached factorisation.
//     pub fn lu_solve_residual(&self, residual: &VecF64<M>, delta: &mut VecF64<M>) {
//         if let Some(lu) = &self.lu {
//             delta.data = lu.solve(&residual.data);
//         }
//     }
// }
