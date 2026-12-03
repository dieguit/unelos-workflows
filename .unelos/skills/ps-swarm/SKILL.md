---
name: ps-swarm
description: "Define safe slices, disjoint writes, and evidence-based reports for fixed parallel workers. Use when a workflow already has parallel nodes for coverage, exploration, or comparison."
---

# Swarm

The workflow owns fan-out, worker count, and aggregation. This skill defines how one worker executes its assigned slice; do not spawn workers or add graph steps.

Keep the assigned scope narrow. Respect the task's declared outputs and outcomes exactly. If writing, use only your assigned files; ensure parallel workers have disjoint write sets. Use project checks and surface-driving instructions from the project's docs (AGENTS.md/CLAUDE.md, README) and the run's brief.md. Record the exact revision and measurement method when the task asks for them.

Return a concise report with exactly one status: `PASS`, `ISSUES`, or `BLOCKED`, backed by evidence. `ISSUES` lists every defect you proved, with a reproduction command and observed result. `BLOCKED` means a real dependency prevents the assigned check. Never report a guess as a finding. Do not advance the Unelos run beyond your own task.

<!-- Adapted from Pstack (MIT, Copyright (c) 2026 Lauren Tan). See NOTICE.md. -->
