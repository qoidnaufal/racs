//! Blocked LU decomposition with partial pivoting.
//!
//! Matrix types are created with the `create_mat!` macro, which fixes both
//! the logical size N and the block-grid size at the type level — no nightly
//! `generic_const_exprs` required.
//!
//! # Quick start
//!
//! ```rust
//! create_mat!(Mat11, 11);   // 11×11, 4×4 blocks → 3×3 = 9 blocks
//! create_mat!(Mat20, 20);   // 20×20, 4×4 blocks → 5×5 = 25 blocks
//!
//! let src  = Mat11::from_flat(&my_floats);
//! let lu   = lu_decompose(&src);
//! // invariant: P * src ≈ lu.l * lu.u
//! ```
//!
//! # Layout
//!
//! Each matrix is stored as a `num_tiles(N) × num_tiles(N)` grid of 4×4
//! `Block`s.  Every `Block` is exactly one 64-byte cache line.
//! Padding blocks (for N that isn't a multiple of 4) stay zero and are
//! never written to during factorisation.

use crate::vector::VecF32;

// ────────────────────────────────────────────────────────────────────────────
// Const helpers (usable in const generic expressions on stable Rust)
// ────────────────────────────────────────────────────────────────────────────

/// Number of tile-columns (= tile-rows) for an N×N matrix with tile size `b`.
pub const fn num_tiles(n: usize) -> usize {
    // (n + block dimension - 1) / block dimension,
    // where block is a 4x4 matrix
    // so the dimension is 4
    (n + 3) / 4
}

/// Total blocks in the grid: `num_tiles²`.
pub const fn num_blocks(n: usize) -> usize {
    let t = num_tiles(n);
    t * t
}

// ────────────────────────────────────────────────────────────────────────────
// Block — a 4×4 f32 submatrix, one cache line
// ────────────────────────────────────────────────────────────────────────────

/// A 4×4 block of `f32` stored row-major, aligned to one cache line (64 B).
#[repr(align(64))]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub data: [f32; 16],
}

impl Block {
    pub const ZERO: Self = Self { data: [0f32; 16] };

    pub const IDENTITY: Self = {
        let mut d = [0f32; 16];
        d[0]  = 1.0;
        d[5]  = 1.0;
        d[10] = 1.0;
        d[15] = 1.0;
        Self { data: d }
    };

    // ── element access ────────────────────────────────────────────────────

    /// Read element at (row, col) — unchecked, row/col must be < 4.
    #[inline(always)]
    pub fn get(&self, row: usize, col: usize) -> f32 {
        // SAFETY: row, col are always < 4 at every call site.
        unsafe { *self.data.get_unchecked(row * 4 + col) }
    }

    /// Mutable reference to element at (row, col) — unchecked.
    #[inline(always)]
    pub fn get_mut(&mut self, row: usize, col: usize) -> &mut f32 {
        // SAFETY: row, col are always < 4 at every call site.
        unsafe { self.data.get_unchecked_mut(row * 4 + col) }
    }

    // ── arithmetic ────────────────────────────────────────────────────────

    /// `self -= a * b`  (4×4 matrix multiply-subtract — the hot path)
    ///
    /// Loop order k→i→j with the k-th row of `b` hoisted into a fixed-size
    /// array so LLVM can keep all four values in NEON registers.
    /// On AArch64 this emits `fmla.4s` / `fsub.4s`.
    #[inline(always)]
    pub fn mulsub_assign(&mut self, a: &Self, b: &Self) {
        for k in 0..4 {
            // Hoist b's k-th row — known length 4 lets LLVM allocate it in
            // NEON registers and avoid reloads across the i-loop.
            let b_row = [b.get(k, 0), b.get(k, 1), b.get(k, 2), b.get(k, 3)];
            for i in 0..4 {
                let aik = a.get(i, k);
                self.data[i * 4]     -= aik * b_row[0];
                self.data[i * 4 + 1] -= aik * b_row[1];
                self.data[i * 4 + 2] -= aik * b_row[2];
                self.data[i * 4 + 3] -= aik * b_row[3];
            }
        }
    }

