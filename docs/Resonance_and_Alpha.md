# Resonance Anchors and Spiral Accumulation Factor (α)

This document records the frequency anchors and the corresponding spiral accumulation factor α used in the Gen4 loop.

All values assume the design speed of 4500 rpm (75 rev/s) unless otherwise noted.

## Primary and Secondary Anchors

| Frequency | Period | Revolutions per cycle | Recommended α | Notes |
|-----------|--------|-----------------------|----------------|-------|
| 7.83 Hz (Schumann fundamental) | 127.7 ms | 9.58 | 0.029 | Secondary anchor |
| **8.00 Hz** | **125 ms** | **9.375** | **0.030** | **Primary anchor** |
| 8.20 Hz | 122.0 ms | 9.15 | 0.031 | Slightly higher |

## Schumann Overtones

| Overtone | Approx. frequency | α at 4500 rpm | Comment |
|----------|-------------------|------------------|---------|
| 2nd | 14.3 Hz | ≈ 0.054 | Near upper stability limit |
| 3rd | 20.8 Hz | ≈ 0.078 | Requires re-evaluation of S |

## Other Natural Electromagnetic Resonances

| Resonance | Frequency range | Relevance to α |
|-----------|-----------------|-------------------|
| Schumann fundamental | 7.83 Hz | Practically identical to 8 Hz |
| Alfvén / Pc1 | 0.2–5 Hz | Lower α, weaker accumulation |
| Pc3–Pc4 | 10–100 mHz | Negligible accumulation per cycle |

## Spiral Accumulation Model

\[
\rho(\theta) = \rho_0 \cdot e^{\alpha \theta / 2\pi}
\]

- α ≈ 0.03 keeps the density increase per 8 Hz cycle inside the Gen4 acceptance window (S ≥ 0.72).
- The difference between 7.83 Hz and 8.00 Hz is only Δα ≈ 0.001 and does not measurably affect the loop.

## Transferability

The locked geometric anchors (R = 198 mm, 8 × Ø60 mm Si₃N₄, AMB gap 0.40–0.60 mm, 21/13 gear, vacuum mantle) are independent of the choice between 7.83 Hz and 8.00 Hz. α and the frequency anchor may be borrowed between model variants provided the Gen4 S-threshold is respected.

---

*Values are model-based and subject to the Gen4 self-limiting loop. Update this file when new measured data become available.*
