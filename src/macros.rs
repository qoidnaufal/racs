#[macro_export]
macro_rules! mat {
    () => {
        Matrix::ZERO
    };
    ($($arr:expr),* $(,)?) => {
        Matrix { data: [$($arr.map(|val| val as f32)),*] }
    };
}

#[macro_export]
macro_rules! pad {
    // Zero matrix: mna_mat!(11)
    ($n:literal) => {{
        const __P__: usize = ($n + 3) & !3;
        PaddedMatrix::<$n, __P__>::ZERO
    }};

    // From literal values: mna_mat!(11 => 8, 9, 2, ...)
    ($n:literal => $($val:literal),* $(,)?) => {{
        const __P__: usize = ($n + 3) & !3;
        const __RES__: PaddedMatrix<$n, __P__> = {
            let mut this = PaddedMatrix::<$n, __P__>::ZERO;
            let arr: [f64; $n * $n] = [$($val as f64),*];
            let mut i = 0;
            while i < $n {
                let mut j = 0;
                while j < $n {
                    this.data[i][j] = arr[i * $n + j];
                    j += 1;
                }
                i += 1;
            }
            this
        };
        __RES__
    }};
}

#[macro_export]
macro_rules! grid {
    (($n:literal)) => {
        GridMatrix::<$n, { (($n + 3) / 4) * (($n + 3) / 4) }>::ZERO
    };
    (($n:literal) => $($val:literal),* $(,)?) => {
        GridMatrix::<$n, { (($n + 3) / 4) * (($n + 3) / 4) }>::from_flat(&[$($val as f32),*])
    };
    (($n:literal) => $($val:expr),* $(,)?) => {
        GridMatrix::<$n, { (($n + 3) / 4) * (($n + 3) / 4) }>::from_flat(&[$($val as f32),*])
    };
}

#[macro_export]
macro_rules! vecf32 {
    () => {
        VecF32 { data: [0f32; _] }
    };
    ($($val:literal),* $(,)?) => {
        VecF32 { data: [$($val as f32),*] }
    };
}

#[macro_export]
macro_rules! vecf64 {
    () => {
        VecF32 { data: [0f64; _] }
    };
    ($($val:literal),* $(,)?) => {
        VecF32 { data: [$($val as f64),*] }
    };
}

#[macro_export]
macro_rules! vecu32 {
    () => {
        VecU32 { data: [0; _] }
    };
    ($($val:literal),* $(,)?) => {
        VecU32 { data: [$($val as u32),*] }
    };
}

/// Create a named matrix type for a specific (size, tile) pair.
///
/// ```rust
/// create_mat!(Mat11, 11); // expands to a newtype around GridMatrix<11, 9>  : a 11x11 Matrix with 9 Blocks
/// create_mat!(Mat20, 20); // expands to a newtype around GridMatrix<20, 25> : a 20x20 Matrix with 25 Blocks
/// ```
///
/// The generated struct:
/// - Is `repr(align(64))`, `Clone`, `Copy`.
/// - Exposes `ZERO` and all `Matrix` methods via `Deref` / `DerefMut`.
/// - Implements `Debug` by delegating to `Matrix`'s `Debug`.
/// - Provides `from_flat` / `to_flat` / `identity` via deref coercion.
#[macro_export]
macro_rules! create_grid {
    ($name:ident, $size:literal) => {
        #[repr(align(64))]
        #[derive(Clone, Copy)]
        pub struct $name(pub GridMatrix<$size, { num_blocks($size) }>);

        impl $name {
            pub const ZERO: Self = Self(GridMatrix::ZERO);

            /// Construct from a flat row-major slice of exactly `N*N` values.
            #[inline]
            pub fn from_flat(data: &[f32]) -> Self {
                Self(GridMatrix::from_flat(data))
            }

            /// Identity matrix.
            #[inline]
            pub fn identity() -> Self {
                Self(GridMatrix::IDENTITY)
            }

            pub fn lu_decompose(&self) -> LUDecomp<$size, { num_blocks($size) }> {
                self.0.lu_decompose()
            }
        }

        impl core::fmt::Debug for $name {
            fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                self.0.fmt(f)
            }
        }

        impl core::ops::Deref for $name {
            type Target = GridMatrix<$size, { num_blocks($size) }>;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl core::ops::DerefMut for $name {
            #[inline(always)]
            fn deref_mut(&mut self) -> &mut Self::Target {
                &mut self.0
            }
        }
    };
}

#[macro_export]
macro_rules! create_mat {
    ($name:ident, $n:literal) => {
        const _: () = assert!(
            ($n + 3) & !3 >= $n,
            "padding invariant violated"
        );
        type $name = PaddedMatrix<$n, { ($n + 3) & !3 }>;
    };
}

#[macro_export]
macro_rules! mna_type {
    ($name:ident, nodes: $n:literal, vsrc: $v:literal) => {
        const _M_: usize = $n + $v;
        type $name = MNA<$n, { $n + $v }, { ($n + $v + 3) & !3 }>;
    };
}