    /// `self += a * b`  (4×4 matrix multiply-add)
    ///
    /// Identical loop structure to mulsub_assign; hoisting brow lets LLVM
    /// keep four f32 values in NEON registers and emit fmla.4s.
    #[inline(always)]
    pub fn muladd_assign(&mut self, a: &Self, b: &Self) {
        for k in 0..4 {
            let b_row = [b.get(k, 0), b.get(k, 1), b.get(k, 2), b.get(k, 3)];
            for i in 0..4 {
                let aik = a.get(i, k);
                self.data[i * 4]     += aik * b_row[0];
                self.data[i * 4 + 1] += aik * b_row[1];
                self.data[i * 4 + 2] += aik * b_row[2];
                self.data[i * 4 + 3] += aik * b_row[3];
            }
        }
    }

    // ── row swaps ─────────────────────────────────────────────────────────

    /// Swap rows `r1` and `r2` within this block.
    #[inline(always)]
    pub fn swap_rows(&mut self, r1: usize, r2: usize) {
        if r1 == r2 { return; }
        for c in 0..4 {
            self.data.swap(r1 * 4 + c, r2 * 4 + c);
        }
    }

    /// Swap row `r1` of `self` with row `r2` of `other` (two distinct blocks).
    #[inline(always)]
    pub fn swap_rows_with(&mut self, r1: usize, other: &mut Self, r2: usize) {
        for c in 0..4 {
            let tmp = self.data[r1 * 4 + c];
            self.data[r1 * 4 + c]  = other.data[r2 * 4 + c];
            other.data[r2 * 4 + c] = tmp;
        }
    }
}

// ────────────────────────────────────────────────────────────────────────────
// Matrix<N, GRID> — N×N matrix stored as a GRID-length array of Block
// ────────────────────────────────────────────────────────────────────────────

/// N×N matrix stored as a flat array of `GRID` cache-line-aligned 4×4 blocks.
///
/// `GRID` must equal `((n + 4 - 1) / 4)^2`.  The [`create_mat!`](crate::create_mat) macro enforces
/// this by computing both values from the same literal.
///
/// Block (br, bc) is at index `br * 4 + bc`.
#[repr(align(64))]
#[derive(Clone, Copy)]
pub struct GridMatrix<const N: usize, const GRID: usize> {
    pub blocks: [Block; GRID],
}

impl<const N: usize, const GRID: usize> core::fmt::Debug for GridMatrix<N, GRID> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        writeln!(f, "Matrix<{N}x{N}> with {GRID} blocks")?;
        for i in 0..N {
            write!(f, "  │")?;
            for j in 0..N { write!(f, "{:6.2}", self.get(i, j))? }
            writeln!(f, "  │")?;
        }
        Ok(())
    }
}

impl<const N: usize, const GRID: usize> core::ops::Mul<Self> for GridMatrix<N, GRID> {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let mut out = Self::ZERO;
        for i in 0..4 {
            for k in 0..4 {
                // Copy A[i,k] into a local so the compiler knows it is
                // invariant across the j-loop — eliminates aliasing-driven
                // reloads that would otherwise appear in the inner loop.
                let aik: Block = *self.block(i, k);
                for j in 0..4 {
                    out.block_mut(i, j).muladd_assign(&aik, rhs.block(k, j));
                }
            }
        }
        out
    }
}

// ────────────────────────────────────────────────────────────────────────────
// GridMatrix × Vector<N>
// ────────────────────────────────────────────────────────────────────────────
//
// Strategy: unpack the vector into 4-element blocks that mirror the matrix
// block columns, then for each block-row accumulate a 4-element partial sum
// across all block-columns, and finally write only the N real elements back.
//
// This avoids scalar element-by-element access through the block index
// arithmetic (i/4, i%4) in the hot loop.  Instead:
//   - v_block[bc]  is a [f32; 4] loaded once per bc                (read-only)
//   - acc          is a [f32; 4] accumulator kept in registers      (write)
//   - each inner step is 4 independent fmla chains                  (NEON-friendly)

impl<const N: usize, const GRID: usize> core::ops::Mul<VecF32<N>> for GridMatrix<N, GRID> {
    type Output = VecF32<N>;

