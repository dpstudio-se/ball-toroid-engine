# BT-Core Control Layer

**Self-organizing control for Ball-Toroid using a small local LLM**

This layer describes how a tiny local model controls the BT-Core and the Gen4 loop. It is inspired by bare-metal inference approaches (e.g. llm.asm style) but kept practical for this project.

## Models

| Model | Size | Role |
|-------|------|------|
| Qwen 0.6B (quantized) | ~400–600 MB | Main reasoning / patch suggestion |
| Eye LLM | 22 MB | Fast pattern + status recognition |

The Eye LLM is the fast front-end. It reads BT-Core.md and decides what the larger model should look at.

## Control Flow

1. Eye LLM reads `docs/BT-Core.md`
2. Detects status changes, missing [B2] items, or S-risk
3. Hands a short prompt to Qwen 0.6B
4. Qwen suggests a patch (text or markdown diff)
5. Gen4 loop checks the suggestion against locked anchors and S ≥ 0.72
6. If accepted, the patch is written back to BT-Core.md

## What the Eye LLM Watches

- Locked anchors (R, balls, 8 Hz, α)
- [B2] items that lack measured data
- Model variant borrow matrix
- S-value trend

## What Qwen 0.6B Is Allowed To Do

- Propose updates to the “Tested vs Missing” table
- Suggest new [B2] entries when data is incomplete
- Recommend which components can be borrowed between model variants
- Generate short status summaries

## What Neither Model May Do

- Change locked anchors without explicit human approval
- Raise or lower the S-threshold
- Invent measured data
- Break the Gen4 self-limiting rule

## Remote Connection

The control layer is passive. It does not run automatically in this repository. To activate it:

1. Run the Eye LLM against `docs/BT-Core.md`
2. Pass the result to Qwen 0.6B
3. Let Gen4 accept or reject the proposed patch
4. Commit the accepted change

## Status

This is a specification, not a running binary. No weights are included in the repository. The control logic is compatible with any local inference engine that can run a 0.6B model and a 22 MB classifier.

---

*The control layer is subordinate to the Gen4 loop. If S falls below 0.72, suggestions are rejected and the system stays at the locked baseline.*
