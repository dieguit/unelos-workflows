use super::{
    artifacts, completion, gates, packet_for_state, store, CurrentWork, RunSession, RunState,
};
use crate::{
    parse_parallel_results, parse_worker_result, read_brief, render_execution_package,
    ArtifactReference, CompletionControl, ExecutionError, ExecutionIdentity, ExecutionOperation,
    ExecutionPackage, InlineStep, LoadedProject, RuntimeError, WorkPacket, WorkerStatus,
};
use camino::Utf8Path;
use indexmap::IndexMap;

fn project_for(state: &RunState) -> Result<LoadedProject, ExecutionError> {
    let project = super::load_run_project(state)?;
    crate::validate_project(&project).map_err(RuntimeError::from)?;
    Ok(project)
}

pub(super) fn package_from_state(
    project: &LoadedProject,
    state: &RunState,
) -> Result<ExecutionPackage, ExecutionError> {
    let packet = packet_for_state(project, state)?;
    let path = super::run_dir(&state.run_id)?.join("ledger.md");
    let brief = match std::fs::read_to_string(&path) {
        Ok(text) => read_brief(&text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(super::path_error(&path, error).into()),
    };
    let mut package = render_execution_package(Some(packet), vec![], brief.as_deref())?;
    filter_receipts(&mut package, state);
    if state.is_finished() {
        package.handoff = finished_handoff(state);
    }
    Ok(package)
}

fn finished_handoff(state: &RunState) -> Option<crate::FinishedHandoff> {
    let artifact = artifacts::completed_outputs(state)
        .find(|artifact| artifact.name.rsplit('/').next() == Some("handoff.yaml"))?;
    let parse = || -> Result<serde_json::Value, ExecutionError> {
        let invalid = |error: String| ExecutionError::protocol("invalid_handoff", error);
        artifacts::require_regular_file(&artifact.path).map_err(invalid)?;
        let text = std::fs::read_to_string(&artifact.path)
            .map_err(|e| super::path_error(&artifact.path, e))?;
        let value: serde_yaml_ng::Value =
            serde_yaml_ng::from_str(&text).map_err(|e| invalid(e.to_string()))?;
        if value.get("from").is_some() {
            return Err(invalid("handoff.yaml must not set from".into()));
        }
        let value = serde_json::to_value(value).map_err(|e| invalid(e.to_string()))?;
        let mut args: StartArguments =
            serde_json::from_value(value).map_err(|e| invalid(e.to_string()))?;
        if let Some(name) = &args.name {
            super::slugify_run_name(name)?;
        }
        args.from = Some(state.run_id.clone());
        load_start(&state.project_root, args.target()?, &args.context())?;
        context_sources(state, args.context.as_deref().unwrap_or_default())?;
        args.from = None;
        serde_json::to_value(args).map_err(|e| invalid(e.to_string()))
    };
    let (arguments, error) = match parse() {
        Ok(arguments) => (Some(arguments), None),
        Err(error) => (None, Some(error.to_string())),
    };
    Some(crate::FinishedHandoff {
        path: artifact.path.clone(),
        arguments,
        error,
    })
}

pub(super) fn filter_receipts(package: &mut ExecutionPackage, state: &RunState) {
    if let CurrentWork::Parallel(record) = &state.current {
        package
            .worker_prompts
            .retain(|prompt| !record.worker_receipts.contains_key(&prompt.key));
    }
}

fn assert_identity(state: &RunState, expected: &ExecutionIdentity) -> Result<(), ExecutionError> {
    let valid = match (&state.current, expected) {
        (
            CurrentWork::Task(record),
            ExecutionIdentity::Task {
                run_id,
                node_id,
                task_id,
            },
        ) => {
            run_id == &state.run_id && node_id == &record.node_id && task_id == &record.execution_id
        }
        (
            CurrentWork::HumanGate(record),
            ExecutionIdentity::HumanGate {
                run_id,
                node_id,
                activation_id,
            },
        ) => {
            run_id == &state.run_id
                && node_id == &record.node_id
                && activation_id == &record.execution_id
        }
        (
            CurrentWork::Parallel(record),
            ExecutionIdentity::Parallel {
                run_id,
                node_id,
                task_id,
            },
        ) => {
            run_id == &state.run_id && node_id == &record.node_id && task_id == &record.execution_id
        }
        _ => false,
    };
    if !valid {
        return Err(ExecutionError::protocol(
            "stale_execution",
            "Expected execution is no longer current; read state, never blindly retry",
        ));
    }
    Ok(())
}

pub fn execution_next(root: &Utf8Path, run_id: &str) -> Result<ExecutionPackage, ExecutionError> {
    let store = store::RunStore::open(root)?;
    let state = store.run(run_id)?;
    package_from_state(&project_for(&state)?, &state)
}

pub fn execution_start(
    root: &Utf8Path,
    workflow: &str,
    name: Option<&str>,
    request: &str,
    context: Option<&StartContext>,
) -> Result<ExecutionPackage, ExecutionError> {
    start_project(
        root,
        StartTarget::Workflow(workflow),
        name,
        request,
        context,
        None,
    )
}

#[derive(Debug, Default)]
pub struct StartContext {
    pub from: Option<String>,
    pub context: Option<Vec<String>>,
    pub inputs: Option<IndexMap<String, String>>,
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartArguments {
    #[serde(skip_serializing_if = "Option::is_none")]
    workflow: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    steps: Option<Vec<InlineStep>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    request: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    from: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    context: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inputs: Option<IndexMap<String, String>>,
}

impl StartArguments {
    pub(crate) fn target(&self) -> Result<StartTarget<'_>, ExecutionError> {
        match (self.workflow.as_deref(), self.steps.as_deref()) {
            (Some(workflow), None) => Ok(StartTarget::Workflow(workflow)),
            (None, Some(steps)) => Ok(StartTarget::Steps(steps)),
            _ => Err(ExecutionError::protocol(
                "invalid_control",
                "Provide exactly one of workflow or steps",
            )),
        }
    }

    fn context(&self) -> StartContext {
        StartContext {
            from: self.from.clone(),
            context: self.context.clone(),
            inputs: self.inputs.clone(),
        }
    }

    pub(crate) fn start(
        &self,
        root: &Utf8Path,
        session: &RunSession,
    ) -> Result<ExecutionPackage, ExecutionError> {
        start_project(
            root,
            self.target()?,
            self.name.as_deref(),
            self.request.as_deref().unwrap_or_default(),
            Some(&self.context()),
            Some(session),
        )
    }
}

pub(crate) enum StartTarget<'a> {
    Workflow(&'a str),
    Steps(&'a [InlineStep]),
}

#[derive(Default)]
pub(super) struct InheritedInputs {
    pub(super) from: Option<String>,
    pub(super) context: Vec<ArtifactReference>,
    pub(super) inputs: IndexMap<String, String>,
}

struct StartProject {
    project: LoadedProject,
    inline: Option<(String, String)>,
    inputs: IndexMap<String, String>,
}

fn invalid_context(message: impl Into<String>) -> ExecutionError {
    ExecutionError::protocol("invalid_start_context", message)
}

fn load_start(
    root: &Utf8Path,
    target: StartTarget<'_>,
    context: &StartContext,
) -> Result<StartProject, ExecutionError> {
    if context.from.is_none() && (context.context.is_some() || context.inputs.is_some()) {
        return Err(invalid_context("context and inputs require from"));
    }
    let names = context.context.as_deref().unwrap_or_default();
    let mut inputs = context.inputs.clone().unwrap_or_default();
    let (project, inline) = match target {
        StartTarget::Workflow(workflow) => (
            crate::load_project(root, workflow).map_err(RuntimeError::from)?,
            None,
        ),
        StartTarget::Steps(steps) => {
            if context.inputs.is_some() {
                return Err(invalid_context("inline runs map inputs on each step"));
            }
            let (definition, label) = super::inline::synthesize(root, steps, names, &mut inputs)?;
            let text = serde_yaml_ng::to_string(&definition).map_err(|e| {
                ExecutionError::protocol(
                    "invalid_steps",
                    format!("cannot serialize inline workflow: {e}"),
                )
            })?;
            let path = super::runs_dir()?.join("workflow.yaml");
            let project = crate::project::load_inline_project(root, &path, Some(&text))
                .map_err(RuntimeError::from)?;
            (project, Some((label, text)))
        }
    };
    crate::validate_project(&project).map_err(RuntimeError::from)?;
    for (name, source) in &inputs {
        if !project.workflow.inputs.contains(name) {
            return Err(invalid_context(format!("unknown workflow input {name:?}")));
        }
        if !names.contains(source) {
            return Err(invalid_context(format!(
                "input {name:?} references {source:?}, which is not listed in context"
            )));
        }
    }
    Ok(StartProject {
        project,
        inline,
        inputs,
    })
}

fn context_sources<'a>(
    predecessor: &'a RunState,
    names: &[String],
) -> Result<IndexMap<String, &'a Utf8Path>, ExecutionError> {
    names
        .iter()
        .map(|name| {
            let path = artifacts::completed_outputs(predecessor)
                .chain(&predecessor.start_context)
                .find(|output| output.name == *name)
                .map(|output| output.path.as_path())
                .ok_or_else(|| {
                    invalid_context(format!(
                        "run {} has no artifact {name:?}",
                        predecessor.run_id
                    ))
                })?;
            artifacts::require_regular_file(path).map_err(|e| {
                invalid_context(format!(
                    "artifact {name:?} from run {} is unavailable: {e}",
                    predecessor.run_id
                ))
            })?;
            Ok((name.clone(), path))
        })
        .collect()
}

