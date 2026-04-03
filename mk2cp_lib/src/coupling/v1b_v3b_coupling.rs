use math::{vecf, create_vec, vector::VecF};
use mna::{block::*, state::*, sub_circuit};
use components::triode::*;

const N011: usize = 0;
const N012: usize = 1;
const N013: usize = 2;
const N014: usize = 3;
const N015: usize = 4;
const N016: usize = 5;
const N017: usize = 6;
const N018: usize = 7;
const N019: usize = 8;
const N020: usize = 9;
const N021: usize = 10;
const N022: usize = 11;
const N027: usize = 12;

const NS: usize = 12;
const VS: usize = 2;
const M: usize = NS + VS;
const LEN: usize = M * M;

create_vec!(CapZState => [f64; 15]);
sub_circuit!(Stage2, V1BV3B, 13, 2);

use crate::VE;
use crate::VC;

pub struct V1BV3B {
    pub r7: f64,
    pub r8: f64,
    pub r9: f64,
    pub r10: f64,
    pub r11: f64,
    pub r21: f64,
    pub r22: f64,
    pub r23: f64,
    pub r24: f64,
    pub r25: f64,
    pub r26: f64,
}
