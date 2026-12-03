---
name: ps-blast-radius
description: "Find and verify what a change could break beyond its diff. Use before shipping risky changes or when a small diff hides broad compatibility effects."
---

# Blast radius

Find the consequential failure grep alone will not reveal. Read the change, affected contracts, and project profile. Trace boundaries such as persisted data, wire formats, flags, lifecycle timing, and downstream consumers.

Find the key fact on which safety depends. Prove it with the cheapest real execution: a focused test, script, or running surface. A plausible writeup is not proof. Use commands and the project's way to drive the surface from the project's docs (AGENTS.md/CLAUDE.md, README) and the run's brief.md.

Report what changed, the safety-critical fact and strongest evidence, confirmed risks with likelihood and impact, and risks checked and cleared. Mark anything not proven as unproven. The workflow owns parallel review and any confirm task; do not add steps.

<!-- Adapted from Pstack (MIT, Copyright (c) 2026 Lauren Tan). See NOTICE.md. -->
