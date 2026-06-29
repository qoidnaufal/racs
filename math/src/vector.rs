#[repr(align(32))]
#[derive(Clone, Copy)]
pub struct VecF<const N: usize> {
    pub data: [f64; N]
}

impl<const N: usize> Default for VecF<N> {
    fn default() -> Self {
        Self::ZERO
    }
}

impl<const N: usize> VecF<N> {
    pub const ZERO: Self = Self { data: [0f64; N] };

    #[inline(always)]
    pub fn ptr(&self, offset: usize) -> *const f64 {
        unsafe { self.data.as_ptr().add(offset) }
    }

    #[inline(always)]
    pub fn ptr_mut(&mut self, offset: usize) -> *mut f64 {
        unsafe { self.data.as_mut_ptr().add(offset) }
    }

    pub const fn swap(&mut self, a: usize, b: usize) {
        self.data.swap(a, b)
    }

    pub fn map<R>(&self, f: impl FnMut(f64) -> R) -> [R; N] {
        self.data.map(f)
    }

    pub fn iter(&self) -> Iter<'_, f64, N> {
        Iter {
            data: self.data.as_ptr(),
            count: 0,
            marker: core::marker::PhantomData,
        }
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, f64, N> {
        IterMut {
            data: self.data.as_mut_ptr(),
            count: 0,
            marker: core::marker::PhantomData,
        }
    }

    pub fn chunks_exact(&self, size: usize) -> core::slice::ChunksExact<'_, f64> {
        self.data.chunks_exact(size)
    }

    pub fn chunks_exact_mut(&mut self, size: usize) -> core::slice::ChunksExactMut<'_, f64> {
        self.data.chunks_exact_mut(size)
    }

    pub fn scalar_mul(&self, rhs: f64) -> Self {
        let mut out = Self::ZERO;
        out.iter_mut()
            .zip(&self.data)
            .for_each(|(val, src)| *val = src * rhs);
        out
    }
}

impl<const N: usize> PartialEq for VecF<N> {
    fn eq(&self, other: &Self) -> bool {
        self.data == other.data
    }
}

// =============================================================================
// Arithmetic
// =============================================================================

impl<const N: usize> core::ops::Mul<Self> for VecF<N> {
    type Output = f64;

    fn mul(self, rhs: Self) -> Self::Output {
        self.iter().zip(&rhs).map(|(a, b)| a * b).sum()
    }
}

impl<const N: usize> core::ops::Mul<VecF<N>> for &VecF<N> {
    type Output = f64;

    fn mul(self, rhs: VecF<N>) -> Self::Output {
        self.iter().zip(&rhs).map(|(a, b)| a * b).sum()
    }
}

impl<'a, const N: usize> core::ops::Mul<Self> for &VecF<N> {
    type Output = f64;

    fn mul(self, rhs: Self) -> Self::Output {
        self.iter().zip(rhs).map(|(a, b)| a * b).sum()
    }
}

impl<const N: usize> core::ops::Mul<[f64; N]> for VecF<N> {
    type Output = f64;

    fn mul(self, rhs: [f64; N]) -> Self::Output {
        self.iter().zip(&rhs).map(|(a, b)| a * b).sum()
    }
}

impl<const N: usize> core::ops::Add<Self> for VecF<N> {
    type Output = Self;

    fn add(mut self, rhs: Self) -> Self::Output {
        self.iter_mut().zip(&rhs).for_each(|(a, b)| *a += b);
        self
    }
}

impl<const N: usize> core::ops::AddAssign<Self> for VecF<N> {
    fn add_assign(&mut self, rhs: Self) {
        self.iter_mut().zip(&rhs).for_each(|(a, b)| *a += b);
    }
}

impl<const N: usize> core::ops::Add<&Self> for VecF<N> {
    type Output = Self;

    fn add(mut self, rhs: &Self) -> Self::Output {
        self.iter_mut().zip(rhs)
            .for_each(|(a, b)| *a += b);
        self
    }
}

impl<const N: usize> core::ops::AddAssign<&Self> for VecF<N> {
    fn add_assign(&mut self, rhs: &Self) {
        self.iter_mut().zip(rhs).for_each(|(a, b)| *a += b);
    }
}

impl<const N: usize> core::ops::Sub<Self> for VecF<N> {
    type Output = Self;

    fn sub(mut self, rhs: Self) -> Self::Output {
        self.iter_mut().zip(&rhs).for_each(|(a, b)| *a -= b);
        self
    }
}

impl<const N: usize> core::ops::Sub<VecF<N>> for &VecF<N> {
    type Output = VecF<N>;

    fn sub(self, rhs: VecF<N>) -> Self::Output {
        let mut result = VecF::ZERO;
        for i in 0..N {
            result[i] = self[i] - rhs[i]
        }
        result
    }
}

// =============================================================================
// IntoIterator
// =============================================================================

impl<'a, const N: usize> IntoIterator for &'a VecF<N> {
    type Item = &'a f64;
    type IntoIter = Iter<'a, f64, N>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'a, const N: usize> IntoIterator for &'a mut VecF<N> {
    type Item = &'a mut f64;
    type IntoIter = IterMut<'a, f64, N>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}

impl<const N: usize> FromIterator<f64> for VecF<N> {
    fn from_iter<T: IntoIterator<Item = f64>>(iter: T) -> Self {
        let mut this = Self::ZERO;
        this.iter_mut().zip(iter).for_each(|(a, b)| *a = b);
        this
    }
}

impl<const N: usize> core::iter::Sum for VecF<N> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, |acc, v2| acc + v2)
    }
}

