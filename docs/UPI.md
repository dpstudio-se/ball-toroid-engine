# UPI – Unified Project Interface

**Self-organizing status core for the Ball-Toroid Engine**

This file is the remote-accessible core. It shows what is locked, what is tested, what is missing, and what can be patched. It is designed to be read and updated by the Gen4 loop.

**Last updated:** 2026-12-29  
**Frequency anchor:** 8.00 Hz (primary) / 7.83 Hz (Schumann)  
**S-threshold:** ≥ 0.72

---

## Core Status

| Layer | Status | Notes |
|-------|--------|-------|
| Geometry & kinematics | Locked | R = 198 mm, 8 × Ø60 mm, 45° |
| Gen4 loop | Active | trip-trapp-trull |
| Formal verification | Partial | Lean 4 + Isabelle/HOL sensors present |
| Physical hardware | Not built | No load-tested hardware exists |
| Remote patch capability | Ready | This file + agent.md |

---

## Physics Anchors (Locked)

| Parameter | Value | Status |
|-----------|-------|--------|
| Mean radius R | 198.0 mm | Locked |
| Balls | 8 × Ø60 mm Si₃N₄ | Locked |
| Gear ratio | 21/13 | Locked |
| AMB gap | 0.40–0.60 mm | Spec |
| Vacuum mantle | 0.50–0.55 bar | Spec |
| Primary frequency | 8.00 Hz | Locked |
| Secondary frequency | 7.83 Hz | Locked |
| α (spiral accumulation) | 0.030 @ 8 Hz | Model |

---

## What Is Tested

| Item | Status | Evidence |
|------|--------|----------|
| Kinematic calculations | Verified | Formulas in physics spec |
| Control logic (cold-rig) | Implemented | firmware/ + verify_bench_csv.py |
| Gen4 loop logic | Defined | skills/trip-trapp-trull-loop/ |
| Hertz contact | [B2] | Analytical reference only |
| AMB dynamics | [B2] | Linear model |
| Efficiency | [B2] | Requires measured P_in,total |
| Physical bench | Not done | No hardware yet |

---

## Missing / Needs Filling

| Item | Priority | Action needed |
|------|----------|---------------|
| Track conformity k_c | High | Lock value + FEM |
| Measured P_in,total | High | Cold-rig measurement |
| Hertz FEM validation | High | Run FEM against analytical |
| AMB closed-loop validation | Medium | Bench test |
| Thermal map under load | Medium | Measurement |
| α under real conditions | Low | Measure density/phase drift |

---

## Model Variants Status

| Model | Physics compatible | Tested | Can borrow from baseline |
|-------|--------------------|--------|---------------------------|
| Baseline toroid | Yes | Partial | — |
| ∞-path | Partial | Concept only | Geometry, AMB, gear |
| Dual / Hybrid | Partial | Concept only | Geometry, AMB, gear |
| Halbach | Partial | Calculation only | Geometry, gap |

---

## Remote Connection Guide

To connect to the core:

1. Read this file (`docs/UPI.md`)
2. Read `docs/agent.md` for locked formulas
3. Check Gen4 loop in `skills/trip-trapp-trull-loop/`
4. Patch by updating this file or submitting a PR that passes S ≥ 0.72

**Patch rule:**  
Any change must either raise or hold S and must not break locked anchors.

---

## Quick Status Summary

- **What works:** Geometry, kinematics, control logic structure, Gen4 framework
- **What is model-only:** Hertz, efficiency, AMB dynamics, α under load
- **What is missing:** Physical hardware, measured efficiency, locked k_c, FEM validation
- **What can be patched remote:** This UPI, agent.md, physics specs (within Gen4 rules)

---

*This UPI is self-limiting. If S falls below 0.72, the system collapses toward the locked Gen1 baseline. Update this file when new measured data arrives.*
