---
name: ps-typescript-best-practices
description: "Use when reading, reviewing, or editing TypeScript or TSX. Apply type-system discipline and the repository's established runtime validation and test patterns."
---

# TypeScript best practices

Apply `ps-principle-type-system-discipline` first. Use the project's existing schema and test libraries; examples live in `references/patterns.md`.

| Rule | Guidance |
|---|---|
| Discriminated unions | Use a literal `kind` to make invalid combinations unrepresentable. Avoid optional-field bags. |
| Branded types | Brand primitives only when values could be confused. Validate at the boundary; never create a brand with an unchecked cast. |
| Constructive modeling | Choose types that encode invariants. Keep `T[]` when operations remain total; strengthen only when callers otherwise assert or throw. |
| External data | Treat as `unknown`. Parse at the boundary with the repository's schema library and infer the type from that schema. |
| Assertions | Avoid `as`. Find why inference fails, then narrow, validate, or model the boundary. |
| Narrowing | Prefer discriminants, then `in`, `typeof`/`instanceof`, truthful guards, and only lastly a validated assertion. |
| Type guards | Verify the full claim. Name them `isX` or `hasX`. |
| Exhaustiveness | Assign a switch's default value to `never` so new variants fail compilation. |
| `satisfies` | Prefer it to `as` for validation that preserves literal types. |
| Derived types | Prefer generated types and `Pick`, `Omit`, `Parameters`, `ReturnType`, `Awaited`, or `typeof` over duplicate declarations. |
| Arguments | Use named object arguments when positional order is error-prone. Skip allocation on measured hot paths. |
| Tests | Test user-visible behavior with real project primitives. Mock only what cannot run locally. |
| Telemetry | Use the project's structured logger; do not ship `console.log`. |

Validate external input once at its boundary, then trust the domain type inside. Use the project's documented commands and way to drive the surface.

<!-- Adapted from Pstack (MIT, Copyright (c) 2026 Lauren Tan). See NOTICE.md. -->
