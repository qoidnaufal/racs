#[macro_export]
macro_rules! sub_circuit {
    ($name:ident, $inner:ident, $ns:literal, $vs:literal) => {
        pub type $name = ToneStack<$inner, { $ns }, { $ns + $vs }, { ($ns + $vs + 3) & !3 }>;
    };
}

#[macro_export]
macro_rules! mna_type {
    ($name:ident, $ns:literal, $vs:literal) => {
        type $name = MNA<{ $ns }, { $ns + $vs }, { ($ns + $vs + 3) & !3 }>;
    };
}

#[macro_export]
macro_rules! mat {
    () => {
        Matrix::ZERO
    };
    ($n:literal) => {{
        const __P__: usize = ($n + 3) & !3;
        Matrix::<$n, __P__>::ZERO
    }};
    ($n:literal => $($val:literal),* $(,)?) => {{
        const __P__: usize = ($n + 3) & !3;
        const __RES__: Matrix<$n, __P__> = {
            let mut this = Matrix::<$n, __P__>::ZERO;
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
    ($n:literal => $arr:expr) => {{
        const __P__: usize = ($n + 3) & !3;
        Matrix::<$n, __P__>::from_flat(&$arr)
    }}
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
macro_rules! create_vec {
    (u => $name:ident, $n:literal) => {
        type $name = VecU<$n, { ($n + 3) & !3 }>;
    };
    (f32 => $name:ident, $n:literal) => {
        type $name = VecF32<$n, { ($n + 3) & !3 }>;
    };
    (f64 => $name:ident, $n:literal) => {
        type $name = VecF64<$n, { ($n + 3) & !3 }>;
    };
}

#[macro_export]
macro_rules! vecf32 {
    () => {
        VecF32 { data: [0f32; _] }
    };
    (($n:literal)) => {
        VecF32::<$n, { ($n + 3) & !3 }> { data: [0f32; { ($n + 3) & !3 }] }
    };
    ($n:literal => $($val:literal),* $(,)?) => {
        const __PAD__: usize = ($n + 3) & !3;
        let arr = [$($val as f32),*];
        let mut data = [0f32; __PAD__];
        for i in 0..arr.len() {
            data[i] = arr[i];
        }
        VecF32::<$n, __PAD__> { data }
    };
}

#[macro_export]
macro_rules! vecf64 {
    () => {
        VecF64 { data: [0f64; _] }
    };
    (($n:literal)) => {
        VecF64::<$n, { ($n + 3) & !3 }> { data: [0f64; { ($n + 3) & !3 }] }
    };
    ($n:literal => $($val:literal),* $(,)?) => {{
        const __PAD__: usize = ($n + 3) & !3;
        let arr = [$($val as f64),*];
        let mut data = [0f64; __PAD__];
        for i in 0..arr.len() {
            data[i] = arr[i];
        }
        VecF64::<$n, __PAD__> { data }
    }};
}

#[macro_export]
macro_rules! vecu {
    () => {
        VecU { data: [0; _] }
    };
    (($n:literal)) => {
        VecU::<$n, { ($n + 3) & !3 }> { data: [0; { ($n + 3) & !3 }] }
    };
    ($n:literal => $($val:literal),* $(,)?) => {
        const __PAD__: usize = ($n + 3) & !3;
        let arr = [$($val as usize),*];
        let mut data = [0; __PAD__];
        for i in 0..arr.len() {
            data[i] = arr[i];
        }
        VecU::<$n, __PAD__> { data }
    };
}
