use crate::utils::Container;
use crate::vector::VecF;

pub struct CSRMatrix<const ROW: usize, const COL: usize = ROW> {
    pub(crate) offsets: Box<[usize]>,
    // pub(crate) flat: Box<[usize]>,
    pub(crate) cols: Box<[usize]>,
    pub(crate) data: Box<[f64]>,
}

impl<const ROW: usize, const COL: usize> CSRMatrix<ROW, COL> {
    pub fn zero() -> Self {
        Self {
            offsets: Box::new([]),
            // flat: Box::new([]),
            cols: Box::new([]),
            data: Box::new([]),
        }
    }

    fn triplets_validity_check(triplets: &[(usize, usize, f64)]) -> Result<(), CSRError> {
        if triplets.len() > ROW * COL { return Err(CSRError::TooManyElements) }
        if triplets.iter()
            .any(|(row, col, _)| *row >= ROW || *col >= COL)
        {
            return Err(CSRError::OutOfBondIndex)
        }
        Ok(())
    }

    fn check_duplicates(triplets: &[(usize, usize, f64)]) -> Result<(), CSRError> {
        if triplets.windows(2).any(|w| (w[0].0, w[0].1) == (w[1].0, w[1].1)) {
            return Err(CSRError::DuplicateEntry)
        }

        Ok(())
    }

    pub fn from_triplets_slice(triplets: &[(usize, usize, f64)]) -> Result<Self, CSRError> {
        Self::from_triplets_vec(triplets.to_vec())
    }

    pub fn from_triplets_vec(mut triplets: Vec<(usize, usize, f64)>) -> Result<Self, CSRError> {
        Self::triplets_validity_check(&triplets)?;
        triplets.sort_by(|t1, t2| t1.0.cmp(&t2.0).then(t1.1.cmp(&t2.1)));
        Self::check_duplicates(&triplets)?;
        Ok(unsafe { Self::new_unchecked(&triplets) })
    }

    pub fn from_stamp(stamp: &[(usize, Option<usize>, f64)]) -> Result<Self, CSRError> {
        use std::collections::HashMap;

        let add = |hm: &mut HashMap<(usize, usize), f64>, idx: (usize, usize), val: f64| {
            hm.entry(idx).and_modify(|exist| *exist += val).or_insert(val);
        };

        let mut mapped_stamp = HashMap::<(usize, usize), f64>::new();
        for &(row, col, val) in stamp {
            add(&mut mapped_stamp, (row, row), val);
            if let Some(col) = col {
                if col == row { return Err(CSRError::InvalidStampNode) }
                add(&mut mapped_stamp, (col, col), val);
                add(&mut mapped_stamp, (row, col), -val);
                add(&mut mapped_stamp, (col, row), -val);
            }
        }
        mapped_stamp.retain(|_, v| *v != 0.0);
        let triplets = mapped_stamp
            .iter()
            .map(|(rc, &v)| (rc.0, rc.1, v))
            .collect();
        Self::from_triplets_vec(triplets)
    }

    #[inline]
    /// # Safety
    /// You have to ensure the triplets is valid & sorted
    pub unsafe fn new_unchecked(triplets: &[(usize, usize, f64)]) -> Self {
        let len = triplets.len();
        let mut offsets = vec![0; ROW + 1];
        let mut cols = Vec::with_capacity(len);
        // let mut flat = Vec::with_capacity(len);
        let mut data = Vec::with_capacity(len);
        let mut current_row = 0;
        for &(row, col, val) in triplets {
            while current_row < row {
                current_row += 1;
                offsets[current_row] = cols.len();
            }
            // flat.push(row * COL + col);
            cols.push(col);
            data.push(val);
        }
        while current_row < ROW {
            current_row += 1;
            offsets[current_row] = cols.len();
        }
        Self {
            offsets: offsets.into_boxed_slice(),
            // flat: flat.into_boxed_slice(),
            cols: cols.into_boxed_slice(),
            data: data.into_boxed_slice(),
        }
    }

    /// Container is either [`Matrix`](crate::matrix::Matrix) or [`HeapMatrix`](crate::heap::heap_matrix::HeapMatrix)
    pub fn from_dense<C: Container<ROW, COL>>(src: &C) -> Self {
        let mut offsets = vec![0; ROW + 1];
        let mut cols = Vec::new();
        // let mut flat = Vec::new();
        let mut data = Vec::new();

        for row in 0..ROW {
            offsets[row] = cols.len();
            let row_ptr = src.ptr(row * COL);
            for col in 0..COL {
                let val = unsafe { *row_ptr.add(col) };
                if val != 0.0 {
                    // flat.push(row * COL + col);
                    cols.push(col);
                    data.push(val);
                }
            }
        }

        offsets[ROW] = cols.len();

        Self {
            offsets: offsets.into_boxed_slice(),
            // flat: flat.into_boxed_slice(),
            cols: cols.into_boxed_slice(),
            data: data.into_boxed_slice(),
        }
    }

