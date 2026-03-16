use crate::matrix::*;
use crate::vector::VecF64;
use crate::{vecf64, mat};

pub const GND: usize = usize::MAX;

#[derive(Clone, Copy)]
pub enum StampMode {
    AB,
    B,
}

pub struct MnaSolver<const NS: usize, const VS: usize, const M: usize> {
    pub a: Matrix<M>,
    pub x: VecF64<M>,
    pub b: VecF64<M>,
    pub a_linear: Matrix<M>,
    pub b_linear: VecF64<M>,
    pub is_dirty: bool,
    pub lu: LUMatrix<M>,
    pub sample_rate: f64,

    // --- aditional cached data ---

    /// t = 1/sample_rate; t_recip_2 = 2/t
    // pub t_recip_2: f64,

    // --- debug stats ---
    pub m_samples: usize,
    pub converged: usize,
    pub diverged: usize,
    pub failed: usize,
}

impl<const NS: usize, const VS: usize, const M: usize> Default for MnaSolver<NS, VS, M> {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl<const NS: usize, const VS: usize, const M: usize> MnaSolver<NS, VS, M> {
    pub fn set_sample_rate(&mut self, sample_rate: f64) {
        self.sample_rate = sample_rate;
        // self.t_recip_2 = {
        //     let t = 1.0 / sample_rate;
        //     2.0 / t
        // };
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

impl<const NS: usize, const VS: usize, const M: usize> MnaSolver<NS, VS, M> {
    pub const DEFAULT: Self = Self {
        a: mat!(),
        x: vecf64!(),
        b: vecf64!(),
        a_linear: mat!(),
        b_linear: vecf64!(),
        is_dirty: true,
        lu: LUMatrix::INIT,
        sample_rate: 48e3,
        // t_recip_2: {
        //     let t = 1.0 / 48e3;
        //     2.0 / t
        // },

        m_samples: 0,
        converged: 0,
        diverged: 0,
        failed: 0,
    };

    #[inline(always)]
    pub fn lu_decompose(&mut self) -> bool {
        self.lu.decompose(&self.a)
        // self.lu = self.a.lu_factor();
        // if self.lu.is_singular(1e-12) {
        //     return false;
        // }
        // true
    }

    #[inline(always)]
    pub fn lu_solve_residual(&self, residual: &VecF64<M>, x: &mut VecF64<M>) {
        self.lu.solve_in_place(residual, x);
        // *delta = self.lu.solve(residual)
    }

    pub fn reset_stats(&mut self) {
        self.m_samples = 0;
        self.converged = 0;
        self.diverged = 0;
        self.failed = 0;
    }

    pub fn print_stats(&self, name: &str) {
        println!("--- Stats of {name} ---");
        println!(" > m_samples : {}", self.m_samples);
        println!(" > converged : {} => {:.2} %", self.converged, 100.0 * self.converged as f64 / self.m_samples as f64);
        println!(" > diverged  : {} => {:.2} %", self.diverged, 100.0 * self.diverged as f64 / self.m_samples as f64);
        println!(" > failed    : {} => {:.2} %", self.failed, 100.0 * self.failed as f64 / self.m_samples as f64);
        println!();
    }
}

// /// N: Node count
// /// M: Matrix size = Node Count + Voltage Source
// /// P: Padding
// pub struct MNA2<const N: usize, const M: usize, const PAD: usize> {
//     /// State
//     pub a: Matrix<M, PAD>,

//     /// Solution vector (node volatages, vsrc currents, etc)
//     pub x: VecF64<M, PAD>,

//     /// Sources vector
//     pub b: VecF64<M, PAD>,

//     /// A matrix containing only the contributions from linear components (R & C conductance)
//     pub a_linear: Matrix<M, PAD>,
//     pub b_linear: VecF64<M, PAD>,
//     pub is_dirty: bool,

//     /// LU factorization state
//     pub a_lu: Matrix<M, PAD>,
//     pub pivot: crate::vector::VecU<M, PAD>,

//     pub sample_rate: f64,

//     // --- debug stats ---
//     pub m_samples: usize,
//     pub converged: usize,
//     pub diverged: usize,
//     pub failed: usize,
// }

// impl<const N: usize, const M: usize, const PAD: usize> MNA2<N, M, PAD> {
//     pub const DEFAULT: Self = Self {
//         a: mat!(),
//         x: vecf64!(),
//         b: vecf64!(),
//         a_linear: mat!(),
//         b_linear: vecf64!(),
//         is_dirty: true,
//         a_lu: mat!(),
//         pivot: crate::vecu!(),
//         sample_rate: 48e3,

//         m_samples: 0,
//         converged: 0,
//         diverged: 0,
//         failed: 0,
//     };

//     pub fn reset_stats(&mut self) {
//         self.m_samples = 0;
//         self.converged = 0;
//         self.diverged = 0;
//         self.failed = 0;
//     }

//     pub fn print_stats(&self, name: &str) {
//         println!("--- Stats of {name} ---");
//         println!(" > m_samples : {}", self.m_samples);
//         println!(" > converged : {} => {:.2} %", self.converged, 100.0 * self.converged as f64 / self.m_samples as f64);
//         println!(" > diverged  : {} => {:.2} %", self.diverged, 100.0 * self.diverged as f64 / self.m_samples as f64);
//         println!(" > failed    : {} => {:.2} %", self.failed, 100.0 * self.failed as f64 / self.m_samples as f64);
//         println!();
//     }

//     #[inline(always)]
//     pub fn lu_decompose(&mut self) -> bool {
//         self.a_lu = self.a;

//         self.pivot.data = core::array::from_fn(|i| i);
//         // (0..M).for_each(|i| self.pivot[i] = i);

//         for i in 0..M {
//             let mut max_val = 0.0;
//             let mut max_row = i;

//             for k in i..M {
//                 let tmp = self.a_lu[k][i].abs();
//                 if tmp > max_val {
//                     max_val = tmp;
//                     max_row = k;
//                 }
//             }

//             if max_val < 1e-12 { return false }

//             if i != max_row {
//                 self.a_lu.data.swap(i, max_row);
//                 self.pivot.data.swap(i, max_row);
//             }

//             let diag_recip = self.a_lu[i][i].recip();

//             for j in i + 1..M {
//                 let multiplier = self.a_lu[j][i] * diag_recip;
//                 self.a_lu[j][i] = multiplier;

//                 let row_j = &mut self.a_lu[j] as *mut [f64] as *mut f64;
//                 let row_i = &self.a_lu[i] as *const [f64] as *const f64;

//                 unsafe {
//                     for k in i + 1..N {
//                         *row_j.add(k) -= multiplier * *row_i.add(k);
//                         // self.a_lu[j][k] -= multiplier * self.a_lu[i][k];
//                     }
//                 }
//             }
//         }

//         true
//     }

//     #[inline(always)]
//     pub fn lu_solve_residual(&self, rhs: &VecF64<M, PAD>, result: &mut VecF64<M, PAD>) {
//         let mut tmp: VecF64<M, PAD> = vecf64!();
//         for i in 0..M { tmp[i] = rhs[self.pivot[i]] }
//         for i in 0..M {
//             let mut sum = tmp[i];
//             let row_i = &self.a_lu[i];
//             for j in 0..i { sum -= row_i[j] * result[j] }
//             result[i] = sum;
//         }
//         for i in 0..M {
//             let idx = M - 1 - i;
//             let mut sum = result[idx];
//             let row_i = &self.a_lu[idx];
//             for j in idx + 1..M { sum -= row_i[j] * result[j] }
//             result[idx] = sum / self.a_lu[i][i];
//         }
//     }
// }