    fn mul(self, rhs: VecF32<N>) -> VecF32<N> {
        // Pack the vector into block-column tiles.
        // Padding elements (for N that isn't a multiple of 4) stay 0.
        let mut v_blocks = [[0f32; 4]; /* TILES */ 8]; // 8 ≥ ceil(20,4)/4 = 5
        // (A fixed-size stack array avoids heap allocation; 8 tiles covers
        //  all four concrete sizes: 8→2, 10→3, 11→3, 20→5.)
        for bc in 0..4 {
            let base = bc * 4;
            for lane in 0..4 {
                let gi = base + lane;
                v_blocks[bc][lane] = if gi < N { rhs.data[gi] } else { 0.0 };
            }
        }

        let mut out = VecF32::ZERO;

        for i in 0..4 {
            // 4-wide accumulator for output block-row i.
            let mut acc = [0f32; 4];

            for k in 0..4 {
                // Load the block and the matching vector tile once.
                let blk = self.block(i, k);
                let vk  = v_blocks[k];

                // 4×4 block × 4-vector: unrolled across 4 rows of the block.
                // Each row dot-products with vk — 4 independent fmla chains.
                for row in 0..4 {
                    acc[row] += blk.get(row, 0) * vk[0]
                              + blk.get(row, 1) * vk[1]
                              + blk.get(row, 2) * vk[2]
                              + blk.get(row, 3) * vk[3];
                }
            }

            // Write the accumulator back, skipping padding rows.
            let base = i * 4;
            for lane in 0..4 {
                let gi = base + lane;
                if gi < N {
                    out.data[gi] = acc[lane];
                }
            }
        }

        out
    }
}

impl<const N: usize, const GRID: usize> GridMatrix<N, GRID> {
    pub const TILES: usize = num_tiles(N);

    pub const ZERO: Self = Self { blocks: [Block::ZERO; GRID] };

    pub const IDENTITY: Self = {
        let mut m = Self::ZERO;
        let mut i = 0;
        while i < 4 {
            m.blocks[i * 4 + i] = Block::IDENTITY;
            i += 4
        };
        m
    };

    
    pub fn identity() -> Self {
        let mut m = Self::ZERO;
        for t in 0..Self::TILES {
            *m.block_mut(t, t) = Block::IDENTITY;
        }
        m
    }

    /// Build from a flat row-major slice of exactly N×N `f32` values.
    ///
    /// Panics in debug mode if `data.len() != N * N`.
    pub fn from_flat(data: &[f32]) -> Self {
        debug_assert_eq!(data.len(), N * N, "from_flat: expected N*N elements");
        let mut m = Self::ZERO;
        for i in 0..N {
            for j in 0..N {
                m.set(i, j, data[i * N + j]);
            }
        }
        m
    }

    /// Export to a `Vec<f32>` in flat row-major order (length N×N).
    pub fn to_flat_vec(&self) -> Vec<f32> {
        let mut out = std::vec![0f32; N * N];
        for i in 0..N {
            for j in 0..N {
                out[i * N + j] = self.get(i, j);
            }
        }
        out
    }

    // ─── block access ───

    #[inline(always)]
    pub fn block(&self, br: usize, bc: usize) -> &Block {
        // SAFETY: br, bc < 4 at all call sites.
        unsafe { self.blocks.get_unchecked(br * Self::TILES + bc) }
    }

    #[inline(always)]
    pub fn block_mut(&mut self, br: usize, bc: usize) -> &mut Block {
        // SAFETY: br, bc < 4 at all call sites.
        unsafe { self.blocks.get_unchecked_mut(br * Self::TILES + bc) }
    }

    // ─── element access ───

    #[inline(always)]
    pub fn get(&self, i: usize, j: usize) -> f32 {
        self.block(i / 4, j / 4).get(i % 4, j % 4)
    }

    #[inline(always)]
    pub fn set(&mut self, i: usize, j: usize, val: f32) {
        *self.block_mut(i / 4, j / 4).get_mut(i % 4, j % 4) = val;
    }

    // ─── row swaps ───

    /// Swap full logical rows `r1` and `r2` across all block-columns.
    pub fn swap_rows(&mut self, r1: usize, r2: usize) {
        if r1 == r2 { return; }
        let (br1, lr1) = (r1 / 4, r1 % 4);
        let (br2, lr2) = (r2 / 4, r2 % 4);
        let tiles = Self::TILES;

        if br1 == br2 {
            // Same block-row — swap within each block in that row.
            for bc in 0..tiles {
                self.block_mut(br1, bc).swap_rows(lr1, lr2);
            }
        } else {
            // Different block-rows — use raw pointers to split the borrow.
            for bc in 0..tiles {
                let i1 = br1 * tiles + bc;
                let i2 = br2 * tiles + bc;
                // SAFETY: i1 ≠ i2 because br1 ≠ br2.
                unsafe {
                    let p1 = self.blocks.get_unchecked_mut(i1) as *mut Block;
                    let p2 = self.blocks.get_unchecked_mut(i2) as *mut Block;
                    (*p1).swap_rows_with(lr1, &mut *p2, lr2);
                }
            }
        }
    }