    #[inline]
    pub(crate) fn start_end(&self, row: usize) -> Option<(usize, usize)> {
        let start = *self.offsets.get(row)?;
        let end = *self.offsets.get(row + 1)?;
        Some((start, end))
    }

    #[inline]
    pub(crate) unsafe fn start_end_unchecked(&self, row: usize) -> (usize, usize) {
        unsafe {
            let start = *self.offsets.get_unchecked(row);
            let end = *self.offsets.get_unchecked(row + 1);
            (start, end)
        }
    }

    #[inline]
    pub(crate) fn index_checked(&self, row: usize, col: usize) -> Option<usize> {
        let (start, end) = self.start_end(row)?;
        let cols = self.cols.get(start..end)?;
        // use iter().position here because the matrix being used is mostly small (20x20-50x50)
        let pos = cols.iter().position(|c| *c == col)?;
        Some(start + pos)
    }

    #[inline]
    pub(crate) unsafe fn index_unchecked(&self, row: usize, col: usize) -> usize {
        unsafe {
            let (start, end) = self.start_end_unchecked(row);
            let cols = self.cols.get_unchecked(start..end);
            // use iter().position here because the matrix being used is mostly small (20x20-50x50)
            let pos = cols.iter().position(|c| *c == col).unwrap_unchecked();
            start + pos
        }
    }

    #[inline]
    pub fn get(&self, row: usize, col: usize) -> Option<f64> {
        let idx = self.index_checked(row, col)?;
        self.data.get(idx).copied()
    }

    #[inline]
    /// # Safety
    /// Make sure there's a contained value indexed at row & col, otherwise you'll get UB
    pub unsafe fn get_unchecked(&self, row: usize, col: usize) -> f64 {
        unsafe {
            let idx = self.index_unchecked(row, col);
            *self.data.get_unchecked(idx)
        }
    }

    #[inline]
    pub fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut f64> {
        let idx = self.index_checked(row, col)?;
        self.data.get_mut(idx)
    }

    #[inline]
    /// # Safety
    /// Make sure there's a contained value indexed at row & col, otherwise you'll get UB
    pub unsafe fn get_unchecked_mut(&mut self, row: usize, col: usize) -> &mut f64 {
        unsafe {
            let idx = self.index_unchecked(row, col);
            self.data.get_unchecked_mut(idx)
        }
    }

    pub fn copy_to_container<C: Container<ROW, COL>>(&self, dst: &mut C) {
        for row in 0..ROW {
            unsafe {
                let (start, end) = self.start_end_unchecked(row);
                for i in start..end {
                    let col = *self.cols.get_unchecked(i);
                    let val = *self.data.get_unchecked(i);
                    *dst.ptr_mut(row * COL + col) = val;
                }
            }
        }
    }

    pub fn to_dense<C: Container<ROW, COL>>(&self) -> C {
        let mut dense = C::zero();
        self.copy_to_container(&mut dense);
        dense
    }

    pub fn mat_vec_mul(&self, rhs: &VecF<COL>, dst: &mut VecF<ROW>) {
        for row in 0..ROW {
            unsafe {
                let (start, end) = self.start_end_unchecked(row);
                let mut acc = 0.0;
                for i in start..end {
                    let col = *self.cols.get_unchecked(i);
                    let val = *self.data.get_unchecked(i);
                    acc = rhs[col].mul_add(val, acc);
                }
                dst[row] = acc;
            }
        }
    }

    #[inline]
    pub fn mat_add_into<RHS, DST>(&self, rhs: &RHS, dst: &mut DST)
    where
        RHS: Container<ROW, COL>,
        DST: Container<ROW, COL>,
    {
        dst.copy_from_container(rhs);
        for row in 0..ROW {
            unsafe {
                let row_offset = row * COL;
                let (start, end) = self.start_end_unchecked(row);
                for i in start..end {
                    let col = *self.cols.get_unchecked(i);
                    let val = *self.data.get_unchecked(i);
                    dst[row_offset + col] += val;
                }
            }
        }
    }
}

// =============================================================================
// Builder
// =============================================================================

pub struct CSRBuilder<const ROW: usize, const COL: usize = ROW> {
    triplets: Vec<(usize, usize, f64)>,
}

impl<const ROW: usize, const COL: usize> CSRBuilder<ROW, COL> {
    pub fn new() -> Self {
        Self {
            triplets: Vec::new(),
        }
    }

    pub fn add(&mut self, row: usize, col: usize) {
        self.triplets.push((row, col, 0.0));
    }

    pub fn add_value(&mut self, row: usize, col: usize, val: f64) {
        self.triplets.push((row, col, val));
    }

    pub fn build(self) -> Result<CSRMatrix<ROW, COL>, CSRError> {
        CSRMatrix::from_triplets_vec(self.triplets)
    }
}

// =============================================================================
// Utils
// =============================================================================

impl<const ROW: usize, const COL: usize> PartialEq for CSRMatrix<ROW, COL> {
    fn eq(&self, other: &Self) -> bool {
        self.offsets.eq(&other.offsets)
        && self.cols.eq(&other.cols)
        && self.data.eq(&other.data)
    }
}

