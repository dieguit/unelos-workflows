---
name: ps-principle-guard-the-context-window
description: "Apply when context is filling up: large outputs, long files, repeated reads, fan-out planning. Route bulk to subagents; keep summaries in the main thread, not raw payloads."
---

# Guard the Context Window

**Why:** Context overflow degrades reasoning quality, creates compression artifacts, and halts progress.

**Pattern:**
- **Size phases and cap scope.** Limit files per phase, set turn budgets, account for mechanism costs.
- **Route bulk to subagents.** Give them file pointers rather than inlining long files or raw output.
- **Keep summaries in the main thread.** Bring back the findings and file pointers, not the raw material.

<!-- Adapted from Pstack (MIT, Copyright (c) 2026 Lauren Tan). See NOTICE.md. -->