pub(super) fn start_project(
    root: &Utf8Path,
    target: StartTarget<'_>,
    name: Option<&str>,
    request: &str,
    context: Option<&StartContext>,
    session: Option<&RunSession>,
) -> Result<ExecutionPackage, ExecutionError> {
    let name = name.map(super::slugify_run_name).transpose()?;
    let store = store::RunStore::open(root)?;
    store.ensure_start_available(name.as_deref())?;
    let empty = StartContext::default();
    let context = context.unwrap_or(&empty);
    let StartProject {
        project,
        inline,
        inputs,
    } = load_start(root, target, context)?;
    let predecessor = context
        .from
        .as_deref()
        .map(|from| store.run(from))
        .transpose()?;
    let sources = predecessor
        .as_ref()
        .map(|from| context_sources(from, context.context.as_deref().unwrap_or_default()))
        .transpose()?
        .unwrap_or_default();
    let run_id = store.allocate_run_id()?;
    let run = store.run_dir(&run_id);
    let folder = (1..)
        .map(|n| format!("start-context-{n}"))
        .find(|folder| {
            !project
                .workflow
                .nodes
                .keys()
                .any(|id| id.split('/').next().unwrap().eq_ignore_ascii_case(folder))
        })
        .expect("finite node IDs");
    let inherited = InheritedInputs {
        from: context.from.clone(),
        context: sources
            .iter()
            .enumerate()
            .map(|(index, (name, path))| ArtifactReference {
                name: name.clone(),
                path: run
                    .join(&folder)
                    .join(index.to_string())
                    .join(path.file_name().unwrap()),
            })
            .collect(),
        inputs,
    };
    let mut state = super::prepare_start_state(
        &project,
        &run_id,
        name.as_deref().unwrap_or(&run_id),
        request,
        name.is_none(),
        inherited,
    )?;
    if let Some((label, _)) = &inline {
        state.inline = true;
        state.workflow_name.clone_from(label);
    }
    state.session = session.cloned();
    let packet = super::packet_for_snapshot(&project, &state, false)?;
    let package = render_execution_package(Some(packet), vec![], None)?;
    let superseded = session
        .map(|session| store.session_runs(session))
        .transpose()?
        .unwrap_or_default();
    store
        .publish(&state, |run| {
            if let Some((_, text)) = inline {
                let path = run.join("workflow.yaml");
                store::atomic_write(&path, text.as_bytes())?;
            }
            for (reference, source) in state.start_context.iter().zip(sources.values()) {
                let directory = reference.path.parent().unwrap();
                std::fs::create_dir_all(directory).map_err(|e| super::path_error(directory, e))?;
                std::fs::copy(source, &reference.path)
                    .map_err(|e| super::path_error(&reference.path, e))?;
            }
            artifacts::prepare_work_directories(&state, run)?;
            // Last step, once every publish check passed, so a rejected start leaves other runs alone.
            store.supersede(superseded)
        })
        .map_err(|error| ExecutionError::after_commit(error.into()))?;
    Ok(package)
}

