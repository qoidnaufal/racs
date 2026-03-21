macro_rules! impl_vec {
    ($name:ident => $ty:ty $(=> $align:literal)?) => {
        $(#[repr(align($align))])?
        #[derive(Clone, Copy)]
        pub struct $name<const N: usize> {
            pub data: [$ty; N]
        }

        impl<const N: usize> Default for $name<N> {
            fn default() -> Self {
                Self::ZERO
            }
        }

        impl<const N: usize> $name<N> {
            pub const ZERO: Self = Self { data: unsafe { core::mem::zeroed::<[$ty; N]>() } };

            #[inline(always)]
            pub fn sequential() -> Self {
                Self {
                    data: core::array::from_fn::<$ty, N, _>(|i| i as $ty)
                }
            }

            #[inline(always)]
            pub fn swap(&mut self, a: usize, b: usize) {
                self.data.swap(a, b)
            }

            #[inline(always)]
            pub fn map<R>(&self, f: impl FnMut($ty) -> R) -> [R; N] {
                self.data.map(f)
            }

            #[inline(always)]
            pub fn iter(&self) -> core::slice::Iter<'_, $ty> {
                self.data[..N].iter()
            }

            #[inline(always)]
            pub fn iter_mut(&mut self) -> core::slice::IterMut<'_, $ty> {
                self.data[..N].iter_mut()
            }

            #[inline(always)]
            pub fn chunks_exact(&self, size: usize) -> core::slice::ChunksExact<'_, $ty> {
                self.data.chunks_exact(size)
            }

            #[inline(always)]
            pub fn scalar_mul(&self, rhs: $ty) -> Self {
                let mut out = Self::ZERO;
                out.iter_mut()
                    .zip(&self.data)
                    .for_each(|(val, src)| *val = src * rhs);
                out
            }
        }

        impl<const N: usize> PartialEq for $name<N> {
            #[inline(always)]
            fn eq(&self, other: &Self) -> bool {
                self.iter().zip(other.iter())
                    .all(|(a, b)| a == b)
            }
        }

        impl<const N: usize> core::ops::Mul<Self> for $name<N> {
            type Output = $ty;

            #[inline(always)]
            fn mul(self, rhs: Self) -> Self::Output {
                let mut out = 0 as $ty;
                unsafe {
                    let a = self.data.as_ptr();
                    let b = rhs.data.as_ptr();
                    for i in 0..N { out += *a.add(i) * *b.add(i) }
                }
                out
            }
        }

        impl<'a, const N: usize> core::ops::Mul<$name<N>> for &'a $name<N> {
            type Output = $ty;

            #[inline(always)]
            fn mul(self, rhs: $name<N>) -> Self::Output {
                let mut out = 0 as $ty;
                unsafe {
                    let a = self.data.as_ptr();
                    let b = rhs.data.as_ptr();
                    for i in 0..N { out += *a.add(i) * *b.add(i) }
                }
                out
            }
        }

        impl<'a, const N: usize> core::ops::Mul<Self> for &'a $name<N> {
            type Output = $ty;

            #[inline(always)]
            fn mul(self, rhs: Self) -> Self::Output {
                let mut out = 0 as $ty;
                unsafe {
                    let a = self.data.as_ptr();
                    let b = rhs.data.as_ptr();
                    for i in 0..N { out += *a.add(i) * *b.add(i) }
                }
                out
            }
        }

        impl<const N: usize> core::ops::Mul<[$ty; N]> for $name<N> {
            type Output = $ty;

            #[inline(always)]
            fn mul(self, rhs: [$ty; N]) -> Self::Output {
                let mut out = 0 as $ty;
                unsafe {
                    let a = self.data.as_ptr();
                    let b = rhs.as_ptr();
                    for i in 0..N { out += *a.add(i) * *b.add(i) }
                }
                out
            }
        }

        impl<const N: usize> core::ops::Add<Self> for $name<N> {
            type Output = Self;

            #[inline(always)]
            fn add(mut self, rhs: Self) -> Self::Output {
                self.iter_mut().zip(&rhs)
                    .for_each(|(a, b)| *a += b);
                self
            }
        }

        impl<const N: usize> core::ops::AddAssign<Self> for $name<N> {
            #[inline(always)]
            fn add_assign(&mut self, rhs: Self) {
                self.iter_mut().zip(&rhs)
                    .for_each(|(a, b)| *a += b);
            }
        }

        impl<const N: usize> core::ops::Add<&Self> for $name<N> {
            type Output = Self;

            #[inline(always)]
            fn add(mut self, rhs: &Self) -> Self::Output {
                self.iter_mut().zip(rhs)
                    .for_each(|(a, b)| *a += b);
                self
            }
        }

        impl<const N: usize> core::ops::AddAssign<&Self> for $name<N> {
            #[inline(always)]
            fn add_assign(&mut self, rhs: &Self) {
                self.iter_mut().zip(rhs)
                    .for_each(|(a, b)| *a += b);
            }
        }

        impl<const N: usize> core::ops::Sub<Self> for $name<N> {
            type Output = Self;

            #[inline(always)]
            fn sub(mut self, rhs: Self) -> Self::Output {
                unsafe {
                    let a = self.data.as_mut_ptr();
                    let b = rhs.data.as_ptr();
                    for i in 0..N { *a.add(i) -= *b.add(i) }
                }
                self
            }
        }

        impl<'a, const N: usize> IntoIterator for &'a $name<N> {
            type Item = &'a $ty;
            type IntoIter = core::slice::Iter<'a, $ty>;

            #[inline(always)]
            fn into_iter(self) -> Self::IntoIter {
                self.iter()
            }
        }

        impl<'a, const N: usize> IntoIterator for &'a mut $name<N> {
            type Item = &'a mut $ty;
            type IntoIter = core::slice::IterMut<'a, $ty>;

            #[inline(always)]
            fn into_iter(self) -> Self::IntoIter {
                self.iter_mut()
            }
        }

        impl<const N: usize> FromIterator<$ty> for $name<N> {
            #[inline(always)]
            fn from_iter<T: IntoIterator<Item = $ty>>(iter: T) -> Self {
                let mut this = Self::ZERO;
                this.iter_mut().zip(iter)
                    .for_each(|(a, b)| *a = b);
                this
            }
        }

        // --- Index operations ---

        impl<const N: usize> core::ops::Index<usize> for $name<N> {
            type Output = $ty;

            #[inline(always)]
            fn index(&self, index: usize) -> &Self::Output {
                unsafe { &*self.data.as_ptr().add(index) }
            }
        }

        impl<const N: usize> core::ops::IndexMut<usize> for $name<N> {
            #[inline(always)]
            fn index_mut(&mut self, index: usize) -> &mut Self::Output {
                unsafe { &mut *self.data.as_mut_ptr().add(index) }
            }
        }

        // --- Debug ---

        impl<const N: usize> core::fmt::Debug for $name<N> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_list().entries(self).finish()
            }
        }
    };
}

impl<const N: usize> core::iter::Sum for VecF64<N> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::ZERO, |acc, v2| acc + v2)
    }
}

// impl_vec!(VecF32 => f32 => 16)
impl_vec!(VecF64 => f64 => 32);
impl_vec!(VecU => usize => 32);