    pub fn lu_decompose(&self) -> LUDecomp<N, GRID> {
        LUDecomp::new(self)
    }
}

// ────────────────────────────────────────────────────────────────────────────
// LU result
// ────────────────────────────────────────────────────────────────────────────

/// Output of `lu_decompose`.
///
/// Satisfies `P * src ≈ L * U` where `P` is the permutation encoded by
/// `perm`: `perm[i] = k` means row `i` of the original matrix ended up at
/// row `k` after pivoting.
pub struct LUDecomp<const N: usize, const GRID: usize> {
    pub l: GridMatrix<N, GRID>,
    pub u: GridMatrix<N, GRID>,
    /// `perm[i]` = which original row now occupies position `i`.
    pub perm: [usize; N],
}

// ────────────────────────────────────────────────────────────────────────────
// Block-level triangular solves (private)
// ────────────────────────────────────────────────────────────────────────────

/// Forward substitution: solve `L * X = B` for X in-place.
///
/// `l_blk` is the unit-lower-triangular 4×4 factor (diagonal = 1, not stored
/// explicitly; the below-diagonal entries hold the multipliers).
/// `target` holds B on entry, X on exit.  Operates column by column.
///
/// Used in Step 2 to update U blocks to the right of the diagonal.
#[inline]
fn trsm_left_lower(l_blk: &Block, target: &mut Block) {
    for j in 0..4 {
        for k in 0..4 {
            let tkj = target.get(k, j);
            for i in k + 1..4 {
                *target.get_mut(i, j) -= l_blk.get(i, k) * tkj;
            }
        }
    }
}

/// Back substitution: solve `X * U = B` for X in-place.
///
/// `u_blk` is the 4×4 upper-triangular factor (diagonal explicitly stored).
/// `target` holds B on entry, X on exit.  Operates row by row.
/// Uses the reciprocal trick: one division per diagonal element, then
/// multiplications for the rest of the row.
///
/// Used in Step 3 to update L blocks below the diagonal.
#[inline]
fn trsm_right_upper(u_blk: &Block, target: &mut Block) {
    for i in 0..4 {
        for k in 0..4 {
            let inv_ukk = 1.0 / u_blk.get(k, k);
            let tik = target.get(i, k) * inv_ukk;
            *target.get_mut(i, k) = tik;
            for j in k + 1..4 {
                *target.get_mut(i, j) -= tik * u_blk.get(k, j);
            }
        }
    }
}

// ────────────────────────────────────────────────────────────────────────────
// lu_decompose — blocked right-looking LU with partial pivoting
// ────────────────────────────────────────────────────────────────────────────

