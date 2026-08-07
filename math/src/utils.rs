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

// =============================================================================
// Denormal Guard
// =============================================================================

#[cfg(all(target_arch = "aarch64", not(target_feature = "fp16")))]
const MASK: u64 = 1 << 24;

#[cfg(all(target_arch = "aarch64", target_feature = "fp16"))]
const MASK: u64 = (1 << 24) | (1 << 19);

struct Guard {
    #[cfg(target_arch = "aarch64")]
    fpcr: u64,
    marker: core::marker::PhantomData<*const ()>,
}

impl Guard {
    fn new() -> Self {
        #[cfg(target_arch = "aarch64")]
        {
            let fpcr: u64;
            unsafe { core::arch::asm!("mrs {}, fpcr", out(reg) fpcr) };
            unsafe { core::arch::asm!("msr fpcr, {}", "isb", in(reg) fpcr | MASK) };
            Guard {
                fpcr,
                marker: core::marker::PhantomData
            }
        }
        #[cfg(not(target_arch = "aarch64"))]
        {
            Self {
                marker: core::marker::PhantomData
            }
        }
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        #[cfg(target_arch = "aarch64")]
        {
            unsafe { core::arch::asm!("msr fpcr, {}", "isb", in(reg) self.fpcr) }
        }
    }
}

#[inline]
pub fn no_denormals<F: FnOnce() -> R, R>(f: F) -> R {
    use core::sync::atomic::{compiler_fence, Ordering::SeqCst};
    let _guard = Guard::new();
    compiler_fence(SeqCst);
    let r = f();
    compiler_fence(SeqCst);
    r
}
