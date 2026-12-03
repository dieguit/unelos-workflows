---
name: ps-interrogate
description: "Adversarially review a change or design and return only findings proven by runnable evidence. Use when a review must challenge assumptions rather than offer style feedback."
---

# Interrogate

Review only the scope assigned by the workflow. Restate the intended behavior from the user's request and relevant project context. If intent is genuinely ambiguous, report the ambiguity rather than inventing a goal.

Try to break the change. A finding survives only if a command, focused test, or repro against the real code demonstrates a failure that violates the intent. Record the exact command, relevant output, expected behavior, and impact. Do not fix the change.

Use project checks and surface-driving instructions from the project's docs (AGENTS.md/CLAUDE.md, README) and the run's brief.md. The workflow owns reviewer fan-out and the confirm task must rerun each proposed repro; this skill does not spawn reviewers or add graph steps. Report no verified findings when none survive.

<!-- Adapted from Pstack (MIT, Copyright (c) 2026 Lauren Tan). See NOTICE.md. -->
