---
name: ps-tdd
description: "Use test-first for a bug with a clear, cheap local reproduction, or when the user explicitly requests TDD or a regression test. Skip when the test path is impractical."
---

# TDD bug fix

For a bug with a practical test path, encode the intended behavior before changing production code. Prefer the closest existing unit, component, integration, or regression test. Do not build broad harnesses or brittle mocks just to claim TDD.

1. Identify intended and current behavior, affected path, and smallest observable reproduction.
2. Add the narrowest behavior-focused test.
3. Run it before the fix and confirm it fails for the intended reason. Correct the test if it passes or fails for an unrelated reason.
4. Make the smallest root-cause fix that preserves nearby contracts.
5. Rerun the test and relevant project checks from the project's docs (AGENTS.md/CLAUDE.md, README) and the run's brief.md.

If a failing test is impractical, use the closest executable check and state why. Report the before/after evidence. Do not weaken valid assertions.

<!-- Adapted from Pstack (MIT, Copyright (c) 2026 Lauren Tan). See NOTICE.md. -->
