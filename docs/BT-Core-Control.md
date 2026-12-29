# BT-Core Control Layer

**Self-organizing control for Ball-Toroid using small local models**

This layer describes how small local models can control the BT-Core and the Gen4 loop. It references existing open-source projects for the inference and vision parts.

## Referenced Projects

| Project | Role | Size | Link |
|---------|------|------|------|
| llm.asm | Qwen3-0.6B inference in pure x86-64 assembly | ~33 KB binary | [alesha-pro/llm.asm](https://github.com/alesha-pro/llm.asm) |
| Mirage | 22 MB vision model (object + text + spatial relations) | ~22 MB | Described as 51.3M params, 2-bit quantized |
| llm-eyes | Tiny VLM service (Qwen3.5-0.8B) | ~1 GB | [tonyd2wild/2Wild-Vision-Mode](https://github.com/tonyd2wild/2Wild-Vision-Mode) |

## Control Flow

1. Eye model (Mirage or llm-eyes) reads images or status diagrams
2. Produces a short structured description
3. Qwen 0.6B (via llm.asm or any local engine) receives the description + current BT-Core.md
4. Suggests a patch to the status tables
5. Gen4 loop checks the suggestion against locked anchors and S ≥ 0.72
6. Accepted patches are written back

## What the Eye Model Watches

- Concept images in `docs/media/`
- Status tables in `docs/BT-Core.md`
- Visual indicators of missing data or [B2] items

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

The control layer is a specification. To activate it:

1. Run a local eye model against relevant images or BT-Core.md
2. Pass the result to a local Qwen 0.6B (llm.asm or other)
3. Let Gen4 accept or reject the proposed patch
4. Commit the accepted change

## Status

This is a specification, not a running binary. No weights are included in the repository. The control logic is compatible with the referenced open-source projects.

---

*The control layer is subordinate to the Gen4 loop. If S falls below 0.72, suggestions are rejected and the system stays at the locked baseline.*
