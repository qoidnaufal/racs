use core::arch::aarch64::*;

use math::matrix::Matrix;
use math::vector::VecF;
use math::{vecf, mat};
use math::Sample;

use crate::tree::WdfPort;

// ================================================================
// Series Adaptor
// ================================================================

pub struct SeriesAdaptor<C1, C2> {
    pub r_port: Sample,
    pub a: Sample,
    pub b: Sample,
    pub b1: Sample,
    pub b2: Sample,
    pub gamma: Sample,
    pub child1: C1,
    pub child2: C2,
}

impl<C1: WdfPort, C2: WdfPort> SeriesAdaptor<C1, C2> {
    #[inline(always)]
    pub fn new(child1: C1, child2: C2) -> Self {
        let r1 = child1.port_resistance();
        let r2 = child2.port_resistance();
        let r_port = r1 + r2;

        Self {
            r_port,
            a: 0.0,
            b: 0.0,
            b1: 0.0,
            b2: 0.0,
            gamma: r1 / r_port,
            child1,
            child2,
        }
    }
}

impl<C1: WdfPort, C2: WdfPort> WdfPort for SeriesAdaptor<C1, C2> {
    #[inline(always)]
    fn port_resistance(&self) -> Sample {
        self.r_port
    }

    #[inline(always)]
    fn reflected(&mut self) -> Sample {
        self.b1 = self.child1.reflected();
        self.b2 = self.child2.reflected();
        self.b = -(self.b1 + self.b2);
        self.b
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: Sample) {
        let sum = self.b1 + self.b2 + a_parent;
        let a1 = self.b1 - self.gamma * sum;
        let a2 = self.b2 - (1.0 - self.gamma) * sum;

        self.a = a_parent;
        self.child1.set_incident(a1);
        self.child2.set_incident(a2);
    }

    #[inline(always)]
    fn update(&mut self) {
        self.child1.update();
        self.child2.update();

        let r1 = self.child1.port_resistance();
        let r2 = self.child2.port_resistance();
        self.r_port = r1 + r2;
        self.gamma = r1 / self.r_port;
    }

    #[inline(always)]
    fn voltage(&self) -> Sample {
        (self.a + self.b) * 0.5
    }

    #[inline(always)]
    fn current(&self) -> Sample {
        (self.a - self.b) / (2.0 * self.r_port)
    }
}

// ================================================================
// Parallel Adaptor
// ================================================================

pub struct ParallelAdaptor<C1, C2> {
    pub r_port: Sample,
    pub a: Sample,
    pub b: Sample,
    pub b1: Sample,
    pub b2: Sample,
    pub gamma: Sample,
    pub child1: C1,
    pub child2: C2,
}

impl<C1: WdfPort, C2: WdfPort> ParallelAdaptor<C1, C2> {
    #[inline(always)]
    pub fn new(child1: C1, child2: C2) -> Self {
        let r1 = child1.port_resistance();
        let r2 = child2.port_resistance();

        let sum = r1 + r2;
        let r_port = r1 * r2 / sum;
        let gamma = r1 / sum;

        Self {
            r_port,
            a: 0.0,
            b: 0.0,
            b1: 0.0,
            b2: 0.0,
            gamma,
            child1,
            child2,
        }
    }
}

impl<C1: WdfPort, C2: WdfPort> WdfPort for ParallelAdaptor<C1, C2> {
    #[inline(always)]
    fn port_resistance(&self) -> Sample {
        self.r_port
    }

    #[inline(always)]
    fn reflected(&mut self) -> Sample {
        self.b1 = self.child1.reflected();
        self.b2 = self.child2.reflected();
        self.b = self.b1 + self.gamma * (self.b2 - self.b1);
        self.b
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: Sample) {
        let diff = self.b2 - self.b1;
        let a1 = a_parent + self.gamma * diff;
        let a2 = a_parent - (1.0 - self.gamma) * diff;

        self.a = a_parent;
        self.child1.set_incident(a1);
        self.child2.set_incident(a2);
    }

    #[inline(always)]
    fn update(&mut self) {
        self.child1.update();
        self.child2.update();

        let r1 = self.child1.port_resistance();
        let r2 = self.child2.port_resistance();
        let sum = r1 + r2;
        self.r_port = r1 * r2 / sum;
        self.gamma = r1 / sum;
    }

