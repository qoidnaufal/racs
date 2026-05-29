#![allow(unused)]

use math::matrix::Matrix;
use math::vector::VecF;
use mna::state2::MnaState2;
use mna::state2::Model;
use components::triode::{self, TriodeModel, SimdState};

const N014: usize = 0;
const N016: usize = 1;
const N017: usize = 2;
const N018: usize = 3;
const N022: usize = 4;
const N026: usize = 5;
const N027: usize = 6;
const N028: usize = 7;
const N029: usize = 8;
const N030: usize = 9;

const N019: usize = 10;
const N020: usize = 11;
const N021: usize = 12;
const N023: usize = 13;
const N024: usize = 14;
const N025: usize = 15;

const NODES: usize = 16;
const VS: usize = 2;
const SWITCHES: usize = 3;

mna::define_state!(Mna, NODES, VS, SWITCHES, 2, 1, 0);
