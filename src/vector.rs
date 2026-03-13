#[derive(Clone, Copy)]
pub struct VecF32<const N: usize, const PAD: usize> {
    pub data: [f32; PAD]
}

#[repr(align(32))]
#[derive(Clone, Copy)]
pub struct VecF64<const N: usize, const PAD: usize> {
    pub data: [f64; PAD]
}

#[derive(Clone, Copy)]
pub struct VecU<const N: usize, const PAD: usize> {
    pub data: [usize; PAD]
}

macro_rules! impl_vec {
    ($name:ident => $ty:ty) => {
        impl<const N: usize, const PAD: usize> Default for $name<N, PAD> {
            fn default() -> Self {
                Self::ZERO
            }
        }

        impl<const N: usize, const PAD: usize> $name<N, PAD> {
            pub const ZERO: Self = Self { data: [0 as $ty; PAD] };

            #[inline(always)]
            pub fn map<R>(self, f: impl FnMut($ty) -> R) -> [R; PAD] {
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
            pub fn chunks(&self, size: usize) -> core::slice::Chunks<'_, $ty> {
                self.data.chunks(size)
            }

            #[inline(always)]
            pub fn chunks_mut(&mut self, size: usize) -> core::slice::ChunksMut<'_, $ty> {
                self.data.chunks_mut(size)
            }

            #[inline(always)]
            pub fn scalar_mul(&self, rhs: $ty) -> Self {
                let mut out = Self::ZERO;
                out.data[..N].iter_mut()
                    .zip(&self.data[..N])
                    .for_each(|(val, src)| *val = *src * rhs);
                out
                // Self { data: self.data.map(|val| val * rhs) }
            }
        }

        impl<const N: usize, const PAD: usize> PartialEq for $name<N, PAD> {
            fn eq(&self, other: &Self) -> bool {
                self.iter().zip(other.iter())
                    .all(|(a, b)| a == b)
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::Index<usize> for $name<N, PAD> {
            type Output = $ty;

            fn index(&self, index: usize) -> &Self::Output {
                unsafe { self.data.get_unchecked(index) }
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::IndexMut<usize> for $name<N, PAD> {
            fn index_mut(&mut self, index: usize) -> &mut Self::Output {
                unsafe { self.data.get_unchecked_mut(index) }
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::Mul<Self> for $name<N, PAD> {
            type Output = $ty;

            fn mul(self, rhs: Self) -> Self::Output {
                self.iter().zip(rhs.iter())
                    .map(|(a, b)| *a * *b)
                    .sum()
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::Mul<[$ty; N]> for $name<N, PAD> {
            type Output = $ty;

            fn mul(self, rhs: [$ty; N]) -> Self::Output {
                self.iter().zip(rhs.iter())
                    .map(|(a, b)| *a * b)
                    .sum()
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::Add<Self> for $name<N, PAD> {
            type Output = Self;

            fn add(mut self, rhs: Self) -> Self::Output {
                self.iter_mut().zip(rhs.iter())
                    .for_each(|(a, b)| *a += *b);
                self
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::AddAssign<Self> for $name<N, PAD> {
            fn add_assign(&mut self, rhs: Self) {
                self.iter_mut().zip(rhs.iter())
                    .for_each(|(a, b)| *a += *b);
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::Add<&Self> for $name<N, PAD> {
            type Output = Self;

            fn add(mut self, rhs: &Self) -> Self::Output {
                self.iter_mut().zip(rhs.iter())
                    .for_each(|(a, b)| *a += *b);
                self
            }
        }

        impl<const N: usize, const PAD: usize> std::ops::AddAssign<&Self> for $name<N, PAD> {
            fn add_assign(&mut self, rhs: &Self) {
                self.iter_mut().zip(rhs.iter())
                    .for_each(|(a, b)| *a += *b);
            }
        }

        impl<const N: usize, const PAD: usize> core::ops::Sub<Self> for $name<N, PAD> {
            type Output = Self;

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

impl_vec!(VecF32 => f32);
impl_vec!(VecF64 => f64);
impl_vec!(VecU => usize);
impl_debug!(VecF32 => f);
impl_debug!(VecF64 => f);