    #[inline(always)]
    fn voltage(&self) -> Sample {
        (self.a + self.b) * 0.5
    }

    #[inline(always)]
    fn current(&self) -> Sample {
        (self.a - self.b) / (2.0 * self.r_port)
    }
}

// ================================================================
// Selector Switch
// ================================================================

/// Basically just a series adaptor with Rswitch as one of the child
/// Rswitch is either Rclosed or Ropen which you need to define on initiation
pub struct SelectorSwitch<C> {
    pub r_port: Sample,
    pub a: Sample,
    pub b: Sample,
    pub bc: Sample,
    pub gamma: Sample,
    pub child: C,

    // --- switch state ---
    pub closed: bool,
    pub r_closed: Sample,
    pub r_open: Sample,
}

impl<C: WdfPort> SelectorSwitch<C> {
    #[inline(always)]
    pub fn new(child: C, r_closed: Sample, r_open: Sample, closed: bool) -> Self {
        let rc = child.port_resistance();
        let r_switch = if closed { r_closed } else { r_open };
        let r_port = rc + r_switch;

        Self {
            r_port,
            a: 0.0,
            b: 0.0,
            gamma: rc / r_port,
            bc: 0.0,
            child,
            closed,
            r_closed,
            r_open,
        }
    }

    #[inline(always)]
    pub fn set_closed(&mut self, closed: bool) -> bool {
        if self.closed != closed {
            let rc = self.child.port_resistance();
            let r_switch = if closed { self.r_closed } else { self.r_open };

            self.closed = closed;
            self.r_port = rc + r_switch;
            self.gamma = rc / self.r_port;

            return true
        }
        false
    }
}

impl<C: WdfPort> WdfPort for SelectorSwitch<C> {
    #[inline(always)]
    fn port_resistance(&self) -> Sample {
        self.r_port
    }

    #[inline(always)]
    fn reflected(&mut self) -> Sample {
        self.bc = self.child.reflected();
        self.b = -self.bc;
        self.b
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: Sample) {
        let sum = self.bc + a_parent;
        let ac = self.bc - self.gamma * sum;
        self.a = a_parent;
        self.child.set_incident(ac);
    }

    #[inline(always)]
    fn update(&mut self) {
        self.child.update();

        let rc = self.child.port_resistance();
        let r_switch = if self.closed { self.r_closed } else { self.r_open };

        self.r_port = rc + r_switch;
        self.gamma = rc / self.r_port;
    }

    #[inline(always)]
    fn voltage(&self) -> Sample {
        (self.a + self.b) * 0.5
    }

    #[inline(always)]
    fn current(&self) -> Sample {
        (self.a - self.b) / (2.0 * self.r_port)
    }
}

// ================================================================
// Root R-type Adaptor
// ================================================================

pub struct RootRTypeAdaptor<const LEN: usize, const NP: usize> {
    pub a_children: VecF<NP>,
    pub b_children: VecF<NP>,
    pub s: Matrix<LEN, NP>,
}

impl<const LEN: usize, const NP: usize> RootRTypeAdaptor<LEN, NP> {
    pub fn new(r_ports: &VecF<NP>, y: Matrix<LEN, NP>) -> Self {
        Self {
            a_children: vecf!(),
            b_children: vecf!(),
            s: build_scattering_matrix(r_ports, &y),
        }
    }

    #[inline(always)]
    pub fn set_child_b(&mut self, i: usize, b_child: Sample) {
        self.b_children[i] = b_child;
    }

    #[inline(always)]
    pub fn scatter(&mut self) {
        self.a_children = &self.s * &self.b_children;
    }

    #[inline(always)]
    pub fn scatter_with_i_offset(&mut self, i0: VecF<NP>) {
        self.a_children.iter_mut()
            .zip(self.s.rows())
            .zip(&i0)
            .for_each(|((a, row), i)| {
                let dot = row.iter().zip(&self.b_children)
                    .map(|(s, b)| s * b).sum::<Sample>();
                *a = dot + i
            });
        // self.a_children = self.s * self.b_children;
    }

    #[inline(always)]
    pub fn child_a(&self, i: usize) -> Sample {
        self.a_children[i]
    }

    #[inline(always)]
    pub fn child_b(&self, i: usize) -> Sample {
        self.b_children[i]
    }

