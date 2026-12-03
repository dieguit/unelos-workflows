---
name: ps-show-me-your-work
description: "Keep an auditable decision trail for long-running or unattended work. Use when a human will review choices after the work has moved on."
---

# Show me your work

Keep one append-only TSV decision log at the run's declared artifact location. Copy `references/decision-log-template.tsv` to begin. Use `scripts/log.sh` to append safe single-line rows.

Columns: `ts`, `phase`, `decision`, `why`, `evidence`, `result`. Log meaningful choices and checkpoints, not every action. Keep cells single-line; evidence is a path or link, not prose. Correct a wrong entry with a new row that supersedes it.

Keep the log in the run artifact directory unless the task explicitly asks for a committed record. At the end, check each row against the actual work and make sure its evidence resolves. The workflow owns the run and its outputs; this skill does not create new steps.

<!-- Adapted from Pstack (MIT, Copyright (c) 2026 Lauren Tan). See NOTICE.md. -->
