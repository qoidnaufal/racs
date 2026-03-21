#[macro_export]
macro_rules! sub_circuit {
    ($name:ident, $inner:ident, $ns:literal, $vs:literal) => {
        pub type $name = ToneStack<$inner, $ns, $vs, { $ns + $vs }, { ($ns + $vs) * ($ns + $vs) }>;
    };
}

#[macro_export]
macro_rules! mat {
    () => {
        Matrix::ZERO
    };
    ($n:literal) => {{
        Matrix::<$n, { $n * $n }>::ZERO
    }};
    ($n:literal => $($val:literal),* $(,)?) => {{
        Matrix::<$n, { $n * $n }> { data: [$($val as f64),*] }
    }};
    ($n:literal => $arr:expr) => {{
        Matrix::<$n, { $n * $n }> { data: $arr }
    }}
}

#[macro_export]
macro_rules! create_vec {
    ($name:ident => [f64; $n:literal]) => {
        type $name = VecF64<$n>;
    };
    ($name:ident => [usize; $n:literal]) => {
        type $name = VecU<$n>;
    };
    (f64 => $name:ident, $n:literal) => {
        type $name = VecF64<$n>;
    };
    (usize => $name:ident, $n:literal) => {
        type $name = VecU<$n>;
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
    ($n:literal => $($val:ident),* $(,)?) => {{
        VecF64::<$n> { data: [$($val),*] }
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