    #[inline(always)]
    pub fn update_admittance(&mut self, r_ports: &VecF<NP>, y: Matrix<LEN, NP>) {
        self.s = build_scattering_matrix(r_ports, &y);
    }
}

// ================================================================
// Helper: scattering matrix
// ================================================================

/// S = (I + R·Y)⁻¹ · (I - R·Y)
/// A = I + R·Y,
/// B = I - R·Y
#[inline(always)]
fn build_scattering_matrix<const LEN: usize, const NP: usize>(
    r_ports: &VecF<NP>,
    y: &Matrix<LEN, NP>,
) -> Matrix<LEN, NP> {
    let mut a_mat = mat!();
    let mut b_mat = mat!();

    for i in 0..NP {
        for j in 0..NP {
            let ry = y[i * NP + j] * r_ports[i];
            a_mat[i * NP + j] = if i == j { 1.0 + ry } else { ry };
            b_mat[i * NP + j] = if i == j { 1.0 - ry } else { -ry };
        }
    }

    solve(a_mat, b_mat)
}

#[inline(always)]
#[cfg(target_feature = "neon")]
#[cfg(not(feature = "f32"))]
fn solve<const LEN: usize, const NP: usize>(
    mut a: Matrix<LEN, NP>,
    mut b: Matrix<LEN, NP>,
) -> Matrix<LEN, NP> {
    for col in 0..NP {
        let col_offset = col * NP;

        let mut max_row = col;
        let mut max_val = a[col_offset + col].abs();
        for row in col + 1..NP {
            let v = a[row * NP + col].abs();
            if v > max_val {
                max_val = v;
                max_row = row;
            }
        }

        let max_row_offset = max_row * NP;

        let a_col_p = a[col_offset..col_offset + NP].as_mut_ptr();
        let a_max_row_p = a[max_row_offset..max_row_offset + NP].as_mut_ptr();
        unsafe { core::ptr::swap_nonoverlapping(a_col_p, a_max_row_p, NP) };

        let b_col_p = b[col_offset..col_offset + NP].as_mut_ptr();
        let b_max_row_p = b[max_row_offset..max_row_offset + NP].as_mut_ptr();
        unsafe { core::ptr::swap_nonoverlapping(b_col_p, b_max_row_p, NP) };

        let inv_pivot = 1.0 / a[col * NP + col];

        let pivot_v = unsafe { vdupq_n_f64(inv_pivot) };
        let a_mut = &mut a[col_offset..col_offset + NP];
        let b_mut = &mut b[col_offset..col_offset + NP];
        let mut j = 0;
        while j + 4 <= NP {
            unsafe {
                let ap_p = a_mut.as_mut_ptr().add(j);
                let bp_p = b_mut.as_mut_ptr().add(j);
                let ap_v = vld1q_f64_x2(ap_p);
                let bp_v = vld1q_f64_x2(bp_p);
                vst1q_f64_x2(ap_p, float64x2x2_t(
                    vmulq_f64(ap_v.0, pivot_v),
                    vmulq_f64(ap_v.1, pivot_v)
                ));
                vst1q_f64_x2(bp_p, float64x2x2_t(
                    vmulq_f64(bp_v.0, pivot_v),
                    vmulq_f64(bp_v.1, pivot_v)
                ));
            }
            j += 4;
        }
        while j < NP {
            a_mut[j] *= inv_pivot;
            b_mut[j] *= inv_pivot;
            j += 1;
        }

        for row in 0..NP {
            if row == col { continue; }
            let row_offset = row * NP;

            let factor = a[row_offset + col];
            let factor_v = unsafe { vdupq_n_f64(-factor) };

            let a_col_p = a[col_offset..col_offset + NP].as_ptr();
            let a_row_mut = &mut a[row_offset..row_offset + NP];

            let b_col_p = b[col_offset..col_offset + NP].as_ptr();
            let b_row_mut = &mut b[row_offset..row_offset + NP];

            let mut j = 0;
            while j + 4 <= NP {
                unsafe {
                    let a_row_p = a_row_mut.as_mut_ptr().add(j);
                    let b_row_p = b_row_mut.as_mut_ptr().add(j);
                    let a_row_v = vld1q_f64_x2(a_row_p);
                    let b_row_v = vld1q_f64_x2(b_row_p);
                    let a_col_v = vld1q_f64_x2(a_col_p.add(j));
                    let b_col_v = vld1q_f64_x2(b_col_p.add(j));

                    vst1q_f64_x2(a_row_p, float64x2x2_t(
                        vfmaq_f64(a_row_v.0, factor_v, a_col_v.0),
                        vfmaq_f64(a_row_v.1, factor_v, a_col_v.1),
                    ));
                    vst1q_f64_x2(b_row_p, float64x2x2_t(
                        vfmaq_f64(b_row_v.0, factor_v, b_col_v.0),
                        vfmaq_f64(b_row_v.1, factor_v, b_col_v.1),
                    ));
                }
                j += 4;
            }
            while j < NP {
                unsafe {
                    a_row_mut[j] -= factor * *a_col_p.add(j);
                    b_row_mut[j] -= factor * *b_col_p.add(j);
                }
                j += 1;
            }
        }
    }
    b
}