fn execution_mutate_inner(
    root: &Utf8Path,
    run_id: &str,
    operation: ExecutionOperation,
    control: &CompletionControl,
) -> Result<ExecutionPackage, ExecutionError> {
    let store = store::RunStore::open(root)?;
    let mut state = store.run(run_id)?;
    assert_identity(&state, &control.expected)?;
    let project = project_for(&state)?;
    let candidate = match operation {
        ExecutionOperation::Complete => {
            let (CurrentWork::Task(record) | CurrentWork::Parallel(record)) = &state.current else {
                return Err(ExecutionError::protocol(
                    "invalid_control",
                    "Completion requires a Task",
                ));
            };
            if control.reason.is_some() {
                return Err(ExecutionError::protocol(
                    "invalid_control",
                    "Task completion cannot carry gate feedback",
                ));
            }
            let text = || {
                control.result_text.as_deref().ok_or_else(|| {
                    ExecutionError::protocol(
                        "invalid_worker_result",
                        "Completion requires the worker's final message, verbatim",
                    )
                })
            };
            let outcome = match packet_for_state(&project, &state)? {
                WorkPacket::Task(task) => {
                    let outcome = if task.packet.context.execution == crate::Execution::Subagent {
                        let result = parse_worker_result(text()?, &control.expected)?;
                        if result.status != WorkerStatus::Finished {
                            return Err(ExecutionError::protocol(
                                "invalid_worker_result",
                                "Only FINISHED work can complete",
                            ));
                        }
                        result.outcome
                    } else {
                        if control.result_text.is_some() {
                            return Err(ExecutionError::protocol(
                                "invalid_control",
                                "Main Tasks use summary, not resultText",
                            ));
                        }
                        control.outcome.clone()
                    };
                    let outcomes = &task.packet.context.outcomes;
                    if match &outcome {
                        Some(outcome) => !outcomes.contains(outcome),
                        None => !outcomes.is_empty(),
                    } {
                        return Err(ExecutionError::protocol(
                            "invalid_outcome",
                            format!(
                                "outcome {:?} is not declared; allowed: {}",
                                outcome,
                                if outcomes.is_empty() {
                                    "null".into()
                                } else {
                                    outcomes.join(", ")
                                }
                            ),
                        ));
                    }
                    outcome
                }
                WorkPacket::Parallel(parallel) => {
                    if control.outcome.is_some() {
                        return Err(ExecutionError::protocol(
                            "invalid_outcome",
                            "Parallel parents have no outcomes",
                        ));
                    }
                    let keys: Vec<String> =
                        parallel.workers.iter().map(|w| w.key.clone()).collect();
                    let results = if control
                        .result_text
                        .as_deref()
                        .unwrap_or("")
                        .trim()
                        .is_empty()
                        && record.worker_receipts.len() == keys.len()
                    {
                        vec![]
                    } else {
                        parse_parallel_results(text()?, &control.expected, &keys)?
                    };
                    for result in &results {
                        let key = result.worker_key.as_ref().unwrap();
                        if record.worker_receipts.contains_key(key) {
                            return Err(ExecutionError::protocol(
                                "invalid_worker_result",
                                format!("workerKey {key:?} already has a receipt"),
                            ));
                        }
                        let report = record
                            .worker_reports
                            .iter()
                            .find(|r| &r.key == key)
                            .unwrap();
                        artifacts::require_nonempty_file(&report.report.path).map_err(|cause| {
                            ExecutionError::protocol(
                                "missing_output",
                                format!("{}: {cause}", report.report.path),
                            )
                        })?;
                    }
                    let CurrentWork::Parallel(record) = &mut state.current else {
                        unreachable!()
                    };
                    for result in results {
                        record
                            .worker_receipts
                            .insert(result.worker_key.clone().unwrap(), result);
                    }
                    record.invalid_worker_results = 0;
                    // Save receipts even when the aggregates still need writing.
                    store.update(&state)?;
                    let CurrentWork::Parallel(record) = &state.current else {
                        unreachable!()
                    };
                    if record.worker_receipts.len() != keys.len() {
                        return package_from_state(&project, &state);
                    }
                    None
                }
                _ => unreachable!(),
            };
            let record = match &state.current {
                CurrentWork::Task(r) | CurrentWork::Parallel(r) => r,
                _ => unreachable!(),
            };
            for output in record
                .outputs
                .iter()
                .chain(record.worker_reports.iter().map(|r| &r.report))
            {
                artifacts::require_nonempty_file(&output.path).map_err(|cause| {
                    ExecutionError::protocol(
                        "missing_output",
                        format!("Required output unavailable: {} ({cause})", output.path),
                    )
                })?;
            }
            let mut confirmed = state.clone();
            if let CurrentWork::Task(record) | CurrentWork::Parallel(record) =
                &mut confirmed.current
            {
                record.confirmed_execution_id = Some(record.execution_id.clone());
            }
            completion::prepare_completion(
                &project,
                &confirmed,
                &record.execution_id,
                outcome.as_deref(),
                None,
            )?
        }
        ExecutionOperation::Approve | ExecutionOperation::Reject => {
            let CurrentWork::HumanGate(record) = &state.current else {
                return Err(ExecutionError::protocol(
                    "invalid_control",
                    "Decision requires a human gate",
                ));
            };
            if control.result_text.is_some()
                || control.outcome.is_some()
                || control.summary.is_some()
            {
                return Err(ExecutionError::protocol(
                    "invalid_control",
                    "Gate decisions cannot carry Task results/outcomes",
                ));
            }
            let (outcome, reason) = match operation {
                ExecutionOperation::Approve if control.reason.is_none() => ("approved", None),
                ExecutionOperation::Reject => (
                    "rejected",
                    Some(
                        control
                            .reason
                            .as_deref()
                            .filter(|s| !s.trim().is_empty())
                            .ok_or_else(|| {
                                ExecutionError::protocol(
                                    "invalid_control",
                                    "Rejection requires actionable feedback",
                                )
                            })?
                            .trim(),
                    ),
                ),
                _ => {
                    return Err(ExecutionError::protocol(
                        "invalid_control",
                        "Approval cannot carry a rejection reason",
                    ))
                }
            };
            gates::prepare_decision(&project, &state, &record.execution_id, outcome, reason)?
        }
    };
    // Resolve before publication: missing Brief/context must not partially advance state.
    let package = package_from_state(&project, &candidate)?;
    artifacts::prepare_work_directories(&candidate, &super::run_dir(&candidate.run_id)?)?;
    store
        .update(&candidate)
        .map_err(|error| ExecutionError::after_commit(error.into()))?;
    Ok(package)
}