// =============================================================================
// Indexing
// =============================================================================

impl<const N: usize> core::ops::Index<usize> for VecF<N> {
    type Output = f64;

    fn index(&self, index: usize) -> &Self::Output {
        unsafe { self.data.get_unchecked(index) }
    }
}

impl<const N: usize> core::ops::IndexMut<usize> for VecF<N> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        unsafe { self.data.get_unchecked_mut(index) }
    }
}

impl<const N: usize> core::ops::Index<core::ops::Range<usize>> for VecF<N> {
    type Output = [f64];

    fn index(&self, index: core::ops::Range<usize>) -> &Self::Output {
        unsafe { self.data.get_unchecked(index) }
    }
}

impl<const N: usize> core::ops::IndexMut<core::ops::Range<usize>> for VecF<N> {
    fn index_mut(&mut self, index: core::ops::Range<usize>) -> &mut Self::Output {
        unsafe { self.data.get_unchecked_mut(index) }
    }
}

// =============================================================================
// Debug
// =============================================================================

impl<const N: usize> core::fmt::Debug for VecF<N> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        self.data.iter().try_for_each(|v| write!(f, " {:.2e} ", v))?;
        write!(f, "]")
    }
}

// =============================================================================
// Iter
// =============================================================================

pub struct Iter<'a, T, const N: usize> {
    data: *const T,
    count: usize,
    marker: core::marker::PhantomData<&'a T>,
}

impl<'a, T, const N: usize> Iterator for Iter<'a, T, N> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count == N { return None }
        unsafe {
            let out = self.data.add(self.count);
            self.count += 1;
            Some(&*out)
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (N - self.count, Some(N - self.count))
    }
}

impl<'a, T, const N: usize> ExactSizeIterator for Iter<'a, T, N> {
    fn len(&self) -> usize {
        N - self.count
    }
}

impl<'a, T, const N: usize> DoubleEndedIterator for Iter<'a, T, N> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.count == N { return None }
        unsafe {
            let idx = N - self.count;
            self.count += 1;
            Some(&*self.data.add(idx))
        }
    }
}

// =============================================================================
// IterMut
// =============================================================================

pub struct IterMut<'a, T, const N: usize> {
    data: *mut T,
    count: usize,
    marker: core::marker::PhantomData<&'a mut T>,
}

impl<'a, T, const N: usize> Iterator for IterMut<'a, T, N> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count == N { return None }
        unsafe {
            let out = self.data.add(self.count);
            self.count += 1;
            Some(&mut *out)
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (N - self.count, Some(N - self.count))
    }
}

impl<'a, T, const N: usize> ExactSizeIterator for IterMut<'a, T, N> {
    fn len(&self) -> usize {
        N - self.count
    }
}

impl<'a, T, const N: usize> DoubleEndedIterator for IterMut<'a, T, N> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.count == N { return None }
        unsafe {
            let idx = N - self.count;
            self.count += 1;
            Some(&mut *self.data.add(idx))
        }
    }
}

// =============================================================================
// Additional impl for Vector f64
// =============================================================================

impl<const N: usize> VecF<N> {
    #[inline]
    /// res = self * scalar - rhs
    pub fn scalar_mul_sub(&self, scalar: f64, rhs: &Self) -> Self {
        let mut res = Self::ZERO;
        self.scalar_mul_sub_into(scalar, rhs, &mut res);
        res
    }

    #[inline]
    #[cfg(target_feature = "neon")]
    /// res = self * scalar - rhs
    pub fn scalar_mul_sub_into(&self, scalar: f64, rhs: &Self, res: &mut Self) {
        use core::arch::aarch64::*;

        let s_v = unsafe { vdupq_n_f64(scalar) };
        let mut i = 0;
        while i + 4 <= N {
            unsafe {
                let l_v = vld1q_f64_x2(self.ptr(i));
                let r_v = vld1q_f64_x2(rhs.ptr(i));
                vst1q_f64_x2(
                    res.ptr_mut(i),
                    float64x2x2_t(
                        vfmaq_f64(vnegq_f64(r_v.0), l_v.0, s_v),
                        vfmaq_f64(vnegq_f64(r_v.1), l_v.1, s_v),
                    )
                );
            }
            i += 4
        }
        while i + 2 <= N {
            unsafe {
                let l_v = vld1q_f64(self.data.as_ptr().add(i));
                let r_v = vld1q_f64(rhs.data.as_ptr().add(i));
                vst1q_f64(
                    res.data.as_mut_ptr().add(i),
                    vfmaq_f64(vnegq_f64(r_v), l_v, s_v),
                );
            }
            i += 2
        }
        if i < N {
            res[i] = self[i] * scalar - rhs[i]
        }
    }

    #[inline]
    #[cfg(not(target_feature = "neon"))]
    /// res = self * scalar - rhs
    pub fn scalar_mul_sub_into(&self, scalar: f64, rhs: &Self, res: &mut Self) {
        for i in 0..N {
            res[i] = self[i] * scalar - rhs[i]
        }
    }
}