#[inline(always)]
#[cfg(target_feature = "neon")]
#[cfg(feature = "f32")]
fn solve<const LEN: usize, const NP: usize>(
    mut a: Matrix<LEN, NP>,
    mut b: Matrix<LEN, NP>,
) -> Matrix<LEN, NP> {
    for col in 0..NP {
        let col_offset = col * NP;

        let mut max_row = col;
        let mut max_val = a[col_offset + col].abs();
        for row in col + 1..NP {
            let v = a[row * NP + col].abs();
            if v > max_val {
                max_val = v;
                max_row = row;
            }
        }

        let max_row_offset = max_row * NP;

        let a_col_p = a[col_offset..col_offset + NP].as_mut_ptr();
        let a_max_row_p = a[max_row_offset..max_row_offset + NP].as_mut_ptr();
        unsafe { core::ptr::swap_nonoverlapping(a_col_p, a_max_row_p, NP) };

        let b_col_p = b[col_offset..col_offset + NP].as_mut_ptr();
        let b_max_row_p = b[max_row_offset..max_row_offset + NP].as_mut_ptr();
        unsafe { core::ptr::swap_nonoverlapping(b_col_p, b_max_row_p, NP) };

        let inv_pivot = 1.0 / a[col * NP + col];

        let pivot_v = unsafe { vdupq_n_f32(inv_pivot) };
        let a_mut = &mut a[col_offset..col_offset + NP];
        let b_mut = &mut b[col_offset..col_offset + NP];
        let mut j = 0;
        while j + 4 <= NP {
            unsafe {
                let ap_p = a_mut.as_mut_ptr().add(j);
                let bp_p = b_mut.as_mut_ptr().add(j);
                let ap_v = vld1q_f32(ap_p);
                let bp_v = vld1q_f32(bp_p);
                vst1q_f32(ap_p, vmulq_f32(ap_v, pivot_v));
                vst1q_f32(bp_p, vmulq_f32(bp_v, pivot_v));
            }
            j += 4;
        }
        while j < NP {
            a_mut[j] *= inv_pivot;
            b_mut[j] *= inv_pivot;
            j += 1;
        }

        for row in 0..NP {
            if row == col { continue; }
            let row_offset = row * NP;

            let factor = a[row_offset + col];
            let factor_v = unsafe { vdupq_n_f32(-factor) };

            let a_col_p = a[col_offset..col_offset + NP].as_ptr();
            let a_row_mut = &mut a[row_offset..row_offset + NP];

            let b_col_p = b[col_offset..col_offset + NP].as_ptr();
            let b_row_mut = &mut b[row_offset..row_offset + NP];

            let mut j = 0;
            while j + 4 <= NP {
                unsafe {
                    let a_row_p = a_row_mut.as_mut_ptr().add(j);
                    let b_row_p = b_row_mut.as_mut_ptr().add(j);
                    let a_row_v = vld1q_f32(a_row_p);
                    let b_row_v = vld1q_f32(b_row_p);
                    let a_col_v = vld1q_f32(a_col_p.add(j));
                    let b_col_v = vld1q_f32(b_col_p.add(j));

                    vst1q_f32(a_row_p, vfmaq_f32(a_row_v, factor_v, a_col_v));
                    vst1q_f32(b_row_p, vfmaq_f32(b_row_v, factor_v, b_col_v));
                }
                j += 4;
            }
            while j < NP {
                unsafe {
                    a_row_mut[j] -= factor * *a_col_p.add(j);
                    b_row_mut[j] -= factor * *b_col_p.add(j);
                }
                j += 1;
            }
        }
    }
    b
}

