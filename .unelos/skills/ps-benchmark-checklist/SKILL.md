---
name: ps-benchmark-checklist
description: "Assess whether a measured performance claim is trustworthy before reporting or acting on it. Use for benchmarks, speedup claims, regressions, or performance choices."
---

# Benchmark checklist

Write the exact claim first. Read the measurement code and use project-specific commands and environment from the project's docs (AGENTS.md/CLAUDE.md, README) and the run's brief.md. Treat numbers as evidence only after checking:

1. **Limiter:** Identify the bottleneck with a separate profiling run. Check whether the load generator saturated first.
2. **Tuning:** Match production builds, flags, data, versions, caches, and settings. Do not pick an untuned winner.
3. **Limits:** Check CPU, disk, and network bounds. Verify the claimed gain is possible for the part changed.
4. **Errors:** Count failures and verify outputs, not just their presence.
5. **Repeatability:** Alternate sides across at least five runs; report median and range. Call differences within noise inconclusive.
6. **Relevance:** Measure the end-to-end user path and show the microbenchmark's share.
7. **Work:** Prove the timed operation actually ran and its result was consumed.

Lead with faster, slower, no measurable difference, or inconclusive. Include units, run count, range, limiter, and evidence. A ballpark can use one run only when clearly labeled and error/work checks pass.

<!-- Adapted from Pstack (MIT, Copyright (c) 2026 Lauren Tan). See NOTICE.md. -->
