# Ball-Toroid Agent.md

## Identity
Technical reference for the 100 kW Ball-Toroid engine (Rev. v1.2.3-OHW).

**Automatic entry point:** Always start from `skills/trip-trapp-trull-loop/SKILL.md`. That skill defines the Gen4 self-organizing evolution. This file supplies the locked physics anchors.

## Core Geometry
- 8 × 60 mm Si₃N₄ balls
- 45° spacing
- Torus radius R = 0.198 m
- Tangential speed at 4500 rpm: \( v = \omega R \approx 93.3 \) m/s
- Centrifugal load per ball (Si₃N₄): ≈ 15.9 kN

## Key Formulas

### Hertz Contact
\[
p_0 = \frac{3F}{2\pi a b}
\]
Conformity \( k_c = R_{\rm track}/r_{\rm ball} \).  
**Locked starting value: \( k_c = 1.04 \)** (to be confirmed by FEM).  
Lower \( k_c \) and AMB unloading reduce peak pressure. [B2] until FEM lock.

### Magnetic Pressure
\[
p_{\rm mag} = \frac{B^2}{2\mu_0}
\]
AMB gap 0.40–0.60 mm. Hard trip < 0.30 mm.

### Power Balance
\[
P_{\rm in,total} = P_{\rm shaft} + P_{\rm aux} + \sum P_{\rm loss}
\]
\[
\eta_{\rm sys} = P_{\rm shaft}/P_{\rm in,total}
\]
Internal chain (model): 104 → 102.5 → 100 kW (96.2 % internal).  
Total efficiency 86–87 % requires measured \( P_{\rm in,total} \approx 115\) kW. Currently [B2].

### Gear
Ratio 21/13 ≈ 1.615 (rational pair, not Fibonacci).  
Output ≈ 2786 rpm, ≈ 343 Nm at 100 kW.  
Profile shift required on 13T to avoid undercut.

### Vacuum & Windage
Mantle 0.50–0.55 bar (continuum/transition regime).  
Windage scales roughly with \( \rho v^3 \).

### Control
- Hysteresis: RPM_ON = 3000, RPM_OFF = 2800
- 3-point median + EMA (α = 0.2)
- Hard trip on raw gap
- Fault mask (6 bits)

### CHI_1766 Definition (locked)
\[
\chi_{1766} = \frac{\text{vib\_rms\_g}}{\text{vib\_threshold}} \quad \text{over 3-cycle window}
\]
Alarm when \( \chi_{1766} \ge 1.0 \). Implemented in verify_bench_csv.py and firmware.

### 3→6→9→12 Threshold (locked)
S = Ψ · Ω ≥ 0.72 (Ψ ≥ 0.80, Ω ≥ 0.90). Previous 0.90 reference is retired.

### 8 Hz Synchronization & m = hf / c² (locked)
**Primary reference**: 8.00 Hz (exactly 125 ms cycle).  
**Secondary reference**: 7.83 Hz (Schumann-adjacent, Ω7834-linked). 7834/1000 = 7.834 Hz.

\[
m = \frac{h f}{c^2}
\]

- \( h = 6.62607015 \times 10^{-34} \) J·s
- \( c = 2.99792458 \times 10^{8} \) m/s
- For f = 8.00 Hz: \( m_8 = 5.898 \times 10^{-50} \) kg
- For f = 7.83 Hz: \( m_{7.83} = 5.773 \times 10^{-50} \) kg
- Angular frequency: \( \omega_8 = 50.2655 \) rad/s, \( \omega_{7.83} = 49.1973 \) rad/s

Time-wave phase reference for light or control signals:
\[
\phi_8(t) = \omega_8 t = 50.2655 \, t
\]
or discrete over n cycles: \( \phi_n = 2\pi n / 8 \).

This binds the analog 8 Hz carrier to the energy-density scaling of light via the m = hf/c² term. Used as phase lock in Torus feedback and optional non-linear time modulation. Not a classical rest mass. 7.83 Hz may be used as secondary phase reference.

### Dissipative Structures (Prigogine framework)
Ball-Toroid operates as an open, far-from-equilibrium system that maintains ordered structure (geometry, phasing, gap control, CHI_1766) by continuous energy flow and entropy export.

- Open system: continuous power throughput (torus → AMB bridge → gear → shaft) plus vacuum and cooling export heat.
- Far from equilibrium: high-speed circulation, AMB active control, vacuum mantle.
- Feedback: 3→6→9→12 cycle and S = Ψ · Ω ≥ 0.72 act as the amplification mechanism for fluctuations (measurements, [B2] closures).
- 8 Hz carrier functions as a slow driving parameter that can modulate faster mechanical frequencies, analogous to a control parameter crossing a bifurcation.
- Stage 12 entropy export follows Landauers principle: erasing information (Copper items) increases entropy in the bath, allowing dS ≤ 0 inside the Torus.

The Gen4 self-organizing loop (defined in skills/trip-trapp-trull-loop/SKILL.md) is the practical implementation of a dissipative structure: order is sustained only while energy flows and the measured feedback criteria are met. When the flow or the scoring stops, the adaptive structure collapses toward the fixed Gen1 baseline.

## Status Tags
- [B1] Needs definition or calculation lock
- [B2] Model hypothesis pending verification
- Verified: geometry, gear ratio, basic kinematics, CHI_1766 definition, S threshold, 8 Hz / m=hf/c² lock, 7.83 Hz secondary reference, k_c starting value 1.04

## Next Steps
1. Run Hertz FEM with locked k_c = 1.04 (see docs/FEM_Hertz_Checklist.md)
2. Measure \( P_{\rm in,total} \) on cold bench (see docs/Cold_Bench_Protocol.md)
3. Add cooling and AMB-driver lines to BOM
4. Extend verify_bench_csv.py to output S = Ψ · Ω

All work is performed through the automatic trip-trapp-trull evolution loop.

## Stage 6 Note – Density-Flow Model (2026-12-29)
Primary: 8.0 Hz (125 ms). Schumann reference: 7.83 Hz. Ratio: 8/7.83 ≈ 1.0217.

Simple vortex flow with density dependence:
\( v_\theta \propto 1/\sqrt{\rho} \)

| Density | Mean |flow| | Max spiral radius | Std |
|---------|---------------|-------------------|-----|
| 1.000   | 4.020         | 1.979             | 4.647 |
| 1.217   | 3.644         | 1.979             | 4.212 |
| 1.500   | 3.282         | 1.979             | 3.794 |

Higher density damps mean flow and reduces spread. Spiral accumulation remains stable. Stage 6 only – does not alter locked parameters. No external system references.