#[inline(always)]
#[cfg(not(target_feature = "neon"))]
fn solve<const LEN: usize, const NP: usize>(
    mut a: Matrix<LEN, NP>,
    mut b: Matrix<LEN, NP>,
) -> Matrix<LEN, NP> {
    for col in 0..NP {
        let col_offset = col * NP;

        let mut max_row = col;
        let mut max_val = a[col_offset + col].abs();
        for row in (col+1)..NP {
            let v = a[row * NP + col].abs();
            if v > max_val {
                max_val = v;
                max_row = row;
            }
        }

        let max_row_offset = max_row * NP;

        let a_col_p = a[col_offset..col_offset + NP].as_mut_ptr();
        let a_max_row_p = a[max_row_offset..max_row_offset + NP].as_mut_ptr();
        unsafe { core::ptr::swap_nonoverlapping(a_col_p, a_max_row_p, NP) };

        let b_col_p = b[col_offset..col_offset + NP].as_mut_ptr();
        let b_max_row_p = b[max_row_offset..max_row_offset + NP].as_mut_ptr();
        unsafe { core::ptr::swap_nonoverlapping(b_col_p, b_max_row_p, NP) };

        let inv_pivot = 1.0 / a[col * NP + col];
        for j in 0..NP {
            a[col_offset + j] *= inv_pivot;
            b[col_offset + j] *= inv_pivot;
        }

        for row in 0..NP {
            let row_offset = row * NP;
            if row == col { continue; }
            let factor = a[row_offset + col];
            for j in 0..NP {
                a[row_offset + j] -= factor * a[col_offset + j];
                b[row_offset + j] -= factor * b[col_offset + j];
            }
        }
    }
    b
}

// ================================================================
// R-type Adaptor
// ================================================================

pub struct RTypeAdaptor<const LEN: usize, const NP: usize> {
    /// this adaptor's port resistance
    pub r: Sample,
    pub a: Sample,
    pub b: Sample,
    /// a to be sent to the children
    pub a_children: VecF<NP>,
    /// cached b received from children
    pub b_children: VecF<NP>,
    /// scattering matrix
    pub s: Matrix<LEN, NP>,
}

impl<const LEN: usize, const NP: usize> RTypeAdaptor<LEN, NP> {
    #[inline(always)]
    /// if you use adapted port, put in r_ports[0]
    pub fn new(mut r_ports: VecF<NP>, y: Matrix<LEN, NP>) -> Self {
        if r_ports[0] == 0.0 {
            r_ports[0] = adapted_root_resistance(&r_ports, &y)
        }

        let s = build_scattering_matrix(&r_ports, &y);

        Self {
            r: r_ports[0],
            a: 0.0,
            b: 0.0,
            a_children: vecf!(),
            b_children: vecf!(),
            s,
        }
    }

    #[inline(always)]
    pub fn set_child_b(&mut self, i: usize, b_child: Sample) {
        self.b_children[i] = b_child;
    }

    #[inline(always)]
    /// use this when r-type adaptor is at the top of the tree.
    /// eg: has triode as it's root
    pub fn scatter(&mut self) {
        self.a_children = &self.s * &self.b_children;
        // self.b_children[0] = self.a;
        // self.a_children = self.s * self.b_children;
        // self.b = self.a_children[0];
    }

    #[inline(always)]
    pub fn child_a(&self, i: usize) -> Sample {
        self.a_children[i]
    }

    #[inline(always)]
    pub fn child_b(&self, i: usize) -> Sample {
        self.b_children[i]
    }

    #[inline(always)]
    pub fn update_admittance(&mut self, mut r_ports: VecF<NP>, y: Matrix<LEN, NP>) {
        if r_ports[0] == 0.0 {
            r_ports[0] = adapted_root_resistance(&r_ports, &y)
        }
        self.s = build_scattering_matrix(&r_ports, &y);
        self.r = r_ports[0];
    }
}

impl<const LEN: usize, const NP: usize> WdfPort for RTypeAdaptor<LEN, NP> {
    #[inline(always)]
    fn port_resistance(&self) -> Sample {
        self.r
    }

