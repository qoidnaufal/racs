use std::collections::HashMap;
use crate::heap::heap_matrix::HeapMatrix;
use crate::matrix::Matrix;

pub struct CscMatrix<const ROW: usize, const COL: usize = ROW> {
    pub data: Box<[f64]>,
    pub rows: Box<[usize]>,
    pub cols: Box<[usize]>,
}

impl<const ROW: usize, const COL: usize> core::fmt::Debug for CscMatrix<ROW, COL> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        writeln!(f, "CscMatrix {{")?;
        writeln!(f, "    data: {:?}", self.data)?;
        writeln!(f, "    rows: {:?}", self.rows)?;
        writeln!(f, "    cols: {:?}", self.cols)?;
        writeln!(f, "}}")
    }
}

impl<const ROW: usize, const COL: usize> CscMatrix<ROW, COL> {
    pub fn new(stamps: &[(usize, Option<usize>, f64)]) -> Self {
        let mut acc = StampAccumulator::new();
        for &stamp in stamps {
            acc.add_stamp(stamp);
        }
        acc.to_csc()
    }

    pub fn from_triplets(triplets: &[(usize, usize, f64)]) -> Self {
        let mut cols: Vec<Vec<(usize, f64)>> = vec![Vec::new(); COL];
        for &(r, c, v) in triplets {
            cols[c].push((r, v));
        }
 
        let mut col_ptr = vec![0usize; COL + 1];
        let mut row_idx = Vec::new();
        let mut values = Vec::new();
 
        for (c, col) in cols.iter_mut().enumerate() {
            col.sort_by_key(|&(r, _)| r);
            col_ptr[c] = row_idx.len();
            for &(r, v) in col.iter() {
                row_idx.push(r);
                values.push(v);
            }
        }
        col_ptr[COL] = row_idx.len();
 
        CscMatrix {
            cols: col_ptr.into_boxed_slice(),
            rows: row_idx.into_boxed_slice(),
            data: values.into_boxed_slice(),
        }
    }

    fn dense_column(&self, j: usize) -> [f64; ROW] {
        let mut col = [0f64; ROW];
        for idx in self.cols[j]..self.cols[j + 1] {
            col[self.rows[idx]] = self.data[idx];
        }
        col
    }

    fn from_sparse_columns(cols: Vec<HashMap<usize, f64>>) -> Self {
        let mut col_ptr = vec![0usize; COL + 1];
        let mut row_idx = Vec::new();
        let mut values = Vec::new();
 
        for (c, col) in cols.into_iter().enumerate() {
            col_ptr[c] = row_idx.len();
            let mut entries: Vec<(usize, f64)> = col.into_iter().collect();
            entries.sort_by_key(|&(r, _)| r);
            for (r, v) in entries {
                if v.abs() > 1e-14 {
                    row_idx.push(r);
                    values.push(v);
                }
            }
        }
        col_ptr[COL] = row_idx.len();
 
        Self {
            data: values.into_boxed_slice(),
            cols: col_ptr.into_boxed_slice(),
            rows: row_idx.into_boxed_slice(),
        }
    }

    pub fn copy_to_heap_matrix(&self, m: &mut HeapMatrix<ROW, COL>) {
        for j in 0..COL {
            for idx in self.cols[j]..self.cols[j + 1] {
                m[self.rows[idx] * COL + j] = self.data[idx];
            }
        }
    }

    pub fn copy_to_matrix<const LEN: usize>(&self, m: &mut Matrix<LEN, ROW, COL>) {
        debug_assert_eq!(LEN, ROW * COL);
        for j in 0..COL {
            for idx in self.cols[j]..self.cols[j + 1] {
                m[self.rows[idx] * COL + j] = self.data[idx];
            }
        }
    }
}

struct StampAccumulator {
    data: Vec<f64>,
    rows: Vec<usize>,
    cols: Vec<usize>,
    index: HashMap<(usize, usize), usize>,
}
 
impl StampAccumulator {
    fn new() -> Self {
        Self {
            data: Vec::new(),
            rows: Vec::new(),
            cols: Vec::new(),
            index: HashMap::new(),
        }
    }
 
    fn insert(&mut self, row: usize, col: usize, value: f64) {
        if let Some(&pos) = self.index.get(&(row, col)) {
            self.data[pos] += value;
        } else {
            self.index.insert((row, col), self.data.len());
            self.data.push(value);
            self.rows.push(row);
            self.cols.push(col);
        }
    }
 
    fn add_stamp(&mut self, stamp: (usize, Option<usize>, f64)) {
        match stamp.1 {
            None => self.insert(stamp.0, stamp.0, stamp.2),
            Some(col) => {
                let (p, q) = (stamp.0, col);
                self.insert(p, p, stamp.2);
                self.insert(p, q, -stamp.2);
                self.insert(q, p, -stamp.2);
                self.insert(q, q, stamp.2);
            }
        }
    }
 
