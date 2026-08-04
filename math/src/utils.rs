pub trait Container<const ROW: usize, const COL: usize>
where Self:
    core::ops::Index<usize, Output = f64>
    + core::ops::IndexMut<usize, Output = f64>
{
    fn zero() -> Self;
    fn ptr(&self, offset: usize) -> *const f64;
    fn ptr_mut(&mut self, offset: usize) -> *mut f64;
    #[inline]
    fn copy_from_container<T: Container<ROW, COL>>(&mut self, src: &T) {
        unsafe {
            core::ptr::copy_nonoverlapping(
                src.ptr(0),
                self.ptr_mut(0),
                ROW * COL,
            );
        }
    }
}

// =============================================================================
// Perm
// =============================================================================

#[repr(align(32))]
pub(crate) struct Perm<const N: usize> {
    data: Box<[usize]>,
}

impl<const N: usize> Perm<N> {
    const DATA: [usize; N] = {
        let mut arr = [0usize; N];
        let mut i = 0;
        while i < N {
            arr[i] = i;
            i += 1;
        }
        arr
    };

    pub(crate) fn sequential() -> Self {
        Self {
            data: Box::new(Self::DATA),
        }
    }

    #[inline]
    pub(crate) fn reset(&mut self) {
        self.data.copy_from_slice(&Self::DATA);
    }

    pub(crate) fn copy_data(&mut self, src: &Self, start: usize, end: usize) {
        unsafe {
            core::ptr::copy_nonoverlapping(
                src.data.as_ptr().add(start),
                self.data.as_mut_ptr().add(start),
                end - start,
            );
        }
    }

    #[inline]
    pub(crate) fn swap(&mut self, a: usize, b: usize) {
        self.data.swap(a, b);
    }
}

impl<const N: usize> core::ops::Index<usize> for Perm<N> {
    type Output = usize;

    fn index(&self, index: usize) -> &Self::Output {
        unsafe { self.data.get_unchecked(index) }
    }
}

impl<const N: usize> core::ops::IndexMut<usize> for Perm<N> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        unsafe { self.data.get_unchecked_mut(index) }
    }
}

// =============================================================================
// vecf macro
// =============================================================================

#[macro_export]
macro_rules! vecf {
    () => {
        VecF { data: [0.0; _] }
    };
    ([$val:literal; $n:literal]) => {
        VecF { data: [$val as f64; $n] }
    };
    ($n:literal => $($val:literal),* $(,)?) => {
        VecF::<$n> { data: [$($val as f64),*] }
    };
    ($n:literal => $($val:ident),* $(,)?) => {
        VecF::<$n> { data: [$($val),*] }
    };
    ($arr:expr) => {
        VecF { data: $arr }
    };
}