    #[inline(always)]
    fn reflected(&mut self) -> Sample {
        self.b_children[0] = self.a;
        self.b = self.s[0..NP].iter()
            .zip(&self.b_children)
            .map(|(s, a)| s * a)
            .sum();
        self.b
    }

    #[inline(always)]
    fn set_incident(&mut self, a_parent: Sample) {
        self.a = a_parent;
        self.b_children[0] = a_parent;
        for i in 0..NP {
            self.a_children[i] = (0..NP)
                .map(|j| self.s[i * NP + j] * self.b_children[j])
                .sum();
        }
        self.b = self.a_children[0];
    }

    #[inline(always)]
    /// do this manually
    fn update(&mut self) {}

    #[inline(always)]
    fn voltage(&self) -> Sample {
        (self.a + self.b) * 0.5
    }

    #[inline(always)]
    fn current(&self) -> Sample {
        (self.a - self.b) / (2.0 * self.r)
    }
}

// ================================================================
// Helper: adapted r_port
// ================================================================

#[inline(always)]
#[cfg(target_feature = "neon")]
#[cfg(not(feature = "f32"))]
fn adapted_root_resistance<const LEN: usize, const NP: usize>(
    r_ports: &VecF<NP>,
    y: &Matrix<LEN, NP>,
) -> Sample {
    let y00 = y[0];
    if NP == 1 { return 1.0 / y00.max(1e-15); }

    let mut ysub: Matrix<LEN, NP>= mat!();
    for i in 0..(NP-1) {
        unsafe {
            let y_p = y.data.as_ptr().add((i + 1) * NP + 1);
            let ysub_p = ysub.data.as_mut_ptr().add(i * NP);
            core::ptr::copy_nonoverlapping(y_p, ysub_p, NP - 1);
        }
        ysub[i * NP + i] += 1.0 / r_ports[i+1].max(1e-15);
    }

    let mut first_row: VecF<NP> = vecf!();
    let y_p = y.data.as_ptr();
    let fr_p = first_row.data.as_mut_ptr();
    unsafe { core::ptr::copy_nonoverlapping(y_p.add(1), fr_p, NP - 1) }

    let x = mat_vec_solve(&ysub, &first_row);

    let mut correction = 0.0;
    unsafe {
        let mut j = 0;
        let mut acc0 = vdupq_n_f64(0.0);
        let mut acc1 = vdupq_n_f64(0.0);
        while j + 4 <= NP - 1 {
            let fc_v = vld1q_f64_x2(first_row.data.as_ptr().add(j));
            let x_v = vld1q_f64_x2(x.data.as_ptr().add(j));
            acc0 = vfmaq_f64(acc0, fc_v.0, x_v.0);
            acc1 = vfmaq_f64(acc1, fc_v.1, x_v.1);
            j += 4;
        }
        let acc = vaddq_f64(acc0, acc1);
        correction += vaddvq_f64(acc);
        while j < NP - 1 {
            correction += first_row[j] * x[j];
            j += 1;
        }
    }

    let y_in = y00 - correction;
    1.0 / y_in.max(1e-15)
}

#[inline(always)]
#[cfg(target_feature = "neon")]
#[cfg(feature = "f32")]
fn adapted_root_resistance<const LEN: usize, const NP: usize>(
    r_ports: &VecF<NP>,
    y: &Matrix<LEN, NP>,
) -> Sample {
    let y00 = y[0];
    if NP == 1 { return 1.0 / y00.max(1e-15); }

    let mut ysub: Matrix<LEN, NP>= mat!();
    for i in 0..(NP-1) {
        unsafe {
            let y_p = y.data.as_ptr().add((i + 1) * NP + 1);
            let ysub_p = ysub.data.as_mut_ptr().add(i * NP);
            core::ptr::copy_nonoverlapping(y_p, ysub_p, NP - 1);
        }
        ysub[i * NP + i] += 1.0 / r_ports[i+1].max(1e-15);
    }

    let mut first_row: VecF<NP> = vecf!();
    let y_p = y.data.as_ptr();
    let fr_p = first_row.data.as_mut_ptr();
    unsafe { core::ptr::copy_nonoverlapping(y_p.add(1), fr_p, NP - 1) }

    let x = mat_vec_solve(&ysub, &first_row);

    let mut correction = 0.0;
    unsafe {
        let mut j = 0;
        let mut acc = vdupq_n_f32(0.0);
        while j + 4 <= NP - 1 {
            let fc_v = vld1q_f32(first_row.data.as_ptr().add(j));
            let x_v = vld1q_f32(x.data.as_ptr().add(j));
            acc = vfmaq_f32(acc, fc_v, x_v);
            j += 4;
        }
        correction += vaddvq_f32(acc);
        while j < NP - 1 {
            correction += first_row[j] * x[j];
            j += 1;
        }
    }

    let y_in = y00 - correction;
    1.0 / y_in.max(1e-15)
}