impl<const N: usize, const GRID: usize> LUDecomp<N, GRID> {
    /// Blocked LU decomposition with partial pivoting.
    ///
    /// # Algorithm
    ///
    /// Right-looking blocked Gaussian elimination.  For tile-column `k`:
    ///
    /// 1. **Panel** — factor the diagonal block `A[k,k]` with partial pivoting,
    ///    applying every row swap across the full matrix immediately.
    /// 2. **Row update** — solve `L[k,k] * U[k,j] = A[k,j]` for `j > k`
    ///    (forward substitution → fills U block-row k).
    /// 3. **Column update** — solve `L[i,k] * U[k,k] = A[i,k]` for `i > k`
    ///    (back substitution → fills L block-column k).
    /// 4. **Schur complement** — `A[i,j] -= A[i,k] * A[k,j]` for `i,j > k`
    ///    (hot path — each update is `Block::mulsub_assign`).
    ///
    /// # Reciprocal trick
    ///
    /// In the panel and in `trsm_right_upper`, each pivot column is handled with
    /// one `fdiv` followed by multiplications, rather than one `fdiv` per element.
    pub fn new(src: &GridMatrix<N, GRID>) -> Self {
        let tiles = GridMatrix::<N, GRID>::TILES;
        // In-place working copy (LAPACK-style: lower triangle → L multipliers,
        // upper triangle + diagonal → U).
        let mut a = *src;
        // perm[i] = original row now at position i; starts as identity.
        let mut perm: [usize; N] = core::array::from_fn(|i| i);

        for k in 0..tiles {
            let row_base = k * 4; // first logical row of tile-row k

            // ─── Step 1: panel factorisation with partial pivoting ───
            //
            // Work on a detached copy of the diagonal block so that
            // `a.swap_rows` (which touches all block-columns) can be called
            // freely without conflicting borrows.  Write the result back once.
            {
                let mut diag = *a.block(k, k);

                for step in 0..4 {
                    let global_row = row_base + step;
                    if global_row >= N { break; } // past the real matrix

                    // Find the largest-magnitude pivot in column `step`
                    // among rows step..4 (clamped to N).
                    let mut max_abs   = diag.get(step, step).abs();
                    let mut pivot_row = step;
                    for i in step + 1..4 {
                        if row_base + i >= N { break; }
                        let v = diag.get(i, step).abs();
                        if v > max_abs {
                            max_abs   = v;
                            pivot_row = i;
                        }
                    }

                    // Apply the row swap — globally in `a` and in `perm`,
                    // and in the local `diag` copy.
                    if pivot_row != step {
                        let gr1 = row_base + step;
                        let gr2 = row_base + pivot_row;
                        a.swap_rows(gr1, gr2);
                        perm.swap(gr1, gr2);
                        diag.swap_rows(step, pivot_row);
                    }

                    // Compute multipliers via reciprocal (one fdiv per step,
                    // not one per element).
                    let pivot = diag.get(step, step);
                    if pivot == 0.0 { continue; } // singular column — skip
                    let inv_pivot = 1.0 / pivot;

                    for i in step + 1..4 {
                        if row_base + i >= N { break; }
                        let m = diag.get(i, step) * inv_pivot;
                        *diag.get_mut(i, step) = m; // store multiplier (L part)
                        // Update remaining entries within the panel.
                        for j in step + 1..4 {
                            let u = diag.get(step, j);
                            *diag.get_mut(i, j) -= m * u;
                        }
                    }
                }

                *a.block_mut(k, k) = diag; // write back
            }

            // ─── Step 2: update U block-row (to the right of diagonal) ───
            //
            // For j > k: solve  L[k,k] * U[k,j] = A[k,j]
            for j in k + 1..tiles {
                let diag_idx = k * tiles + k;
                let tgt_idx  = k * tiles + j;
                // SAFETY: diag_idx ≠ tgt_idx because j > k.
                unsafe {
                    let d = a.blocks.get_unchecked(diag_idx)    as *const Block;
                    let t = a.blocks.get_unchecked_mut(tgt_idx) as *mut   Block;
                    trsm_left_lower(&*d, &mut *t);
                }
            }

            // ─── Step 3: update L block-column (below diagonal) ───
            //
            // For i > k: solve  L[i,k] * U[k,k] = A[i,k]
            for i in k + 1..tiles {
                let diag_idx = k * tiles + k;
                let tgt_idx  = i * tiles + k;
                // SAFETY: diag_idx ≠ tgt_idx because i > k.
                unsafe {
                    let d = a.blocks.get_unchecked(diag_idx)    as *const Block;
                    let t = a.blocks.get_unchecked_mut(tgt_idx) as *mut   Block;
                    trsm_right_upper(&*d, &mut *t);
                }
            }

            // ─── Step 4: Schur complement (hot path) ───
            //
            // A[i,j] -= A[i,k] * A[k,j]  for all i,j > k.
            //
            // Copy A[i,k] into a local variable before the j-loop so the
            // compiler knows it is read-only during the mulsub_assign call
            // (eliminates the aliasing-conserved reloads visible in the old asm).
            for i in k + 1..tiles {
                let ik_idx = i * tiles + k;
                // SAFETY: we only read this block during the j-loop below.
                let aik: Block = unsafe { *a.blocks.get_unchecked(ik_idx) };

                for j in k + 1..tiles {
                    let kj_idx = k * tiles + j;
                    let ij_idx = i * tiles + j;
                    // SAFETY:
                    //   kj_idx: row k,  col j  — distinct from ij (row i > k)
                    //   ij_idx: row i,  col j  — distinct from kj (row i > k)
                    //   aik is a local copy    — no aliasing with either index
                    unsafe {
                        let akj = a.blocks.get_unchecked(kj_idx) as *const Block;
                        let aij = a.blocks.get_unchecked_mut(ij_idx);
                        aij.mulsub_assign(&aik, &*akj);
                    }
                }
            }
        }

        // ─── Extract L and U ───
        //
        // Strictly lower triangle → L  (diagonal stays 1 from identity())
        // Diagonal + upper triangle → U
        let mut l = GridMatrix::<N, GRID>::IDENTITY;
        let mut u = GridMatrix::<N, GRID>::ZERO;

        for i in 0..N {
            for j in 0..N {
                let v = a.get(i, j);
                if i > j {
                    l.set(i, j, v);
                } else {
                    u.set(i, j, v);
                }
            }
        }

        LUDecomp { l, u, perm }
    }
}

