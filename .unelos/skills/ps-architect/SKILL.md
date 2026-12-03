---
name: ps-architect
description: "Sketch competing types, signatures, and module boundaries before non-trivial code so ownership and caller contracts stay clear. Use when a design choice could lock in costly structure."
---

# Architect

Before code, trace the systems and callers the change touches. Sketch two plausible shapes: types, signatures, and module boundaries. Choose the shape with one owner per piece of state, one clear way to perform each task, and the least knowledge required of callers. Redesign instead of adding another workaround when workarounds repeat.

Use `ps-arena` when the design is novel or contested. The workflow decides whether and when to run it; this skill adds no graph steps.

<!-- Adapted from Pstack (MIT, Copyright (c) 2026 Lauren Tan). See NOTICE.md. -->