#[inline(always)]
#[cfg(not(target_feature = "neon"))]
fn adapted_root_resistance2<const LEN: usize, const NP: usize>(
    r_ports: &VecF<NP>,
    y: &Matrix<LEN, NP>,
) -> Sample {
    let y00 = y[0];
    if NP == 1 { return 1.0 / y00.max(1e-15); }

    let mut ysub: Matrix<LEN, NP>= mat!();
    for i in 0..NP - 1 {
        unsafe {
            let y_p = y.data.as_ptr().add((i + 1) * NP + 1);
            let ysub_p = ysub.data.as_mut_ptr().add(i * NP);
            core::ptr::copy_nonoverlapping(y_p, ysub_p, NP - 1);
        }
        ysub[i * NP + i] += 1.0 / r_ports[i + 1].max(1e-15);
    }

    let mut y01: VecF<NP> = vecf!();
    let y_p = y.data.as_ptr();
    let y01_p = y01.data.as_mut_ptr();
    unsafe { core::ptr::copy_nonoverlapping(y_p.add(1), y01_p, NP - 1) }

    let x = mat_vec_solve(&ysub, &y01);

    let mut correction = 0.0;
    for j in 0..NP - 1 { correction += y01[j] * x[j]; }

    let y_in = y00 - correction;
    1.0 / y_in.max(1e-15)
}

#[inline(always)]
#[cfg(target_feature = "neon")]
#[cfg(not(feature = "f32"))]
fn mat_vec_solve<const LEN: usize, const NP: usize>(
    a: &Matrix<LEN, NP>,
    b: &VecF<NP>,
) -> VecF<NP> {
    let mut aug: Matrix<LEN, NP> = *a;
    let mut rhs = *b;

    for i in 0..NP {
        let i_offset = i * NP;
        let mut max_row = i;
        let mut max_val = aug[i_offset + i].abs();
        for j in i + 1..NP {
            let v = aug[j * NP + i].abs();
            if v > max_val {
                max_val = v;
                max_row = j;
            }
        }

        if max_row != i {
            let max_offset = max_row * NP;
            let col_p = aug[i_offset..i_offset + NP].as_mut_ptr();
            let max_p = aug[max_offset..max_offset + NP].as_mut_ptr();
            unsafe { core::ptr::swap_nonoverlapping(col_p, max_p, NP) }
            rhs.swap(i, max_row);
        }

        let inv = 1.0 / aug[i_offset + i];
        rhs[i] *= inv;
        let rhs_i = rhs[i];

        let aug_col_p = aug[i_offset..i_offset + NP].as_mut_ptr();
        let mut k = 0;
        while k + 4 <= NP {
            unsafe {
                let aug_col_v = vld1q_f64_x2(aug_col_p.add(k));
                vst1q_f64_x2(aug_col_p.add(k), float64x2x2_t(
                    vmulq_n_f64(aug_col_v.0, inv),
                    vmulq_n_f64(aug_col_v.1, inv)
                ));
            }
            k += 4;
        }
        while k < NP {
            aug[i_offset + k] *= inv;
            k += 1;
        }

        for j in 0..NP {
            if j == i { continue; }

            let j_offset = j * NP;
            let factor = aug[j_offset + i];
            let factor_v = unsafe { vdupq_n_f64(-factor) };
            let aug_row_p = aug[j_offset..j_offset + NP].as_mut_ptr();

            let mut k = 0;
            while k + 4 <= NP {
                unsafe {
                    let aug_row_v = vld1q_f64_x2(aug_row_p.add(k));
                    let aug_col_v = vld1q_f64_x2(aug_col_p.add(k));
                    vst1q_f64_x2(aug_row_p.add(k), float64x2x2_t(
                        vfmaq_f64(aug_row_v.0, factor_v, aug_col_v.0),
                        vfmaq_f64(aug_row_v.1, factor_v, aug_col_v.1)
                    ));
                }
                k += 4;
            }
            while k < NP {
                aug[j_offset + k] -= factor * aug[i_offset + k];
                k += 1;
            }

            rhs[j] -= factor * rhs_i;
        }
    }
    rhs
}

