# Dempwolf-Zolzer's 12ax7 Model

### Formula

Yes, that makes much more sense — `Ik` is the total cathode current, `Ig` draws from it, and `Ip = Ik - Ig`. Here's the full updated calculation with derivatives:

```rust
pub fn calculate(v_p: f64, v_g: f64) -> State {
    // ── Cathode current ───────────────────────────────────────────────────
    //
    // V_eff_arg = C * (Vp/mu + Vg)
    // Ik = G * (ln(1 + exp(V_eff_arg)) / C)^E

    let v_eff_arg = Self::C * (v_p / Self::MU + v_g);

    let ln1p_exp = if v_eff_arg > 50.0 {
        v_eff_arg
    } else if v_eff_arg < -50.0 {
        0.0
    } else {
        v_eff_arg.exp().ln_1p()
    };

    let v_eff = (ln1p_exp / Self::C).powf(Self::E);
    let i_k = Self::G * v_eff;

    // ── Grid current ──────────────────────────────────────────────────────
    //
    // Vg_eff_arg = CG * Vg
    // Ig = GG * (ln(1 + exp(CG * Vg)) / CG)^EG + IG0

    let vg_eff_arg = Self::CG * v_g;

    let ln1p_exp_g = if vg_eff_arg > 50.0 {
        vg_eff_arg
    } else if vg_eff_arg < -50.0 {
        0.0
    } else {
        vg_eff_arg.exp().ln_1p()
    };

    let vg_eff = (ln1p_exp_g / Self::CG).powf(Self::EG);
    let ig = Self::GG * vg_eff + Self::IG0;

    // ── Plate current ─────────────────────────────────────────────────────
    let ip = i_k - ig;

    // ── Derivatives ───────────────────────────────────────────────────────
    //
    // Let s  = ln(1+exp(V_eff_arg)),  σ  = sigmoid(V_eff_arg)
    // Let sg = ln(1+exp(CG*Vg)),      σg = sigmoid(CG*Vg)
    //
    // dIk/dV_eff_arg = G * E * (s/C)^(E-1) * (1/C) * σ
    //                = G * E * v_eff / s    * σ          ← avoids extra pow
    //
    // Chain rule:
    //   dV_eff_arg/dVp = C/mu
    //   dV_eff_arg/dVg = C

    let sigma = if v_eff_arg > 50.0 {
        1.0
    } else if v_eff_arg < -50.0 {
        0.0
    } else {
        let e = v_eff_arg.exp();
        e / (1.0 + e)
    };

    // dIk/dV_eff_arg — guard against ln1p_exp == 0 (deep cutoff)
    let dik_d_veff_arg = if ln1p_exp > 0.0 {
        Self::G * Self::E * (v_eff / ln1p_exp) * sigma
    } else {
        0.0
    };

    // g_p = dIp/dVp = dIk/dVp  (Ig doesn't depend on Vp)
    //     = dIk/dV_eff_arg * C/mu
    let g_p = (dik_d_veff_arg * Self::C / Self::MU).max(1e-12);

    // g_g = dIp/dVg = dIk/dVg - dIg/dVg
    let sigma_g = if vg_eff_arg > 50.0 {
        1.0
    } else if vg_eff_arg < -50.0 {
        0.0
    } else {
        let e = vg_eff_arg.exp();
        e / (1.0 + e)
    };

    let dig_dvg = if ln1p_exp_g > 0.0 {
        Self::GG * Self::EG * (vg_eff / ln1p_exp_g) * sigma_g
        // CG cancels: d/dVg of (ln1p_exp_g/CG)^EG = EG*(...)^(EG-1) * sigma_g
    } else {
        0.0
    };

    let dik_dvg = dik_d_veff_arg * Self::C;
    let g_g  = (dik_dvg - dig_dvg).max(1e-12);
    let g_ig = dig_dvg.max(1e-12);

    State { ip, ig, g_p, g_g, g_ig }
}
```

The `v_eff / ln1p_exp` trick in the derivative avoids computing an extra `powf(E-1)` — since `v_eff = (ln1p_exp/C)^E` we get `(ln1p_exp/C)^(E-1) = v_eff / (ln1p_exp/C) = C * v_eff / ln1p_exp`, absorbing the `1/C` factor cleanly. Same trick applies to `vg_eff / ln1p_exp_g` for the grid derivative.

Note that `g_g = dIp/dVg = dIk/dVg - dIg/dVg` — since `Ip = Ik - Ig` and both depend on `Vg`, their derivatives subtract. This means `g_g` can theoretically go negative if grid conduction is very strong relative to the transconductance, which is physically correct but worth guarding against with the `.max(1e-12)`.