pub fn execution_mutate(
    root: &Utf8Path,
    run_id: &str,
    operation: ExecutionOperation,
    control: &CompletionControl,
) -> Result<ExecutionPackage, ExecutionError> {
    let result = execution_mutate_inner(root, run_id, operation, control);
    if let Err(ExecutionError::Protocol {
        code: "invalid_worker_result",
        message,
    }) = &result
    {
        let store = store::RunStore::open(root)?;
        let mut state = store.run(run_id)?;
        assert_identity(&state, &control.expected)?;
        if let CurrentWork::Task(record) | CurrentWork::Parallel(record) = &mut state.current {
            record.invalid_worker_results = record.invalid_worker_results.saturating_add(1);
            let stop = record.invalid_worker_results >= 3;
            store.update(&state)?;
            if stop {
                return Err(ExecutionError::protocol(
                    "invalid_worker_result",
                    format!("{message}. Stop and tell the user."),
                ));
            }
        }
    }
    if result
        .as_ref()
        .err()
        .is_some_and(|error| error.code() != "invalid_worker_result")
    {
        let store = store::RunStore::open(root)?;
        let mut state = store.run(run_id)?;
        if assert_identity(&state, &control.expected).is_ok() {
            if let CurrentWork::Task(record) | CurrentWork::Parallel(record) = &mut state.current {
                if record.invalid_worker_results != 0 {
                    record.invalid_worker_results = 0;
                    store.update(&state)?;
                }
            }
        }
    }
    result
}
