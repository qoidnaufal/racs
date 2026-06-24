pub mod circuit;
pub mod components;
pub mod state;
pub mod state2;
pub mod solver;
pub mod macros;

pub mod stats;

use core::num::NonZeroUsize;

pub struct NodeId(Option<NonZeroUsize>);

impl NodeId {
    pub const fn new(node: usize) -> Self {
        Self(NonZeroUsize::new(node + 1))
    }

    pub const fn ground() -> Self {
        Self(None)
    }

    pub fn get(&self) -> Option<usize> {
        self.0.map(|n| n.get() - 1)
    }
}