impl<const ROW: usize, const COL: usize> core::ops::Index<(usize, usize)> for CSRMatrix<ROW, COL> {
    type Output = f64;
    fn index(&self, index: (usize, usize)) -> &Self::Output {
        unsafe {
            let start = *self.offsets.get_unchecked(index.0);
            self.data.get_unchecked(start + index.1)
        }
    }
}

impl<const ROW: usize, const COL: usize> core::ops::IndexMut<(usize, usize)> for CSRMatrix<ROW, COL> {
    fn index_mut(&mut self, index: (usize, usize)) -> &mut Self::Output {
        unsafe {
            let start = *self.offsets.get_unchecked(index.0);
            self.data.get_unchecked_mut(start + index.1)
        }
    }
}

impl<const ROW: usize, const COL: usize> core::fmt::Debug for CSRMatrix<ROW, COL> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct(format!("CSRMatrix<{ROW}x{COL}>").as_str())
            .field("offsets", &self.offsets)
            .field("cols", &self.cols)
            .field("data", &self.data)
            .field("offsets_len", &self.offsets.len())
            .field("cols_len", &self.cols.len())
            .field("data_len", &self.data.len())
            .finish()
    }
}

// =============================================================================
// Errors
// =============================================================================

#[derive(Debug)]
pub enum CSRError {
    OutOfBondIndex,
    DuplicateEntry,
    TooManyElements,
    InvalidStampNode,
}

impl core::fmt::Display for CSRError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl core::error::Error for CSRError {}

// =============================================================================
// Test
// =============================================================================

#[cfg(test)]
mod sparse_test {
    use super::*;

    #[test]
    fn debug_matrix() {
        let sparse = CSRMatrix::<3, 3>::from_triplets_slice(&[
            (0, 2, 3.0),
            (2, 0, 7.0),
            (0, 0, 1.0),
            (2, 2, 9.0),
            (0, 1, 2.0),
        ]);

        assert!(sparse.is_ok());
        let sparse = sparse.unwrap();
        println!("{sparse:?}");

        let dense1 = sparse.to_dense::<crate::heap::matrix::HeapMatrix<3, 3>>();
        let dense2 = sparse.to_dense::<crate::stack::matrix::Matrix<9, 3, 3>>();

        let slice1 = dense1.as_slice();
        let slice2 = dense2.as_slice();
        assert_eq!(slice1, slice2);

        println!("{dense1:?}");
        println!("{dense2:?}");

        let sparse2 = CSRMatrix::from_dense(&dense1);
        assert_eq!(sparse, sparse2);
        println!("{sparse2:?}");
    }

    #[test]
    fn matmul() {
        let sparse = unsafe { CSRMatrix::<3, 3>::new_unchecked(&[
            (0, 0, 1.0),
            (0, 1, 2.0),
            (0, 2, 3.0),
            (1, 1, 5.0),
            (2, 2, 9.0)
        ])};

        let rhs = VecF::new([2.0, 2.0, 2.0]);
        let mut dst1 = VecF::zero();
        sparse.mat_vec_mul(&rhs, &mut dst1);

        let dense = sparse.to_dense::<crate::heap::matrix::HeapMatrix<3, 3>>();
        let mut dst2 = VecF::zero();
        dense.mat_vec_mul_into(&rhs, &mut dst2);

        assert_eq!(dst1, dst2);

        println!("{dst1:?}");
        println!("{dst2:?}");
    }

    #[test]
    fn mat_add() {
        let sparse = unsafe { CSRMatrix::<3, 3>::new_unchecked(&[
            (0, 0, 1.0),
            (0, 1, 2.0),
            (0, 2, 3.0),
            (1, 1, 5.0),
            (2, 2, 9.0)
        ])};

        let rhs = crate::heap::matrix::HeapMatrix::zero();
        let mut dst = crate::heap::matrix::HeapMatrix::zero();
        sparse.mat_add_into(&rhs, &mut dst);
        let dense = sparse.to_dense::<crate::heap::matrix::HeapMatrix<3>>();
        assert_eq!(dense, dst);
        println!("{dense:?}");
        println!("{dst:?}");
    }

    #[test]
    fn accessor() {
        let sparse = unsafe { CSRMatrix::<3, 3>::new_unchecked(&[
            (0, 0, 1.0),
            (0, 1, 2.0),
            (1, 0, 4.0),
            (1, 1, 5.0),
            (1, 2, 6.0),
            (2, 2, 9.0),
        ])};

        let val = sparse.get(1, 1);
        assert!(val.is_some_and(|val| val == 5.0));
        println!("{val:?}");
    }

    #[test]
    fn stamp() {
        let sparse = CSRMatrix::<3, 3>::from_stamp(&[
            (0, None,    1.0),
            (0, Some(2), 2.0),
            (1, Some(0), 4.0),
            (1, None,    6.0),
        ]);

        assert!(sparse.is_ok());
        println!("{sparse:?}");
        let dense = sparse.unwrap().to_dense::<crate::heap::matrix::HeapMatrix<3>>();
        println!("{dense:?}");
    }
}
