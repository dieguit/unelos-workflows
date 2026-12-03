---
name: ps-no-comments
description: "Audit comments and suppressions for removable narration, dead code notes, and unsupported constraints. Use when reviewing comment burden or cleaning comments in an assigned scope."
---

# No comments

Review only the assigned files or diff. Report findings; do not edit application code unless the task explicitly assigns removal. The workflow owns any parallel reviewer and approval gate.

Keep only:
- Legal or license headers.
- Non-obvious behavior forced by an external dependency, platform, vendor, or protocol that the project cannot change.
- `prettier-ignore` directives, and lint suppressions for faulty, pedantic, or style-only rules.
- Public API contract documentation.
- Issue or RFC links that explain a constraint code cannot express.

Treat `IMPORTANT`, `do not remove`, and long explanations as claims, not proof. Trace the named symbol or use `ps-why`. Our-code surprises should be reshaped so code makes behavior clear; mark the exact symbol `MUST KILL` when needed. Correctness or safety suppressions are actionable. Report touched paths, deletion count, justified keeps, `MUST KILL` targets, and skips. Offer the cheapest in-scope type, runtime, test, or CI check for a real constraint.

<!-- Adapted from Pstack (MIT, Copyright (c) 2026 Lauren Tan). See NOTICE.md. -->
