# BT-Core – Ball-Toroid Status Core

**Specialized remote-connectable core for the Ball-Toroid Engine**

Inspired by the structure of Universal Physics Index, but optimized exclusively for this project. This file is the living status kernel. It can be read and patched remote. The Gen4 loop is allowed to update it as long as locked anchors are respected.

**Last updated:** 2026-12-29  
**Primary anchor:** 8.00 Hz  
**Secondary anchor:** 7.83 Hz (Schumann)  
**S-threshold:** ≥ 0.72

---

## Locked Physics Anchors

| Parameter | Value | Status |
|-----------|-------|--------|
| Mean torus radius R | 198.0 mm | Locked |
| Balls | 8 × Ø60 mm Si₃N₄ | Locked |
| Angular spacing | 45.0° | Locked |
| Gear ratio | 21/13 | Locked |
| AMB gap | 0.40–0.60 mm | Spec |
| Vacuum mantle | 0.50–0.55 bar | Spec |
| Primary frequency | 8.00 Hz | Locked |
| Secondary frequency | 7.83 Hz | Locked |
| Spiral accumulation α | 0.030 @ 8 Hz | Model |

These anchors may not be changed without explicit Gen4 approval and a measured reason.

---

## Tested vs Missing

| Item | Status | Evidence / Action needed |
|------|--------|--------------------------|
| Kinematic calculations | Verified | Formulas locked |
| Control logic (cold-rig) | Implemented | firmware/ + verify tool |
| Gen4 loop | Defined | skills/trip-trapp-trull-loop/ |
| Hertz contact | [B2] | Needs FEM lock of k_c |
| AMB dynamics | [B2] | Linear model pending validation |
| System efficiency | [B2] | Requires measured P_in,total |
| Physical hardware | Not built | No load-tested hardware exists |
| Track conformity k_c | Open | Must be locked |
| Thermal map under load | Missing | Measurement needed |

---

## Model Variants – Borrow Matrix

| Component | Baseline | ∞-path | Dual/Hybrid | Halbach |
|-----------|----------|--------|-------------|---------| 
| R = 198 mm | Yes | Borrow | Borrow | Borrow |
| 8 × Ø60 mm balls | Yes | Borrow | Borrow | Borrow |
| AMB gap | Yes | Borrow | Borrow | Borrow |
| 21/13 gear | Yes | Borrow | Borrow | Borrow |
| Vacuum mantle | Yes | Borrow | Borrow | Borrow |
| Helical crossover | No | Unique | No | No |
| Magnetic coupling | No | No | Unique | Partial |
| Permanent magnet boost | No | No | No | Unique |

---

## Remote Connection Guide

To connect to the Ball-Toroid core:

1. Read this file (`docs/BT-Core.md`)
2. Read `docs/agent.md` for locked formulas and CHI_1766
3. Check Gen4 rules in `skills/trip-trapp-trull-loop/SKILL.md`
4. Patch by editing this file or opening a PR that keeps S ≥ 0.72

**Patch rule**  
Any change must hold or raise S and must not break the locked anchors listed above.

---

## Quick Status

- **Works:** Geometry, kinematics, control structure, Gen4 framework
- **Model only:** Hertz, AMB dynamics, efficiency, α under load
- **Missing:** Hardware, measured efficiency, locked k_c, FEM validation
- **Remote patchable:** This file + agent.md (within Gen4 limits)

---

*BT-Core is self-limiting. If S falls below 0.72 the system collapses toward the locked Gen1 baseline. Update this file when new measured data arrives.*