    fn to_csc<const ROW: usize, const COL: usize>(&self) -> CscMatrix<ROW, COL> {
        let triplets: Vec<(usize, usize, f64)> = self
            .rows
            .iter()
            .zip(self.cols.iter())
            .zip(self.data.iter())
            .map(|((&r, &c), &v)| (r, c, v))
            .collect();
        CscMatrix::from_triplets(&triplets)
    }
}

pub struct LuFactorization<const N: usize> {
    l: CscMatrix<N>,
    u: CscMatrix<N>,
    /// `perm[i]` = the original row of `A` that ended up in row `i` of `P*A`.
    perm: [usize; N],
}
 
/// Swap the entries for rows `r1` and `r2` inside a sparse column map.
fn swap_row(map: &mut HashMap<usize, f64>, r1: usize, r2: usize) {
    let v1 = map.remove(&r1);
    let v2 = map.remove(&r2);
    if let Some(v) = v2 {
        map.insert(r1, v);
    }
    if let Some(v) = v1 {
        map.insert(r2, v);
    }
}
 
impl<const N: usize> LuFactorization<N> {
    pub fn factorize(a: &CscMatrix<N>) -> Self {
        let mut perm: [usize; N] = core::array::from_fn(|i| i);
        let mut l_cols: Vec<HashMap<usize, f64>> = vec![HashMap::new(); N];
        let mut u_cols: Vec<HashMap<usize, f64>> = vec![HashMap::new(); N];
 
        for k in 0..N {
            // Gather column k of A into a dense work vector, in the row
            // order defined by the pivoting done so far.
            let a_col = a.dense_column(k);
            let mut x = [0f64; N];
            for i in 0..N {
                x[i] = a_col[perm[i]];
            }
 
            // Sparse forward-substitution / Schur-complement update:
            // only visits rows that L's previous columns actually touch.
            for j in 0..k {
                let xj = x[j];
                if xj != 0.0 {
                    for (&row, &val) in l_cols[j].iter() {
                        if row > j {
                            x[row] -= val * xj;
                        }
                    }
                }
            }
 
            // Partial pivoting: pick the largest-magnitude candidate.
            let mut piv = k;
            let mut best = x[k].abs();
            for i in (k + 1)..N {
                if x[i].abs() > best {
                    best = x[i].abs();
                    piv = i;
                }
            }
            if best < 1e-13 {
                panic!("matrix is singular to working precision");
            }
            if piv != k {
                x.swap(k, piv);
                perm.swap(k, piv);
                // Propagate the row swap into every L column built so far.
                for j in 0..k {
                    swap_row(&mut l_cols[j], k, piv);
                }
            }
 
            // Column k of U: rows 0..=k.
            for (i, &xi) in x.iter().enumerate().take(k + 1) {
                if xi != 0.0 {
                    u_cols[k].insert(i, xi);
                }
            }
 
            // Column k of L: unit diagonal + scaled entries below it.
            let ukk = x[k];
            l_cols[k].insert(k, 1.0);
            for (i, &xi) in x.iter().enumerate().skip(k + 1) {
                if xi != 0.0 {
                    l_cols[k].insert(i, xi / ukk);
                }
            }
        }
 
        LuFactorization {
            l: CscMatrix::from_sparse_columns(l_cols),
            u: CscMatrix::from_sparse_columns(u_cols),
            perm,
        }
    }

    /// Solve `A x = b` using the precomputed `P A = L U` factorization.
    pub fn solve(&self, b: &[f64]) -> Vec<f64> {
        let n = self.perm.len();
 
        // Apply the row permutation: b' = P b.
        let mut x: Vec<f64> = self.perm.iter().map(|&p| b[p]).collect();
 
        // Forward substitution: L y = b'  (L is unit lower triangular).
        for j in 0..n {
            let xj = x[j];
            if xj != 0.0 {
                for idx in self.l.cols[j]..self.l.cols[j + 1] {
                    let row = self.l.rows[idx];
                    if row > j {
                        x[row] -= self.l.data[idx] * xj;
                    }
                }
            }
        }
 
        // Back substitution: U x = y.
        for j in (0..n).rev() {
            let mut diag = 0.0;
            for idx in self.u.cols[j]..self.u.cols[j + 1] {
                if self.u.rows[idx] == j {
                    diag = self.u.data[idx];
                }
            }
            x[j] /= diag;
            let xj = x[j];
            if xj != 0.0 {
                for idx in self.u.cols[j]..self.u.cols[j + 1] {
                    let row = self.u.rows[idx];
                    if row < j {
                        x[row] -= self.u.data[idx] * xj;
                    }
                }
            }
        }
        x
    }
}

#[cfg(test)]
mod sparse_test {
    use super::*;

    #[test]
    fn csc() {
        let m = CscMatrix::<5, 5>::new(&[
            (0, Some(3), 1.0),
            (1, Some(2), 2.0),
            (2, Some(4), 3.0),
            (0, None, 7.0),
        ]);

        println!("{m:?}");

        let mut d = HeapMatrix::zero();
        m.copy_to_heap_matrix(&mut d);

        println!("{d:?}");

        let mut d2: Matrix<25, 5, 5> = Matrix::ZERO;
        m.copy_to_matrix(&mut d2);

        println!("{d2:?}");
    }
}
