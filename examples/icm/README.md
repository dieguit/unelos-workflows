# unelos-icm

A set of [Unelos](../../README.md) workflows for day to day development. Everything runs in your main session except code reviews.

- [Why](#why)
- [What's inside](#whats-inside)
- [Getting started](#getting-started)
- [Running the workflows](#running-the-workflows)
- [The workflows](#the-workflows)
- [Adapting it to your project](#adapting-it-to-your-project)
- [Evals](#evals)
- [Limits](#limits)

## Why

In [unelos-pstack](https://github.com/dieguit/unelos-pstack) I have 11 agents, in [unelos-factory](https://github.com/dieguit/unelos-factory) I have 8. For this one I wanted to see how far I could get with just one.

I was reading [Are Folders Replacing AI Agents?](https://medium.com/@ichigoSan/are-folders-replacing-ai-agents-d3560d24007e) and ended up reading the [ICM paper](https://arxiv.org/abs/2603.16021) and [Anthropic's article on when to fold subagents into your main agent loop](https://claude.com/resources/articles/building-agents-when-to-fold-subagents-into-your-main-agent-loop).

ICM stands for Interpretable Context Methodology. Basically you have a folder per step with instructions on what to read, what to do and where to leave the output for the next step. That's pretty much how tasks work in Unelos, so I skipped the folders.

What I wanted to try from Anthropic's article was getting rid of some of the handoffs. In the other packs, by the time an agent starts fixing a bug, another one has already gone through the code, reproduced the bug and figured out what's wrong. In most cases I'd rather have that same agent fix it.

I kept a separate agent for code reviews. I don't want the same agent that wrote the code to be the one reviewing it.

## What's inside

- **8 workflows.** You can start any of them directly.
- **2 agents.** [icm-lead](agents/icm-lead/agent.yaml) (that's your main session) and [icm-reviewer](agents/icm-reviewer/agent.yaml).
- **2 shared tasks.** [icm-implement](tasks/icm-implement/task.yaml) and [icm-verify](tasks/icm-verify/task.yaml). The rest are inline.

Everything is prefixed with `icm-` so you can have all three packs in the same project.

## Getting started

If you already have [Unelos set up](../../README.md#setting-things-up), there's no extra setup for models, skills or MCPs. Older versions of Unelos tell the main agent to delegate the implementation, so make sure you're up to date.

1. Copy the folders into your project's `.unelos/`. The importer expects a single workflow and this folder has 8. Run this from your project and change the first line to wherever you cloned this repo:

   ```sh
   pack=/path/to/unelos-workflows/examples/icm
   mkdir -p .unelos
   test -f .unelos/project.yaml || printf '{}\n' > .unelos/project.yaml
   cp -Rn "$pack/agents" "$pack/tasks" "$pack/workflows" .unelos/
   ```

2. Open the project in Unelos and run **Project settings > Build now**. Or, if you're using OpenCode V2 on Linux:

   ```sh
   cli="$HOME/.config/unelos/bin/unelos"
   "$cli" install icm-build --opencode v2
   "$cli" inspect icm-build
   ```

You only need to run `install` for `icm-build`. The only subagent to build is the reviewer.

`cp -Rn` won't overwrite your files. To update, diff your copy against this folder first. If you tried `examples/change`, finish any pending runs before removing the old definitions.

## Running the workflows

Type `/unelos` and pick a workflow, or tell it which one you want to run:

```text
/unelos icm-investigate why is the total in the dashboard different from the CSV?
/unelos icm-fix the dashboard is counting void invoices, the CSV is correct
/unelos icm-review review my branch against main
/unelos icm-build add a date filter to the invoices page
/unelos icm-refactor the dashboard and the export have the same filters, move them to one place
```

You don't need to run `icm-investigate` before `icm-fix`, or `icm-review` before `icm-ship`. They already do that.

## The workflows

| Workflow | When to use it | What it does |
|---|---|---|
| [icm-build](workflows/icm-build.yaml) | A new feature or a change to an existing one. | Checks what's affected, implements it and runs the tests. |
| [icm-investigate](workflows/icm-investigate.yaml) | Something's broken and you want to know why. | Tries to reproduce it and writes what it found in `investigation.md`. No fixes. |
| [icm-fix](workflows/icm-fix.yaml) | Same, but you want it fixed. | `icm-investigate` first, then `icm-build` with the same repro. Stops if the investigation is inconclusive. |
| [icm-refactor](workflows/icm-refactor.yaml) | The behavior should stay the same. | Runs the checks, saves the results in `baseline.md` and runs `icm-build` with that baseline. |
| [icm-research](workflows/icm-research.yaml) | You want to compare options. | Writes a recommendation in `research.md`, with sources and trade-offs. |
| [icm-design](workflows/icm-design.yaml) | You want to decide how to build something. | Writes `design.md` with the approach and how to test it. No implementation. |
| [icm-review](workflows/icm-review.yaml) | You want a code review. | Checks the diff and the callers, writes `review.md`. No fixes. |
| [icm-ship](workflows/icm-ship.yaml) | You're about to open a PR. | Runs `icm-review`, checks what's needed for release and writes the PR description in `handoff.md`. Doesn't open the PR. |

### How `icm-build` works

Initially I had two tasks, one to understand what needed to be done and another one to do it. Both ran in the same session and most of the time the first one just told Unelos to run the second one. I ended up merging them.

For a small change you usually get one task and one file, `evidence.md`, with what changed and how it was tested.

For bigger changes it can call `icm-research`, `icm-design` or both. If it needs to break an API, migrate data, change permissions, etc., it writes what it wants to do in `brief.md` and asks you to approve it. If you don't agree, tell it what to change and it goes back with your feedback.

If you had to approve it, it goes through code review. Otherwise the agent decides if it needs a review. There's only one round of fixes. If the reviewer still finds issues the workflow ends at `blocked` and you take it from there.

## Adapting it to your project

Edit your copy in `.unelos/`. A few things you might want to change:

- **How to run and test the project:** if you already have this in `AGENTS.md` or `CLAUDE.md` leave it there. No need to repeat it in every task.
- **What needs your approval:** `tasks/icm-implement/task.yaml` and the `decide` step in `workflows/icm-build.yaml`.
- **Code reviews:** `tasks/icm-verify/task.yaml` for reviews during implementation, `workflows/icm-review.yaml` for `icm-review` and `icm-ship`. If it's a rule for all reviews, put it in `agents/icm-reviewer/agent.yaml`.

Run **Build now** when you're done.

## Evals

I tried the two versions of `icm-build` and also gave the agent the same instructions without Unelos. On the two implementation tests, one task was faster than two. Without Unelos it was faster still.

One of the other tests had a note about a script that depended on the CLI output. Both workflows stopped to ask before changing it. Without Unelos, Haiku went ahead and changed it anyway. I haven't run enough cases to say how often that happens.

`cargo test -p unelos-core --test icm` tests the routes, approvals and files passed between steps. It doesn't call a model.

## Limits

- The agent still has to realize it needs your approval. Unelos enforces the gate once it gets there.
- Asking an agent not to edit files doesn't take away its write permissions.
- When you resume a run you get the ledger and the relevant files, not the whole conversation.
- `blocked` leaves any local changes in place. Nothing in this pack commits, pushes, opens a PR, merges or deploys.
