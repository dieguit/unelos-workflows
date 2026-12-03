---
name: ps-figure-it-out
description: "Design an auditable, evidence-led plan when no narrower workflow fits a large migration or multi-part task. Use when risk and scope need deliberate calibration."
---

# Figure it out

The workflow owns sequencing and gates. Before implementation, define a falsifiable done condition, quantified scope, key unknowns, and rigor proportionate to risk. Prefer more evidence for irreversible or broad-impact work and less for reversible low-stakes work.

Design small, independently verifiable units. Order high-risk unknowns first. Put the evidence path before dependent features. Fan out only across genuinely independent seams; the workflow owns that fan-out. Do not claim worktree isolation. Use checks and scratch locations from the project's docs (AGENTS.md/CLAUDE.md, README) and the run's brief.md.

Treat each unit as an experiment: state the hypothesis, make the smallest change, verify against the real artifact, then keep or revert. Use `ps-show-me-your-work` for an auditable trail when useful. A verdict is verified, not verified, or inconclusive; inconclusive is not a pass. Respect the task's declared outputs and outcomes.

<!-- Adapted from Pstack (MIT, Copyright (c) 2026 Lauren Tan). See NOTICE.md. -->
