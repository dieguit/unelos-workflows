---
name: ps-arena
description: "Frame and judge competing implementations or designs with explicit criteria, blinded candidates, and a deliberate synthesis. Use when one attempt risks locking in the wrong shape."
---

# Arena

The workflow owns candidate fan-out, scratch locations, and gates. This skill gives the framing, judging, and synthesis rules for the assigned role; it adds no workflow steps.

Frame the artifact and derive 3–6 concrete, task-specific criteria before candidates are built. Keep candidate briefs equivalent and withhold the rubric from candidates when blinded judging matters. Candidates should use throwaway scratch directories under their assigned report directory. Unelos does not provide worktree isolation; never imply candidates are isolated.

Judge each candidate against each criterion, not by general impression. Prefer the base a maintainer can extend while preserving invariants; break ties with the cleaner boundary or smaller API. Read rationales, but judge the artifact. Graft only useful pieces by hand so the result stays coherent. Explain the base, accepted grafts, rejected ideas, dropouts, and verification evidence. If candidates diverge because the brief was underspecified, reframe rather than average them.

<!-- Adapted from Pstack (MIT, Copyright (c) 2026 Lauren Tan). See NOTICE.md. -->
