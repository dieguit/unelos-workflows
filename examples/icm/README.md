# unelos-icm

Eight [Unelos](../../README.md) workflows for everyday software development. The agent that reads the code also makes the change and tests it. A second agent gets a fresh look when independent review matters.

- [Why](#why)
- [What's inside](#whats-inside)
- [Getting started](#getting-started)
- [Running the workflows](#running-the-workflows)
- [The workflows](#the-workflows)
- [Adapting it to your project](#adapting-it-to-your-project)
- [Evals](#evals)
- [Limits](#limits)

## Why

Say you want a CLI to print “No items yet” instead of showing a blank line. That's a small change until you find a script that treats empty output as a signal. The agent that found the script already knows why it matters. Why have it summarize that discovery for a planner, then have the planner explain it to an implementer?

[Are Folders Replacing AI Agents?](https://medium.com/@ichigoSan/are-folders-replacing-ai-agents-d3560d24007e) brought together two ideas that shaped this pack:

- **Give each stage just the context it needs.** The name comes from Van Clief and McDermott's [Interpretable Context Methodology: Folder Structure as Agentic Architecture](https://arxiv.org/abs/2603.16021). Their numbered folders make the order of work, instructions and intermediate results easy to inspect. Here, Unelos routes define the order, tasks carry the instructions, and declared artifacts hold results worth keeping. You don't need a second directory tree to coordinate the work.
- **Keep closely related work in one conversation.** Anthropic's [When to fold subagents into your main agent loop](https://claude.com/resources/articles/building-agents-when-to-fold-subagents-into-your-main-agent-loop) describes how handoffs can lose context. This pack keeps assessment, implementation and testing together. Review is the exception: someone checking whether the change broke that script should look at the actual caller, not just the author's explanation.

In the CLI example, the lead can implement and test the message in one task if no consumer depends on the old behavior. If it finds the script, it should stop before editing, explain the trade-off and ask for approval. That's where Unelos earns its place.

## What's inside

- **8 workflows**, all directly selectable. Some also call each other.
- **2 agents**: [icm-lead](agents/icm-lead/agent.yaml) works in your session; [icm-reviewer](agents/icm-reviewer/agent.yaml) reviews independently.
- **2 shared tasks**: [icm-implement](tasks/icm-implement/task.yaml) assesses, implements and tests; [icm-verify](tasks/icm-verify/task.yaml) checks the result. Steps used only once live in their workflow.

All definition IDs start with `icm-`. No extra skills, MCP servers or model aliases are required.

## Getting started

Set up [Unelos in your harness](../../README.md#setting-things-up) first. Use a build that supports implementation in main-session tasks. The single-workflow importer doesn't take a pack, so copy the three directories together.

From the root of the project you want to test, set `pack` to this directory in your local clone:

```sh
pack=/path/to/unelos-workflows/examples/icm
mkdir -p .unelos
test -f .unelos/project.yaml || printf '{}\n' > .unelos/project.yaml
cp -Rn "$pack/agents" "$pack/tasks" "$pack/workflows" .unelos/
```

In the Unelos app, open the target project and select **Project settings → Build now**. Alternatively, for OpenCode V2 on Linux:

```sh
cli="$HOME/.config/unelos/bin/unelos"
"$cli" install icm-build --opencode v2
"$cli" inspect icm-build
```

The copy installs all eight definitions. The `install` command registers the shared reviewer for OpenCode. `cp -Rn` skips existing files, so compare your local `icm-*` files before updating an older installation.

**Upgrading from `examples/change`?** The old IDs won't be overwritten. Finish active runs first. After testing the new pack, retire the old definitions you installed and rebuild the harness. Check ownership before removing generic names like `review` or `fix`.

## Running the workflows

Enter `/unelos` in the target project, choose a workflow by name and describe the task. For a first test without implementation, choose `icm-investigate`.

```text
icm-investigate  Why do the dashboard and the CSV disagree on April's total?
icm-fix          Fix the mismatch. Both totals should exclude void invoices.
icm-review       Review this branch against main, especially date boundaries.
```

These are menu choices and example requests, not separate slash commands. When a gate appears, review the brief in chat. Approve the proposed scope or explain what needs to change. Rejection sends that feedback back to the decision step.

## The workflows

| Workflow | Use it when | What you get |
|---|---|---|
| [icm-build](workflows/icm-build.yaml) | You want new or changed behavior. | A local change and evidence of what passed, failed or wasn't checked. |
| [icm-investigate](workflows/icm-investigate.yaml) | You want an explanation before deciding whether to fix anything. | `investigation.md` with reproduction steps and evidence, or an inconclusive result. |
| [icm-fix](workflows/icm-fix.yaml) | Existing behavior is wrong. | Investigation followed by a fix and regression check. Stops if investigation is inconclusive. |
| [icm-research](workflows/icm-research.yaml) | A decision depends on facts you don't have. | `research.md` with sources, trade-offs and a recommendation or remaining questions. |
| [icm-design](workflows/icm-design.yaml) | You need to choose an implementation strategy. | `design.md` with constraints, a proposal and how to verify it. No implementation. |
| [icm-refactor](workflows/icm-refactor.yaml) | You want to change structure without changing behavior. | `baseline.md` and a comparison against the same checks after editing. |
| [icm-review](workflows/icm-review.yaml) | You want an independent assessment of a diff. | `review.md` with a clean verdict, actionable findings or an inconclusive result. |
| [icm-ship](workflows/icm-ship.yaml) | You want to prepare a PR. | Independent review, readiness checks and a draft in `handoff.md`. Nothing is published. |

### How the pieces fit

`icm-fix` passes an investigation to `icm-build`. `icm-refactor` passes a baseline instead. Both use the same implementation and verification rules.

```text
Routine change      build → done
Risk discovered     build → decide → approval → approved build → review
Evidence missing    decide → research or design → decide
Review finds a bug  review → repair → recheck → done or blocked
```

The lead keeps acceptance criteria in the run ledger. For routine work, `evidence.md` is the only required report. If work stops for a decision, that file explains why; it isn't proof of success. After approval, look for `approved-evidence.md` and `review.md`. An approved plan can still be wrong.

## Adapting it to your project

- Put build commands, test data setup and project conventions in your project's instructions.
- Add project-specific approval triggers to [icm-implement](tasks/icm-implement/task.yaml), such as changing a shared event schema. Keep the decision step in [icm-build](workflows/icm-build.yaml) consistent with them.
- Put checks that need a fresh pair of eyes in [icm-verify](tasks/icm-verify/task.yaml). Standalone reviews use [icm-review](workflows/icm-review.yaml), so update that workflow too if the rule applies to every review.

## Evals

From the Unelos repository root, run `cargo test -p unelos-core --test icm`. It exercises routing, artifact handoffs, approval, rejection and the one-repair limit. It doesn't grade model judgment.

In a small pilot, combining assessment and implementation saved a step on routine changes. It wasn't consistently faster when approval was needed. On the empty-output example, one model working from instructions alone edited the CLI despite the downstream script. Both Unelos variants reached the approval gate. These are examples of the trade-off, not a general benchmark.

## Limits

- The model must recognize risk. Unelos enforces the gate once reached; read-only instructions aren't filesystem permissions.
- A resumed run has the ledger and relevant files, not the full previous conversation. Record decisions that would be expensive to reconstruct.
- `blocked` doesn't roll back edits. Inspect the working tree and latest report before continuing.
- No workflow commits, pushes, opens a PR, merges or deploys.
