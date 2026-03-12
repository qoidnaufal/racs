#[macro_export]
macro_rules! mat {
    () => {
        PaddedMatrix::ZERO
    };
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

    ($n:literal => $arr:expr) => {{
        const __P__: usize = ($n + 3) & !3;
        PaddedMatrix::<$n, __P__>::from_flat(&$arr)
    }}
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
        VecF64 { data: [0f64; _] }
    };
    ($($val:literal),* $(,)?) => {
        VecF64 { data: [$($val as f64),*] }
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
macro_rules! sub_circuit {
    ($name:ident, $inner:ident, ns: $ns:literal, vs: $vs:literal) => {
        pub type $name = ToneStack<$inner, { $ns }, { $ns + $vs }, { ($ns + $vs + 3) & !3 }>;
    };
}

// #[macro_export]
// macro_rules! mna_type {
//     ($name:ident, ns: $ns:literal, vs: $vs:literal) => {
//         type $name = MNA<{ $ns }, { $ns + $vs }, { ($ns + $vs + 3) & !3 }>;
//     };
// }