#[inline(always)]
#[cfg(target_feature = "neon")]
#[cfg(feature = "f32")]
fn mat_vec_solve<const LEN: usize, const NP: usize>(
    a: &Matrix<LEN, NP>,
    b: &VecF<NP>,
) -> VecF<NP> {
    let mut aug: Matrix<LEN, NP> = *a;
    let mut rhs = *b;

    for i in 0..NP {
        let i_offset = i * NP;
        let mut max_row = i;
        let mut max_val = aug[i_offset + i].abs();
        for j in i + 1..NP {
            let v = aug[j * NP + i].abs();
            if v > max_val {
                max_val = v;
                max_row = j;
            }
        }

        if max_row != i {
            let max_offset = max_row * NP;
            let col_p = aug[i_offset..i_offset + NP].as_mut_ptr();
            let max_p = aug[max_offset..max_offset + NP].as_mut_ptr();
            unsafe { core::ptr::swap_nonoverlapping(col_p, max_p, NP) }
            rhs.swap(i, max_row);
        }

        let inv = 1.0 / aug[i_offset + i];
        rhs[i] *= inv;
        let rhs_i = rhs[i];

        let aug_col_p = aug[i_offset..i_offset + NP].as_mut_ptr();
        let mut k = 0;
        while k + 4 <= NP {
            unsafe {
                let aug_col_v = vld1q_f32(aug_col_p.add(k));
                vst1q_f32(aug_col_p.add(k), vmulq_n_f32(aug_col_v, inv));
            }
            k += 4;
        }
        while k < NP {
            aug[i_offset + k] *= inv;
            k += 1;
        }

        for j in 0..NP {
            if j == i { continue; }

            let j_offset = j * NP;
            let factor = aug[j_offset + i];
            let factor_v = unsafe { vdupq_n_f32(-factor) };
            let aug_row_p = aug[j_offset..j_offset + NP].as_mut_ptr();

            let mut k = 0;
            while k + 4 <= NP {
                unsafe {
                    let aug_row_v = vld1q_f32(aug_row_p.add(k));
                    let aug_col_v = vld1q_f32(aug_col_p.add(k));
                    vst1q_f32(aug_row_p.add(k), vfmaq_f32(aug_row_v, factor_v, aug_col_v));
                }
                k += 4;
            }
            while k < NP {
                aug[j_offset + k] -= factor * aug[i_offset + k];
                k += 1;
            }

            rhs[j] -= factor * rhs_i;
        }
    }
    rhs
}

#[inline(always)]
#[cfg(not(target_feature = "neon"))]
fn mat_vec_solve<const LEN: usize, const NP: usize>(
    a: &Matrix<LEN, NP>,
    b: &VecF<NP>,
) -> VecF<NP> {
    let mut aug: Matrix<LEN, NP> = *a;
    let mut rhs = *b;

    for i in 0..NP {
        let i_offset = i * NP;

        let mut max_row = i;
        let mut max_val = aug[i_offset + i].abs();
        for j in i + 1..NP {
            let v = aug[j * NP + i].abs();
            if v > max_val {
                max_val = v;
                max_row = j;
            }
        }

        if max_row != i {
            let max_offset = max_row * NP;
            let col_p = aug[i_offset..i_offset + NP].as_mut_ptr();
            let max_p = aug[max_offset..max_offset + NP].as_mut_ptr();
            unsafe { core::ptr::swap_nonoverlapping(col_p, max_p, NP) };
            rhs.data.swap(i, max_row);
        }

        let inv = 1.0 / aug[i_offset + i];
        for j in 0..NP {
            aug[i_offset + j] *= inv;
        }
        rhs[i] *= inv;
        let rhs_i = rhs[i];

        for j in 0..NP {
            if j == i { continue; }

            let j_offset = j * NP;
            let factor = aug[j_offset + i];
            for k in 0..NP {
                aug[j_offset + k] -= factor * aug[i_offset + k];
            }
            rhs[j] -= factor * rhs_i;
        }
    }
    rhs
}