// ────────────────────────────────────────────────────────────────────────────
// Tests
// ────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // Naive O(N³) matmul — for verification only.
    fn matmul<const N: usize, const GRID: usize>(
        a: &GridMatrix<N, GRID>,
        b: &GridMatrix<N, GRID>,
    ) -> GridMatrix<N, GRID> {
        let mut c = GridMatrix::<N, GRID>::ZERO;
        for i in 0..N {
            for k in 0..N {
                let aik = a.get(i, k);
                if aik == 0.0 { continue; }
                for j in 0..N {
                    c.set(i, j, c.get(i, j) + aik * b.get(k, j));
                }
            }
        }
        c
    }

    // Build the N×N permutation matrix from a perm array.
    fn perm_matrix<const N: usize, const GRID: usize>(
        perm: &[usize; N],
    ) -> GridMatrix<N, GRID> {
        let mut p = GridMatrix::<N, GRID>::ZERO;
        for i in 0..N {
            p.set(i, perm[i], 1.0);
        }
        p
    }

    fn assert_close<const N: usize, const GRID: usize>(
        got:   &GridMatrix<N, GRID>,
        want:  &GridMatrix<N, GRID>,
        tol:   f32,
        label: &str,
    ) {
        for i in 0..N {
            for j in 0..N {
                let diff = (got.get(i, j) - want.get(i, j)).abs();
                assert!(
                    diff < tol,
                    "{label}: [{i}][{j}]  got={:.6}  want={:.6}  diff={:.2e}",
                    got.get(i, j), want.get(i, j), diff,
                );
            }
        }
    }

    /// Core correctness test.
    ///
    /// Builds a diagonally-dominant matrix, factors it, then checks:
    ///   1. `P * src ≈ L * U`
    ///   2. L is unit lower-triangular
    ///   3. U is upper-triangular
    fn run_test<const N: usize, const GRID: usize>(label: &str) {
        // Deterministic diagonally-dominant matrix → low condition number.
        let mut flat = std::vec![0f32; N * N];
        for i in 0..N {
            for j in 0..N {
                flat[i * N + j] = ((i * 7 + j * 3 + 1) as f32).sin() * 10.0
                    + if i == j { (N as f32) * 3.0 } else { 0.0 };
            }
        }

        let src = GridMatrix::<N, GRID>::from_flat(&flat);
        let lu  = src.lu_decompose();

        // 1. P * src ≈ L * U
        let lxu = matmul::<N, GRID>(&lu.l, &lu.u);
        let p   = perm_matrix::<N, GRID>(&lu.perm);
        let pxa = matmul::<N, GRID>(&p, &src);
        assert_close::<N, GRID>(&lxu, &pxa, 1e-3,
            &format!("{label}: P*A ≈ L*U"));

        // 2. L is unit lower-triangular.
        for i in 0..N {
            for j in 0..N {
                let v = lu.l.get(i, j);
                if i == j {
                    assert!((v - 1.0).abs() < 1e-5,
                        "{label}: L[{i}][{j}] = {v:.6}, expected 1.0");
                } else if j > i {
                    assert!(v.abs() < 1e-5,
                        "{label}: L[{i}][{j}] = {v:.6}, expected 0.0 (upper)");
                }
            }
        }

        // 3. U is upper-triangular.
        for i in 1..N {
            for j in 0..i {
                let v = lu.u.get(i, j);
                assert!(v.abs() < 1e-5,
                    "{label}: U[{i}][{j}] = {v:.6}, expected 0.0 (lower)");
            }
        }

        println!("{label}: OK");
    }

    #[test]
    fn test_8x8()   { run_test::<8,  { num_blocks(8) }>("8×8");   }
    #[test]
    fn test_10x10() { run_test::<10, { num_blocks(10) }>("10×10"); }
    #[test]
    fn test_11x11() { run_test::<11, { num_blocks(11) }>("11×11"); }
    #[test]
    fn test_20x20() { run_test::<20, { num_blocks(20) }>("20×20"); }
}
