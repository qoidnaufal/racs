#[macro_export]
macro_rules! sub_circuit {
    ($name:ident, $inner:ident, $ns:literal, $vs:literal) => {
        pub type $name = ToneStack<$inner, $ns, $vs, { $ns + $vs }>;
    };
}

#[macro_export]
macro_rules! mna_type {
    ($name:ident, $ns:literal, $vs:literal) => {
        type $name = MNA<$ns, $vs, { $ns + $vs }>;
    };
}

#[macro_export]
macro_rules! mat {
    () => {
        Matrix::ZERO
    };
    ($n:literal) => {{
        Matrix::<$n>::ZERO
    }};
    ($n:literal => $($val:literal),* $(,)?) => {{
        let mut this = Matrix::<$n>::ZERO;
        let arr: &[f64; $n * $n] = &[$($val as f64),*];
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
    }};
    ($n:literal => $arr:expr) => {{
        Matrix::<$n>::from_flat(&$arr)
    }}
}

#[macro_export]
macro_rules! create_vec {
    (u => $name:ident, $n:literal) => {
        type $name = VecU<$n>;
    };
    (f32 => $name:ident, $n:literal) => {
        type $name = VecF32<$n>;
    };
    (f64 => $name:ident, $n:literal) => {
        type $name = VecF64<$n>;
    };
}

#[macro_export]
macro_rules! vecf32 {
    () => {
        VecF32 { data: [0f32; _] }
    };
    (($n:literal)) => {
        VecF32::<$n> { data: [0f32; $n] }
    };
    ($n:literal => $($val:literal),* $(,)?) => {
        VecF32::<$n> { data: [$($val as f32),*] }
    };
}

#[macro_export]
macro_rules! vecf64 {
    () => {
        VecF64 { data: [0f64; _] }
    };
    (($n:literal)) => {
        VecF64::<$n> { data: [0f64; $n] }
    };
    ($n:literal => $($val:literal),* $(,)?) => {{
        VecF64::<$n> { data: [$($val as f64),*] }
    }};
}

#[macro_export]
macro_rules! vecu {
    () => {
        VecU { data: [0; _] }
    };
    (($n:literal)) => {
        VecU::<$n> { data: [0; $n] }
    };
    ($n:literal => $($val:literal),* $(,)?) => {
        VecU::<$n> { data: [$($val as usize),*] }
    };
}
