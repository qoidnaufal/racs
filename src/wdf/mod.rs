pub mod tree;
pub mod linear_elements;

use crate::matrix::*;
use crate::vector::VecF;
use crate::{vecf, mat};

pub struct SeriesAdaptor {
    pub r_port: f64,
    pub gamma: f64,
    pub b1: f64,
    pub b2: f64,
}

impl SeriesAdaptor {
    #[inline(always)]
    pub fn reflected(&mut self, b1: f64, b2: f64) -> f64 {
        self.b1 = b1;
        self.b2 = b2;
        -(self.b1 + self.b2)
    }
}

pub struct ParallelAdaptor {
    pub r_port: f64,
    pub gamma: f64,
    pub b1: f64,
    pub b2: f64,
}

impl ParallelAdaptor {
    #[inline(always)]
    pub fn reflected(&mut self, b1: f64, b2: f64) -> f64 {
        self.b1 = b1;
        self.b2 = b2;
        self.b1 + self.gamma * (self.b2 - self.b1)
    }
}

pub struct RTypeAdaptor<const C: usize, const NP: usize, const LEN: usize> {
    pub r_port: f64,
    pub s: Matrix<NP, LEN>,
    pub b: VecF<C>,
}

impl<const C: usize, const NP: usize, const LEN: usize> RTypeAdaptor<C, NP, LEN> {
    #[inline(always)]
    pub fn new(r_port: &VecF<NP>) -> Self {
        let r_total: f64 = r_port.iter().sum();
        let mut s = mat!();
        for i in 0..C {
            let r_i = s.row_slice_mut(i);
            for j in 0..C {
                let delta = if i == j { 1.0 } else { 0.0 };
                r_i[j] = 2.0 * r_port[j] / r_total - delta;
            }
        }
        Self {
            r_port: r_port[C],
            s,
            b: vecf!(),
        }
    }

    #[inline(always)]
    pub fn scatter_up(&mut self, b_children: &VecF<C>) -> f64 {
        self.b = *b_children;
        let mut b_parent = 0.0;
        for i in 0..NP - 1 {
            b_parent += self.s[(NP - 1) * NP + i] * b_children[i];
        }
        b_parent
    }

    #[inline(always)]
    pub fn scatter_down(&self, a_parent: f64) -> VecF<C> {
        let mut a_children = VecF::ZERO;
        for i in 0..NP - 1 {
            let mut a_i = self.s[i * NP + NP - 1] * a_parent;
            for j in 0..NP - 1 {
                a_i += self.s[i * NP + j] * self.b[j];
            }
            a_children[i] = a_i;
        }
        a_children
    }
}
