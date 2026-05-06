#[cfg(feature = "stats")]
use crate::state::MnaState;

// ================================================================
// Stats
// ================================================================

#[cfg(feature = "stats")]
pub struct Stats {
    pub max_iter: usize,
    pub total_iter: usize,
    pub max_refactor: usize,
    pub total_refactor: usize,
    pub converged: usize,
    pub diverged: usize,
    pub failed: usize,
}

#[cfg(feature = "stats")]
impl Stats {
    pub const DEFAULT: Self = Self {
        max_iter: 0,
        total_iter: 0,
        max_refactor: 0,
        total_refactor: 0,
        converged: 0,
        diverged: 0,
        failed: 0,
    };
}

#[cfg(feature = "stats")]
impl<const NODES: usize, const ELEM: usize, const LEN: usize>
MnaState<NODES, ELEM, LEN> {
    #[inline(always)]
    pub fn reset_stats(&mut self) {
        self.stats.max_iter = 0;
        self.stats.total_iter = 0;
        self.stats.max_refactor = 0;
        self.stats.total_refactor = 0;
        self.stats.converged = 0;
        self.stats.diverged = 0;
        self.stats.failed = 0;
    }

    #[inline(always)]
    pub fn max_iter(&mut self, iter: usize) {
        self.stats.total_iter += 1;
        if iter > self.stats.max_iter {
            self.stats.max_iter = iter;
        }
    }

    #[inline(always)]
    pub fn max_refactor(&mut self, count: usize) {
        self.stats.total_refactor += count;
        if count > self.stats.max_refactor {
            self.stats.max_refactor = count
        }
    }

    #[inline(always)]
    pub fn converged(&mut self) {
        self.stats.converged += 1;
    }

    #[inline(always)]
    pub fn diverged(&mut self) {
        self.stats.diverged += 1;
    }

    #[inline(always)]
    pub fn failed(&mut self) {
        self.stats.failed += 1;
    }

    #[inline(always)]
    pub fn print_stats(&self, name: &str, num_samples: f64) {
        let converged_pct = 100.0 * self.stats.converged as f64 / num_samples;
        let diverged_pct = 100.0 * self.stats.diverged as f64 / num_samples;
        let failed_pct = 100.0 * self.stats.failed as f64 / num_samples;
        println!("\x1B[1;35m--- Stats of {name} ---\x1B[0m");
        println!(" > max_iter            : {}x", self.stats.max_iter);
        println!(" > iter per sample     : {:.2}x", self.stats.total_iter as f64 / num_samples);
        println!(" > max_refactor        : {}x", self.stats.max_refactor);
        println!(" > refactor per sample : {:.2}x", self.stats.total_refactor as f64 / num_samples);
        println!("   --------------------");
        println!(" > converged           : {} => {converged_pct:.2} %", self.stats.converged);
        println!(" > diverged            : {} => {diverged_pct:.2} %", self.stats.diverged);
        println!(" > failed              : {} => {failed_pct:.2} %", self.stats.failed);
        println!();
    }
}