### Safety clamping

Because Rust's `f64` already handles this correctly on its own:

```rust
let ln1p_exp = v_eff_arg.exp().ln_1p();
```

- For large positive `v_eff_arg`: `exp()` returns `inf`, and `inf.ln_1p() = inf` — which then gets clamped by the `.max(1e-12)` downstream anyway
- For large negative `v_eff_arg`: `exp()` returns `0.0`, and `0.0.ln_1p() = 0.0` — correct

The only genuine numerical concern is the **intermediate `exp()` overflow** corrupting the result before `ln_1p` can rescue it — but since `ln(1+exp(x)) ≈ x` for large `x`, you could instead write it the numerically stable way without any branching:

```rust
// softplus — numerically stable, no branches
let ln1p_exp = v_eff_arg.max(0.0) + (-v_eff_arg.abs()).exp().ln_1p();
```

This identity `ln(1+exp(x)) = max(x,0) + ln(1+exp(-|x|))` keeps the `exp()` argument always `≤ 0`, so it never overflows, and `ln_1p` gets an argument in `(0, 1]` where it's maximally accurate. No branches, no magic constants, works correctly for all inputs.

### Stamping

Given the `State`, you're stamping a **linearized companion model** at the current operating point. The triode has two ports: plate-cathode and grid-cathode.

The linearization is:

```
Ip(Vp, Vg) ≈ Ip0 + g_p*(Vp - Vp0) + g_g*(Vg - Vg0)
Ig(Vg)     ≈ Ig0 + g_ig*(Vg - Vg0)
```

Rearranged into a current source + conductance (Norton equivalent):

```
Ip = g_p*Vp + g_g*Vg + I_eq_p
Ig = g_ig*Vg          + I_eq_g

where:
  I_eq_p = Ip0 - g_p*Vp0 - g_g*Vg0   ← absorbs the operating point offset
  I_eq_g = Ig0 - g_ig*Vg0
```

In code:

```rust
fn stamp_triode(mna: &mut MNA<NS, M, PAD>, state: &State, mode: StampMode,
    n_plate: usize, n_grid: usize, n_cathode: usize)
{
    // ── A matrix (conductances) ───────────────────────────────────────────
    if matches!(mode, StampMode::AB) {
        // g_p between plate and cathode
        mna.stamp_conductance(n_plate, n_cathode, state.g_p);

        // g_g: transconductance — current flows plate-cathode, controlled by grid-cathode
        // This is a VCCS, not a simple conductance — stamp manually:
        let a = &mut mna.a;
        a[n_plate][n_grid]    += state.g_g;
        a[n_plate][n_cathode] -= state.g_g;
        a[n_cathode][n_grid]  -= state.g_g;
        a[n_cathode][n_cathode] += state.g_g;

        // g_ig between grid and cathode
        mna.stamp_conductance(n_grid, n_cathode, state.g_ig);
    }

    // ── B vector (equivalent current sources) ────────────────────────────
    // These go in every Newton iteration regardless of mode

    let vp = mna.x[n_plate]   - mna.x[n_cathode];
    let vg = mna.x[n_grid]    - mna.x[n_cathode];

    // Norton equivalent: I_eq = I_actual - G*V_current
    let i_eq_p = state.ip - state.g_p * vp - state.g_g * vg;
    let i_eq_g = state.ig - state.g_ig * vg;

    mna.stamp_current_source(n_plate,   n_cathode, i_eq_p);
    mna.stamp_current_source(n_grid,    n_cathode, i_eq_g);
}
```

The key thing to understand is **why `g_g` stamps as a VCCS rather than a conductance**:

```
stamp_conductance(p, k, g)  adds:  +g to a[p][p], -g to a[p][k]
                                   -g to a[k][p], +g to a[k][k]

but g_g is controlled by Vgk, not Vpk — so the column indices
point to the grid node, not the plate node:

  a[n_plate][n_grid]      += g_g   ← current out of plate, due to Vg
  a[n_plate][n_cathode]   -= g_g   ← due to Vk (cathode of control port)
  a[n_cathode][n_grid]    -= g_g   ← KCL at cathode
  a[n_cathode][n_cathode] += g_g
```

And the Newton iteration converges because each iteration the `i_eq` terms pull the RHS toward consistency with the current `x` — when `x` stops changing, `i_eq = I - G*V` exactly satisfies KCL everywhere.
