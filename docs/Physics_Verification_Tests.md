# Physics Verification Tests

**Five independent calculations** based on locked parameters to demonstrate that the core kinematics and force values are grounded in standard classical mechanics.

All tests use only publicly available formulas and the locked geometric values. They can be reproduced by any engineer or physicist.

**Locked inputs**
- Mean torus radius: R = 0.198 m
- Ball diameter: Ø60 mm
- Number of balls: 8
- Rotational speed: 4500 rpm
- Ball mass (Si₃N₄, ρ ≈ 3.2 g/cm³): ≈ 0.36 kg
- Target shaft power: 100 kW
- Gear ratio: 21/13 ≈ 1.615

---

## Test 1 — Tangential velocity

\[
v = \omega R = \left(4500 \cdot \frac{2\pi}{60}\right) \cdot 0.198 \approx 93.3\,\text{m/s}
\]

**Result:** 93.3 m/s

---

## Test 2 — Centrifugal acceleration

\[
a = \frac{v^2}{R} = \frac{93.3^2}{0.198} \approx 44\,000\,\text{m/s}^2 = 44\,\text{km/s}^2
\]

**Result:** 44 km/s² (≈ 4500 g)

---

## Test 3 — Centrifugal force per ball

\[
F = m \cdot a \approx 0.36 \cdot 44000 \approx 15\,800\,\text{N}
\]

**Result:** ≈ 15.8 kN per ball  
Total radial load from 8 balls: ≈ 126 kN

---

## Test 4 — Kinetic energy (point-mass approximation)

\[
E_k \approx \frac12 \cdot 8 \cdot 0.36 \cdot 93.3^2 \approx 12.5\,\text{kJ}
\]

**Result:** ≈ 12.5 kJ stored in the circulating spheres at design speed.

---

## Test 5 — Output torque at 100 kW

After 21/13 reduction:

\[
n_\text{out} \approx 2786\,\text{rpm}, \quad T = \frac{P}{\omega_\text{out}} \approx 343\,\text{Nm}
\]

**Result:** ≈ 343 Nm at 2786 rpm

---

## Summary

| Test | Quantity | Result | Method |
|------|----------|--------|--------|
| 1 | Tangential speed | 93.3 m/s | \(v = \omega R\) |
| 2 | Centrifugal acceleration | 44 km/s² | \(a = v^2/R\) |
| 3 | Force per ball | 15.8 kN | \(F = ma\) |
| 4 | Kinetic energy | 12.5 kJ | Point-mass approx. |
| 5 | Output torque | 343 Nm | \(T = P/\omega\) |

These five results are pure classical mechanics. They confirm that the kinematic and force numbers published in the repository are consistent with standard physics. Contact stresses, AMB performance, and real efficiency remain [B2] until measured.

**Status:** Calculated from locked anchors. Reproducible.
