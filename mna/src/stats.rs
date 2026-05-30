#[cfg(feature = "stats")]
#[derive(Debug)]
pub struct Stats {
    pub max_iter: usize,
    pub total_iter: usize,
    pub converged: usize,
    pub diverged: usize,
    pub failed1: usize,
    pub failed2: usize,
    pub failed3: usize,
}

#[cfg(feature = "stats")]
impl Stats {
    pub const DEFAULT: Self = Self {
        max_iter: 0,
        total_iter: 0,
        converged: 0,
        diverged: 0,
        failed1: 0,
        failed2: 0,
        failed3: 0,
    };

    #[inline(always)]
    pub fn reset_stats(&mut self) {
        *self = Self::DEFAULT;
    }

    #[inline(always)]
    pub fn max_iter(&mut self, iter: usize) {
        self.total_iter += 1;
        if iter > self.max_iter {
            self.max_iter = iter;
        }
    }

    #[inline(always)]
    pub fn converged(&mut self) {
        self.converged += 1;
    }

    #[inline(always)]
    pub fn diverged(&mut self) {
        self.diverged += 1;
    }

    #[inline(always)]
    pub fn failed1(&mut self) {
        self.failed1 += 1;
    }

    #[inline(always)]
    pub fn failed2(&mut self) {
        self.failed2 += 1;
    }

    #[inline(always)]
    pub fn failed3(&mut self) {
        self.failed3 += 1;
    }

    #[inline(always)]
    pub fn print_stats(&self, name: &str, num_samples: f64) {
        let converged_pct = 100.0 * self.converged as f64 / num_samples;
        let diverged_pct = 100.0 * self.diverged as f64 / num_samples;
        let failed1_pct = 100.0 * self.failed1 as f64 / num_samples;
        let failed2_pct = 100.0 * self.failed2 as f64 / num_samples;
        let failed3_pct = 100.0 * self.failed3 as f64 / num_samples;
        println!("\x1B[1;35m--- Stats of {name} ---\x1B[0m");
        println!(" > max_iter            : {}x", self.max_iter);
        println!(" > iter per sample     : {:.2}x", self.total_iter as f64 / num_samples);
        println!("   --------------------");
        println!(" > \x1B[32mconverged\x1B[0m           : {} => {converged_pct:.2} %", self.converged);
        println!(" > diverged            : {} => {diverged_pct:.2} %", self.diverged);
        println!(" > \x1B[31mfailed1\x1B[0m             : {} => {failed1_pct:.2} %", self.failed1);
        println!(" > \x1B[31mfailed2\x1B[0m             : {} => {failed2_pct:.2} %", self.failed2);
        println!(" > \x1B[31mfailed3\x1B[0m             : {} => {failed3_pct:.2} %", self.failed3);
        println!();
    }
}
