macro_rules! impl_vec {
    ($name:ident => $ty:ty => $align:literal) => {
        #[repr(align($align))]
        #[derive(Clone, Copy)]
        pub struct $name<const N: usize, const PAD: usize> {
            pub data: [$ty; PAD]
        }

        impl<const N: usize, const PAD: usize> Default for $name<N, PAD> {
            fn default() -> Self {
                Self::ZERO
            }
        }

        impl<const N: usize, const PAD: usize> $name<N, PAD> {
            pub const ZERO: Self = Self { data: [0 as $ty; PAD] };

            #[inline(always)]
            pub fn map<R>(&self, f: impl FnMut($ty) -> R) -> [R; PAD] {
                self.data.map(f)
            }

            #[inline(always)]
            pub fn iter(&self) -> core::slice::Iter<'_, $ty> {
                self.data.iter()
            }

            #[inline(always)]
            pub fn iter_mut(&mut self) -> core::slice::IterMut<'_, $ty> {
                self.data.iter_mut()
            }

            #[inline(always)]
            pub fn scalar_mul(&self, rhs: $ty) -> Self {
                let mut out = Self::ZERO;
                out.iter_mut()
                    .zip(&self.data)
                    .for_each(|(val, src)| *val = *src * rhs);
                out
            }
        }

        impl<const N: usize, const PAD: usize> PartialEq for $name<N, PAD> {
            #[inline(always)]
            fn eq(&self, other: &Self) -> bool {
                self.iter().zip(other.iter())
                    .all(|(a, b)| a == b)
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::Index<usize> for $name<N, PAD> {
            type Output = $ty;

            #[inline(always)]
            fn index(&self, index: usize) -> &Self::Output {
                unsafe { self.data.get_unchecked(index) }
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::IndexMut<usize> for $name<N, PAD> {
            #[inline(always)]
            fn index_mut(&mut self, index: usize) -> &mut Self::Output {
                unsafe { self.data.get_unchecked_mut(index) }
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::Mul<Self> for $name<N, PAD> {
            type Output = $ty;

            #[inline(always)]
            fn mul(self, rhs: Self) -> Self::Output {
                self.iter().zip(rhs.iter())
                    .map(|(a, b)| *a * *b)
                    .sum()
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::Mul<[$ty; N]> for $name<N, PAD> {
            type Output = $ty;

            #[inline(always)]
            fn mul(self, rhs: [$ty; N]) -> Self::Output {
                self.iter().zip(rhs.iter())
                    .map(|(a, b)| *a * b)
                    .sum()
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::Add<Self> for $name<N, PAD> {
            type Output = Self;

            #[inline(always)]
            fn add(mut self, rhs: Self) -> Self::Output {
                self.iter_mut().zip(rhs.iter())
                    .for_each(|(a, b)| *a += *b);
                self
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::AddAssign<Self> for $name<N, PAD> {
            #[inline(always)]
            fn add_assign(&mut self, rhs: Self) {
                self.iter_mut().zip(rhs.iter())
                    .for_each(|(a, b)| *a += *b);
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::Add<&Self> for $name<N, PAD> {
            type Output = Self;

            #[inline(always)]
            fn add(mut self, rhs: &Self) -> Self::Output {
                self.iter_mut().zip(rhs.iter())
                    .for_each(|(a, b)| *a += *b);
                self
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::AddAssign<&Self> for $name<N, PAD> {
            #[inline(always)]
            fn add_assign(&mut self, rhs: &Self) {
                self.iter_mut().zip(rhs.iter())
                    .for_each(|(a, b)| *a += *b);
            }
        }

        impl<const N: usize, const PAD: usize> core::ops::Sub<Self> for $name<N, PAD> {
            type Output = Self;

            #[inline(always)]
            fn sub(mut self, rhs: Self) -> Self::Output {
                self.iter_mut().zip(rhs.iter())
                    .for_each(|(a, b)| *a -= *b);
                self
            }
        }
    };
}

macro_rules! impl_debug {
    ($name:ident => f) => {
        impl<const N: usize, const PAD: usize> std::fmt::Debug for $name<N, PAD> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.debug_list()
                    .entries(&self.data[..N])
                    .finish()
            }
        }
    };
}

impl_vec!(VecF32 => f32 => 16);
impl_vec!(VecF64 => f64 => 32);
impl_vec!(VecU => usize => 32);
impl_debug!(VecF32 => f);
impl_debug!(VecF64 => f);
