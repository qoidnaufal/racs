// Transformer: 20.6 : 1
// 
// N021 ──┐   Top half primary (N1 = n/2 turns)
//        ├── ●  (dot, same phase)               ──┬── N012 (Out)
// N019 ──┤   CENTER TAP = VA (B+ rail)            │    8Ω load to GND
//        ├── ●  (anti-phase dot for push-pull)    └── GND
// N024 ──┘   Bottom half primary (N2 = n/2 turns)
//
// n₁ = n/2 = 10.3 (N021–N019 to secondary)
// n₂ = n/2 = 10.3 (N024–N019 to secondary, opposite polarity)
// n₃ = 1 (secondary, N012–GND)
//
// =========================================================================
// Row j₁  (voltage constraint, top winding):
// 
//   V_N021(+1)  V_N019(−1)  V_N012(−n₁)  V_GND(+n₁) = 0
//   → V_N021 − V_N019 = n₁ · V_N012
// =========================================================================
// 
// =========================================================================
// Row j₂  (voltage constraint, bottom winding — opposite dot):
// 
//   V_N024(+1)  V_N019(−1)  V_N012(+n₂)  V_GND(−n₂) = 0
//   → V_N024 − V_N019 = −n₂ · V_N012
//   (negative because push-pull winding opposes top half)
// =========================================================================
// 
// =========================================================================
// Row j₃  (ampere-turns balance):
// 
//   j₁(+n₁)  j₂(+n₂)  j₃(+1) = 0
//   → n₁·j₁ + n₂·j₂ + j₃ = 0   (with sign per dot convention)
// =========================================================================
// 
// =========================================================================
// for push-pull where top and bottom halves are wound in opposition,
// the ampere-turns balance is:
// 
//   n₁·j₁ - n₂·j₂ + j₃ = 0
// 
// the sign on j₂ flips depending on dot marking convention, be consistent
// =========================================================================
// 
// =========================================================================
// Transormer stamps:
// 
//         │ N020  N019  N023  N012 │ GND │ j₁   j₂   j₃
// ────────┼────────────────────────┼─────┼──────────────
//   N020  │                        │#####│ +1    0    0
//   N019  │           G            │#####│ −1   −1    0
//   N023  │         linear         │#####│  0   +1    0
//   N012  │                        │#####│  0    0   +1
// ────────┼────────────────────────┼─────┼──────────────
//  Row_j₁ │ +1    −1     0    −n₁  │[+n₁]│  0    0    0
//  Row_j₂ │  0    −1    +1    +n₂  │[−n₂]│  0    0    0
//  Row_j₃ │  0     0     0     0   │[ 0 ]│ +n₁  −n₂  +1
// 
// =========================================================================
// 
// Circuit matrix:
// 
// ⎡ A_dd    A_do    0  ⎤ ⎡ v_driver ⎤   ⎡ b_d ⎤
// ⎢                    ⎥ ⎢          ⎥ = ⎢     ⎥
// ⎢ A_od    A_oo    B  ⎥ ⎢ v_output ⎥   ⎢ b_o ⎥
// ⎢                    ⎥ ⎢          ⎥   ⎢     ⎥
// ⎣  0      C       D  ⎦ ⎣ j_xfmr   ⎦   ⎣  0  ⎦
//
// Schur complement:
//   S = A_oo − A_od · A_dd⁻¹ · A_do 
//
// x = [ v_driver ⎥ v_output ⎥ j_transformer ]
//          17          17           3
