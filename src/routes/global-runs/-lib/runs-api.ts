import { trackedInvoke } from "@/lib/tauri"
import type { WorkflowDocument } from "@/lib/projects"

export type ArtifactReference = { name: string; path: string }
export type WorkerReportBinding = { key: string; report: ArtifactReference }
export type TransitionFeedback = {
  sourceNodeId: string
  sourceExecutionId: string
  outcome: string | null
  reason: string | null
  artifacts: ArtifactReference[]
}
export type ExecutionRecord = {
  nodeId: string
  executionId: string
  inputs: ArtifactReference[]
  outputs: ArtifactReference[]
  workerReports: WorkerReportBinding[]
  feedback: TransitionFeedback | null
}
export type CurrentWork =
  | ({ kind: "task" | "parallel" | "human-gate" } & ExecutionRecord)
  | { kind: "finished"; nodeId: string }
export type CompletedExecution = {
  work: CurrentWork
  outcome: string | null
  reason: string | null
}
/** Epoch milliseconds; absent on runs created before timestamps existed. */
export type RunState = {
  runId: string
  name: string
  workflowName: string
  /** Canonical folder of the project the run belongs to. */
  projectRoot: string
  request: string
  current: CurrentWork
  history: CompletedExecution[]
  /** The session that owned this run started another; still resumable. */
  superseded?: boolean
  /** Paths currently present in this run's artifact folder. */
  existingArtifactPaths?: string[]
  startedAt?: number | null
  updatedAt?: number | null
}
export type RunListItem = {
  runId: string
  name: string
  workflowName: string
  status: "running" | "waiting" | "finished"
  nodeId: string
  projectRoot: string
  startedAt?: number | null
  updatedAt?: number | null
}

export const listRuns = () => trackedInvoke<RunListItem[]>("list_runs")
export const getRun = (runId: string) => trackedInvoke<RunState>("get_run", { runId })
export const getRunWorkflow = (runId: string) =>
  trackedInvoke<WorkflowDocument>("get_run_workflow", { runId })
export const deleteRun = (runId: string) => trackedInvoke<void>("delete_run", { runId })
/** Only paths referenced by the run's own state are readable. */
export const readRunArtifact = (runId: string, path: string) =>
  trackedInvoke<string>("read_run_artifact", { runId, path })
