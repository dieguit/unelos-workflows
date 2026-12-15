# Change

Use `change` for a local behavior change, `research` for a recommendation,
or `design` for an implementation strategy. The latter two also run inside
`change` when a decision needs a separate deliverable.

| Entry point | When to use it |
|---|---|
| `investigate` | Reproduce and explain an issue without fixing it. |
| `fix` | Investigate, then run `change` with the diagnosis. Stop if inconclusive. |
| `refactor` | Record a behavior baseline and require equivalent results after the change. |
| `review` | Independently assess a diff without modifying it. |
| `ship` | Review and prepare a release handoff, never publish. |

Copy `agents/`, `tasks/` and `workflows/` together into the project's
`.unelos/`, checking for name collisions first. The single-workflow importer
does not accept this pack. From the project, run `unelos inspect change` to
check the definition. For OpenCode V2, run `unelos install change --opencode v2`
to register the reviewer, then select `change` from `/unelos`.

The lead assesses, implements and verifies in one `build` task. It records
criteria and the most exposed existing behavior in the ledger before editing.
A routine change produces only `evidence.md` besides the ledger. On escalation
that file records why work stopped, not a successful verification. The decision
step adds a brief; an approved implementation writes `approved-evidence.md`.
Read-only intake and risk classification are instructions, not permission checks.
Low-risk work with direct proof skips review; a specific unresolved risk
calls for an independent reviewer.
Once a proposal enters the gate, approval routes to mandatory independent
review after implementation. A rejection returns to the decision step.

Review allows one repair and recheck. `blocked` means the work is **not**
verified; inspect the latest report and working tree before continuing.
No route publishes changes or rolls back local edits.
