use camino::{Utf8Path, Utf8PathBuf};
use serde::{Deserialize, Serialize};

use crate::{
    ArtifactReference, ContextError, LoadedProject, NodeDefinition, ProjectLoadError,
    ProjectValidationError, TaskRuntimeInput, TransitionFeedback, WorkPacket, WorkRuntimeInput,
    WorkerReportBinding,
};

mod artifacts;
mod commands;
mod completion;
mod execution;
mod gates;
mod rename;
mod resume;
mod runs_ui;
pub(crate) use runs_ui::read_artifact_image;
mod store;
pub use runs_ui::{
    delete_run, get_run, get_run_workflow, list_runs, read_run_artifact, RunDetails, RunListItem,
};

pub use commands::{approve_node, complete_node, reject_node};
pub use completion::complete;
pub use execution::{execution_mutate, execution_next, execution_start, StartContext};
pub(crate) use execution::{StartArguments, StartTarget};
mod inline;
pub use gates::{approve, reject};
pub use inline::{execution_start_inline, InlineStep};
pub use rename::rename_run;
pub(crate) use resume::execution_resume_as;
pub use resume::{execution_new, execution_resume, execution_runs};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunSession {
    pub harness: String,
    pub session_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunState {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<u64>,
    pub run_id: String,
    pub name: String,
    pub workflow_name: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub inline: bool,
    pub request: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub start_context: Vec<ArtifactReference>,
    #[serde(default, skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub start_inputs: indexmap::IndexMap<String, String>,
    #[serde(default)]
    pub naming_pending: bool,
    pub current: CurrentWork,
    pub history: Vec<CompletedExecution>,
    pub next_execution_sequence: u64,
    pub project_root: Utf8PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<RunSession>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub superseded: bool,
}

impl RunState {
    pub fn is_finished(&self) -> bool {
        matches!(self.current, CurrentWork::Finished { .. })
    }

    /// Status shown to people: a superseded run reads as finished but stays resumable.
    pub fn display_status(&self) -> &'static str {
        match self.current {
            CurrentWork::Finished { .. } => "finished",
            _ if self.superseded => "finished",
            CurrentWork::HumanGate(_) => "waiting",
            CurrentWork::Task(_) | CurrentWork::Parallel(_) => "running",
        }
    }

    fn first_context(&self) -> &[ArtifactReference] {
        if self.history.is_empty() {
            &self.start_context
        } else {
            &[]
        }
    }

    pub(crate) fn allocate_execution_id(&mut self, gate: bool) -> Result<String, RuntimeError> {
        let sequence = self.next_execution_sequence;
        self.next_execution_sequence = sequence
            .checked_add(1)
            .ok_or_else(|| RuntimeError::InvalidState("execution sequence overflow".into()))?;
        Ok(format!("{}-{sequence}", if gate { "gate" } else { "task" }))
    }

    pub fn expect_execution(&self, expected: &str) -> Result<(), RuntimeError> {
        let current = match &self.current {
            CurrentWork::Task(record) | CurrentWork::Parallel(record) => &record.execution_id,
            CurrentWork::HumanGate(record) => &record.execution_id,
            CurrentWork::Finished { .. } => {
                return Err(RuntimeError::StaleExecution {
                    expected: expected.into(),
                    current: None,
                })
            }
        };
        if current != expected {
            return Err(RuntimeError::StaleExecution {
                expected: expected.into(),
                current: Some(current.clone()),
            });
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum CurrentWork {
    Task(ExecutionRecord),
    Parallel(ExecutionRecord),
    HumanGate(ExecutionRecord),
    Finished { node_id: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionRecord {
    pub node_id: String,
    pub execution_id: String,
    pub inputs: Vec<ArtifactReference>,
    pub outputs: Vec<ArtifactReference>,
    pub worker_reports: Vec<WorkerReportBinding>,
    #[serde(default)]
    pub output_digests: std::collections::BTreeMap<Utf8PathBuf, Option<String>>,
    #[serde(default)]
    pub worker_receipts: std::collections::BTreeMap<String, crate::WorkerResult>,
    #[serde(default)]
    pub invalid_worker_results: u32,
    pub feedback: Option<TransitionFeedback>,
    #[serde(default)]
    pub confirmed_execution_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompletedExecution {
    pub work: CurrentWork,
    pub outcome: Option<String>,
    pub reason: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum RuntimeError {
    #[error(transparent)]
    Project(#[from] ProjectLoadError),
    #[error(transparent)]
    Validation(#[from] ProjectValidationError),
    #[error(transparent)]
    Context(#[from] ContextError),
    #[error("filesystem error at {path}: {source}")]
    Io {
        path: Utf8PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid JSON at {path}: {source}")]
    Json {
        path: Utf8PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("invalid run name {name:?}: expected lowercase ASCII letters/digits separated by hyphens, max 64 characters")]
    InvalidName { name: String },
    #[error("unknown run ID {run_id:?}; select an existing run explicitly")]
    UnknownRun { run_id: String },
    #[error("duplicate persisted run ID {run_id:?}")]
    DuplicateRunId { run_id: String },
    #[error("run {name:?} already exists")]
    Collision { name: String },
    #[error("invalid persisted run state: {0}")]
    InvalidState(String),
    #[error("stale execution {expected:?}; current execution is {current:?}")]
    StaleExecution {
        expected: String,
        current: Option<String>,
    },
    #[error("stale run {expected:?}; current run is {current:?}")]
    StaleRun { expected: String, current: String },
    #[error("wrong Node {expected:?}; current Node is {current:?}")]
    WrongNode { expected: String, current: String },
    #[error("cannot locate the global config directory: {0}")]
    ConfigDir(String),
}

/// Absolute `config_dir()/runs`; the only place that decides where runs live.
pub fn runs_dir() -> Result<Utf8PathBuf, RuntimeError> {
    let config = crate::global_config::config_dir()
        .map_err(|error| RuntimeError::ConfigDir(error.message))?;
    let config =
        crate::project::absolute_root(&config).map_err(|source| path_error(&config, source))?;
    Ok(config.join("runs"))
}

pub fn run_dir(run_id: &str) -> Result<Utf8PathBuf, RuntimeError> {
    Ok(runs_dir()?.join(run_id))
}

pub(crate) fn canonical_project_root(root: &Utf8Path) -> Result<Utf8PathBuf, RuntimeError> {
    let absolute =
        crate::project::absolute_root(root).map_err(|source| path_error(root, source))?;
    let canonical =
        std::fs::canonicalize(&absolute).map_err(|source| path_error(&absolute, source))?;
    Utf8PathBuf::from_path_buf(canonical)
        .map_err(|_| RuntimeError::InvalidState(format!("project root is not UTF-8: {absolute}")))
}

pub(crate) fn valid_run_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
        })
        && !matches!(
            name,
            "con"
                | "prn"
                | "aux"
                | "nul"
                | "com1"
                | "com2"
                | "com3"
                | "com4"
                | "com5"
                | "com6"
                | "com7"
                | "com8"
                | "com9"
                | "lpt1"
                | "lpt2"
                | "lpt3"
                | "lpt4"
                | "lpt5"
                | "lpt6"
                | "lpt7"
                | "lpt8"
                | "lpt9"
        )
}

pub(crate) fn slugify_run_name(input: &str) -> Result<String, RuntimeError> {
    let mut name = input
        .to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_lowercase() && !c.is_ascii_digit())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    name.truncate(64);
    name = name.trim_end_matches('-').into();
    if name.is_empty() {
        return Err(RuntimeError::InvalidName { name: input.into() });
    }
    if !valid_run_name(&name) {
        name.push_str("-run");
    }
    Ok(name)
}

pub(crate) fn path_error(path: &Utf8Path, source: std::io::Error) -> RuntimeError {
    RuntimeError::Io {
        path: path.to_owned(),
        source,
    }
}

pub fn start(project: &LoadedProject, name: &str, request: &str) -> Result<RunState, RuntimeError> {
    let name = slugify_run_name(name)?;
    crate::validate_project(project)?;
    let store = store::RunStore::open(&project.project_root)?;
    store.ensure_start_available(Some(&name))?;
    start_prepared(project, &name, &name, request, false, &store)
}

pub fn start_workflow(
    root: &Utf8Path,
    workflow: &str,
    name: Option<&str>,
) -> Result<RunState, RuntimeError> {
    let name = name.map(slugify_run_name).transpose()?;
    let project = crate::load_project(root, workflow)?;
    crate::validate_project(&project)?;
    let store = store::RunStore::open(&project.project_root)?;
    store.ensure_start_available(name.as_deref())?;
    let run_id = store.allocate_run_id()?;
    let run_name = name.as_deref().unwrap_or(&run_id);
    start_prepared(&project, &run_id, run_name, "", name.is_none(), &store)
}

fn start_prepared(
    project: &LoadedProject,
    run_id: &str,
    name: &str,
    request: &str,
    naming_pending: bool,
    store: &store::RunStore,
) -> Result<RunState, RuntimeError> {
    let state = prepare_start_state(
        project,
        run_id,
        name,
        request,
        naming_pending,
        Default::default(),
    )?;
    store.publish(&state, |run| {
        artifacts::prepare_work_directories(&state, run)
    })?;
    store.run(run_id)
}

fn prepare_start_state(
    project: &LoadedProject,
    run_id: &str,
    name: &str,
    request: &str,
    naming_pending: bool,
    inherited: execution::InheritedInputs,
) -> Result<RunState, RuntimeError> {
    let node_id = &project.workflow.start;
    check_node_id(node_id, "Node")?;
    let state = RunState {
        started_at: None,
        updated_at: None,
        run_id: run_id.into(),
        name: name.into(),
        workflow_name: if project.authoring_root != project.project_root.join(".unelos") {
            format!("global/{}", project.workflow.name)
        } else {
            project.workflow.name.clone()
        },
        request: request.into(),
        from: inherited.from,
        start_context: inherited.context,
        start_inputs: inherited.inputs,
        inline: false,
        naming_pending,
        current: CurrentWork::Finished {
            node_id: node_id.clone(),
        },
        history: vec![],
        next_execution_sequence: 1,
        project_root: canonical_project_root(&project.project_root)?,
        session: None,
        superseded: false,
    };
    let state = artifacts::prepare_work(project, &state, node_id, None)?;
    crate::build_work_packet(project, artifacts::runtime_input(&state, project)?)?;
    Ok(state)
}

pub fn prepare_work(
    project: &LoadedProject,
    state: &RunState,
    node_id: &str,
    feedback: Option<TransitionFeedback>,
) -> Result<RunState, RuntimeError> {
    artifacts::prepare_work(project, state, node_id, feedback)
}

pub(crate) fn stored_runs(project_root: &Utf8Path) -> Result<Vec<RunState>, RuntimeError> {
    store::RunStore::open(project_root)?.runs()
}

pub(crate) fn run_is_finished(project_root: &Utf8Path, run_id: &str) -> Result<bool, RuntimeError> {
    Ok(store::RunStore::open(project_root)?
        .run(run_id)?
        .is_finished())
}

pub fn status(project_root: &Utf8Path, run_id: &str) -> Result<RunState, RuntimeError> {
    let store = store::RunStore::open(project_root)?;
    let state = store.run(run_id)?;
    if state.inline {
        load_run_project(&state)?;
    }
    Ok(state)
}

fn load_run_project(state: &RunState) -> Result<LoadedProject, RuntimeError> {
    let root = &state.project_root;
    Ok(if state.inline {
        let workflow = run_dir(&state.run_id)?.join("workflow.yaml");
        crate::project::load_inline_project(root, &workflow, None)?
    } else {
        crate::load_project(root, &state.workflow_name)?
    })
}
pub fn confirm_outputs(
    project_root: &Utf8Path,
    run_id: &str,
    expected_execution_id: &str,
) -> Result<RunState, RuntimeError> {
    let store = store::RunStore::open(project_root)?;
    let mut state = store.run(run_id)?;
    state.expect_execution(expected_execution_id)?;
    let record = match &mut state.current {
        CurrentWork::Task(record) | CurrentWork::Parallel(record) => record,
        _ => {
            return Err(RuntimeError::InvalidState(
                "output confirmation requires current task work".into(),
            ))
        }
    };
    for output in &record.outputs {
        artifacts::require_nonempty_file(&output.path).map_err(|cause| {
            RuntimeError::InvalidState(format!(
                "declared output {:?} at {} is unavailable: {cause}",
                output.name, output.path
            ))
        })?;
    }
    record.confirmed_execution_id = Some(expected_execution_id.into());
    store.update(&state)?;
    store.run(&state.run_id)
}

pub fn verify_outputs(
    project_root: &Utf8Path,
    run_id: &str,
    expected_execution_id: &str,
) -> Result<(), RuntimeError> {
    let store = store::RunStore::open(project_root)?;
    let state = store.run(run_id)?;
    verify_work_outputs(&state, expected_execution_id)
}

/// Verifies caller-supplied prepared state, not a persisted progression operation.
pub fn verify_work_outputs(
    state: &RunState,
    expected_execution_id: &str,
) -> Result<(), RuntimeError> {
    let run_path = run_dir(&state.run_id)?;
    store::validate_state(state)?;
    store::validate_artifacts(state, &run_path)?;
    state.expect_execution(expected_execution_id)?;
    let record = match &state.current {
        CurrentWork::Task(record) | CurrentWork::Parallel(record) => record,
        _ => {
            return Err(RuntimeError::InvalidState(
                "output verification requires current task work".into(),
            ))
        }
    };
    if record.confirmed_execution_id.as_deref() != Some(expected_execution_id) {
        return Err(RuntimeError::InvalidState(format!(
            "outputs for execution {expected_execution_id:?} have not been confirmed"
        )));
    }
    for output in record
        .outputs
        .iter()
        .chain(record.worker_reports.iter().map(|r| &r.report))
    {
        artifacts::require_nonempty_file(&output.path).map_err(|cause| {
            RuntimeError::InvalidState(format!(
                "declared output {:?} at {} is unavailable: {cause}",
                output.name, output.path
            ))
        })?;
    }
    artifacts::verify_freshness(record)?;
    Ok(())
}

pub fn next(project_root: &Utf8Path, run_id: &str) -> Result<WorkPacket, RuntimeError> {
    let store = store::RunStore::open(project_root)?;
    let state = store.run(run_id)?;
    let project = load_run_project(&state)?;
    crate::validate_project(&project)?;
    packet_for_state(&project, &state)
}

fn packet_for_state(project: &LoadedProject, state: &RunState) -> Result<WorkPacket, RuntimeError> {
    packet_for_snapshot(project, state, true)
}

fn packet_for_snapshot(
    project: &LoadedProject,
    state: &RunState,
    require_inputs: bool,
) -> Result<WorkPacket, RuntimeError> {
    let record = match &state.current {
        CurrentWork::Task(record)
        | CurrentWork::Parallel(record)
        | CurrentWork::HumanGate(record) => record,
        CurrentWork::Finished { node_id } => {
            let input = WorkRuntimeInput::Finished {
                run_id: state.run_id.clone(),
                node_id: node_id.clone(),
                ledger_path: run_dir(&state.run_id)?.join("ledger.md"),
            };
            return Ok(crate::build_work_packet(project, input)?);
        }
    };
    if require_inputs {
        artifacts::ensure_inputs_are_files(record)?;
        for context in state.first_context() {
            artifacts::require_regular_file(&context.path).map_err(|cause| {
                RuntimeError::InvalidState(format!(
                    "start context {} is unavailable: {cause}",
                    context.path
                ))
            })?;
        }
    }
    let node = project
        .workflow
        .nodes
        .get(&record.node_id)
        .ok_or_else(|| mismatch(&record.node_id, "current Node was removed"))?;
    let ledger_path = run_dir(&state.run_id)?.join("ledger.md");
    let input = match (&state.current, node) {
        (CurrentWork::Task(_), NodeDefinition::Task(task)) => {
            if !same_input_names(&task.inputs, &record.inputs, &project.workflow.inputs) {
                return Err(mismatch(&record.node_id, "task input declarations changed"));
            }
            WorkRuntimeInput::Task {
                input: task_input(
                    project,
                    state,
                    &record.node_id,
                    &record.execution_id,
                    record.inputs.clone(),
                    record.outputs.clone(),
                    record.feedback.clone(),
                ),
                ledger_path,
            }
        }
        (CurrentWork::Parallel(_), NodeDefinition::Parallel(parallel)) => {
            if !same_input_names(&parallel.inputs, &record.inputs, &project.workflow.inputs) {
                return Err(mismatch(
                    &record.node_id,
                    "parallel input declarations changed",
                ));
            }
            if record.worker_reports.len() != parallel.tasks.len() {
                return Err(mismatch(&record.node_id, "parallel worker count changed"));
            }
            let reports = record.worker_reports.clone();
            for (index, binding) in reports.iter().enumerate() {
                if binding.key != format!("worker-{}", index + 1) {
                    return Err(mismatch(&record.node_id, "parallel worker keys changed"));
                }
            }
            let aggregate_count = parallel.outputs.len();
            if record.outputs.len() != aggregate_count {
                return Err(mismatch(
                    &record.node_id,
                    "parallel output bindings changed",
                ));
            }
            WorkRuntimeInput::Parallel {
                input: task_input(
                    project,
                    state,
                    &record.node_id,
                    &record.execution_id,
                    record.inputs.clone(),
                    record.outputs.clone(),
                    record.feedback.clone(),
                ),
                worker_reports: reports,
                ledger_path,
            }
        }
        (CurrentWork::HumanGate(_), NodeDefinition::HumanGate(gate)) => {
            if !same_input_names(&gate.inputs, &record.inputs, &project.workflow.inputs) {
                return Err(mismatch(&record.node_id, "gate input declarations changed"));
            }
            WorkRuntimeInput::HumanGate {
                run_id: state.run_id.clone(),
                activation_id: record.execution_id.clone(),
                node_id: record.node_id.clone(),
                artifacts: record.inputs.clone(),
                ledger_path,
            }
        }
        _ => return Err(mismatch(&record.node_id, "current Node kind changed")),
    };
    let mut packet = crate::build_work_packet(project, input)?;
    if let (CurrentWork::Parallel(_), WorkPacket::Parallel(packet)) = (&state.current, &packet) {
        if packet.workers.len() != record.worker_reports.len() {
            return Err(mismatch(
                &record.node_id,
                "parallel worker bindings changed",
            ));
        }
        for (worker, saved) in packet.workers.iter().zip(&record.worker_reports) {
            if worker.key != saved.key || worker.outputs[0] != saved.report {
                return Err(mismatch(
                    &record.node_id,
                    "parallel worker artifact bindings changed",
                ));
            }
        }
    }
    let add_context = |inputs: &mut Vec<ArtifactReference>| {
        for reference in state.first_context() {
            if !inputs.iter().any(|input| input.path == reference.path) {
                inputs.push(reference.clone());
            }
        }
    };
    match &mut packet {
        WorkPacket::Task(task) => add_context(&mut task.packet.inputs),
        WorkPacket::Parallel(parallel) => {
            add_context(&mut parallel.inputs);
            for worker in &mut parallel.workers {
                add_context(&mut worker.inputs);
            }
        }
        WorkPacket::HumanGate(gate) => add_context(&mut gate.artifacts),
        WorkPacket::Finished(_) => {}
    }
    Ok(packet)
}

fn mismatch(node: &str, cause: &str) -> RuntimeError {
    RuntimeError::InvalidState(format!(
        "saved work for Node {node:?} is incompatible with live Workflow: {cause}"
    ))
}
fn same_input_names(names: &[String], bindings: &[ArtifactReference], declared: &[String]) -> bool {
    names
        .iter()
        .filter(|name| {
            !declared.contains(name) || bindings.iter().any(|binding| &binding.name == *name)
        })
        .map(String::as_str)
        .eq(bindings.iter().map(|binding| binding.name.as_str()))
}

pub(crate) fn missing_inputs(
    project: &LoadedProject,
    node_id: &str,
    bindings: &[ArtifactReference],
) -> Vec<String> {
    let names = match project.workflow.nodes.get(node_id) {
        Some(NodeDefinition::Task(node)) => &node.inputs,
        Some(NodeDefinition::Parallel(node)) => &node.inputs,
        Some(NodeDefinition::HumanGate(node)) => &node.inputs,
        _ => return vec![],
    };
    names
        .iter()
        .filter(|name| !bindings.iter().any(|binding| &binding.name == *name))
        .cloned()
        .collect()
}
fn task_input(
    project: &LoadedProject,
    state: &RunState,
    node: &str,
    task_id: &str,
    inputs: Vec<ArtifactReference>,
    outputs: Vec<ArtifactReference>,
    feedback: Option<TransitionFeedback>,
) -> TaskRuntimeInput {
    TaskRuntimeInput {
        run_id: state.run_id.clone(),
        task_id: task_id.into(),
        node_id: node.into(),
        request: state.request.clone(),
        missing_inputs: missing_inputs(project, node, &inputs),
        inputs,
        outputs,
        feedback,
    }
}
fn allocate_outputs(
    dir: &Utf8Path,
    node_id: &str,
    names: &[String],
) -> Result<Vec<ArtifactReference>, RuntimeError> {
    names
        .iter()
        .map(|name| {
            for part in name.split('/') {
                check_component(part, "artifact output")?;
            }
            Ok(ArtifactReference {
                name: name.clone(),
                path: dir.join(crate::compose::artifact_file_name(node_id, name)),
            })
        })
        .collect::<Result<Vec<_>, RuntimeError>>()
        .and_then(|outputs| {
            validate_paths(&outputs)?;
            Ok(outputs)
        })
}
pub(crate) fn check_node_id(id: &str, source: &str) -> Result<(), RuntimeError> {
    id.split('/')
        .try_for_each(|part| check_component(part, source))
}

pub(crate) fn node_dir(run_dir: &Utf8Path, node_id: &str) -> Utf8PathBuf {
    node_id
        .split('/')
        .fold(run_dir.to_owned(), |dir, part| dir.join(part))
}

fn check_component(component: &str, source: &str) -> Result<(), RuntimeError> {
    let upper = component
        .split('.')
        .next()
        .unwrap_or(component)
        .to_ascii_uppercase();
    let device = ["CON", "PRN", "AUX", "NUL"].contains(&upper.as_str())
        || (upper.len() == 4
            && ["COM", "LPT"].iter().any(|p| {
                upper.starts_with(p)
                    && upper.as_bytes()[3].is_ascii_digit()
                    && upper.as_bytes()[3] != b'0'
            }));
    if component.is_empty()
        || matches!(component, "." | "..")
        || component.ends_with(['.', ' '])
        || component
            .chars()
            .any(|c| c.is_control() || "<>:\"|?*\\/".contains(c))
        || device
    {
        return Err(RuntimeError::InvalidState(format!(
            "unsafe {source} path component {component:?}"
        )));
    }
    Ok(())
}
fn validate_paths(paths: &[ArtifactReference]) -> Result<(), RuntimeError> {
    let mut seen: Vec<String> = Vec::new();
    for path in paths {
        let normalized = path.path.as_str().to_lowercase().replace('\\', "/");
        if seen.iter().any(|old| {
            old == &normalized
                || old.starts_with(&(normalized.clone() + "/"))
                || normalized.starts_with(&(old.clone() + "/"))
        }) {
            return Err(RuntimeError::InvalidState(format!(
                "colliding artifact path {}",
                path.path
            )));
        }
        seen.push(normalized);
    }
    Ok(())
}
fn output_directories(base: &Utf8Path, outputs: &[ArtifactReference]) -> Vec<Utf8PathBuf> {
    let mut dirs = if outputs.is_empty() {
        Vec::new()
    } else {
        vec![base.to_owned()]
    };
    for output in outputs {
        let parent = output.path.parent().unwrap();
        let mut current = base.to_owned();
        if let Ok(relative) = parent.strip_prefix(base) {
            for component in relative.components() {
                current.push(component.as_str());
                dirs.push(current.clone());
            }
        }
    }
    dirs.sort();
    dirs.dedup();
    dirs
}

/// Points this test process at a private global config so runs never reach the real one.
#[cfg(test)]
pub(crate) fn isolate_test_config() {
    static CONFIG: std::sync::OnceLock<assert_fs::TempDir> = std::sync::OnceLock::new();
    CONFIG.get_or_init(|| {
        let config = assert_fs::TempDir::new().unwrap();
        std::env::set_var("UNELOS_CONFIG_DIR", config.path());
        config
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn node_ids_reject_unsafe_segments() {
        for id in ["a/..", "a//b", "/a", "a/", "a/CON", "a/b\\c"] {
            assert!(super::check_node_id(id, "Node").is_err(), "{id}");
        }
        assert!(super::check_node_id("a/b", "Node").is_ok());
    }

    use super::*;

    fn state() -> RunState {
        RunState {
            started_at: None,
            updated_at: None,
            run_id: "qa-run".into(),
            name: "qa-run".into(),
            workflow_name: "implement-feature".into(),
            inline: false,
            request: "Change color".into(),
            from: None,
            start_context: vec![],
            start_inputs: Default::default(),
            naming_pending: false,
            current: CurrentWork::Finished {
                node_id: "done".into(),
            },
            history: vec![],
            next_execution_sequence: 1,
            project_root: "/project".into(),
            session: None,
            superseded: false,
        }
    }

    #[test]
    fn execution_ids_allocate_monotonically_and_roundtrip() {
        let mut state = state();
        assert_eq!(state.allocate_execution_id(false).unwrap(), "task-1");
        assert_eq!(state.allocate_execution_id(false).unwrap(), "task-2");
        assert_eq!(state.allocate_execution_id(true).unwrap(), "gate-3");
        let bytes = serde_json::to_vec(&state).unwrap();
        assert!(std::str::from_utf8(&bytes)
            .unwrap()
            .contains("\"nodeId\":\"done\""));
        assert_eq!(serde_json::from_slice::<RunState>(&bytes).unwrap(), state);
    }

    #[test]
    fn current_execution_must_match_expected_identity() {
        let mut state = state();
        state.current = CurrentWork::Task(ExecutionRecord {
            node_id: "plan".into(),
            execution_id: "task-2".into(),
            inputs: vec![],
            outputs: vec![],
            worker_reports: vec![],
            output_digests: Default::default(),
            worker_receipts: Default::default(),
            invalid_worker_results: 0,
            feedback: None,
            confirmed_execution_id: None,
        });
        assert!(state.expect_execution("task-2").is_ok());
        assert!(state.expect_execution("task-1").is_err());
        state.current = CurrentWork::Finished {
            node_id: "done".into(),
        };
        assert!(state.expect_execution("task-2").is_err());
    }

    #[test]
    fn execution_sequence_overflow_is_an_error() {
        let mut state = state();
        state.next_execution_sequence = u64::MAX;
        assert!(state.allocate_execution_id(false).is_err());
    }

    #[test]
    fn finished_state_and_run_name_rules_are_derived_and_portable() {
        let mut state = state();
        assert!(state.is_finished());
        state.current = CurrentWork::Task(ExecutionRecord {
            node_id: "plan".into(),
            execution_id: "task-1".into(),
            inputs: vec![],
            outputs: vec![],
            worker_reports: vec![],
            output_digests: Default::default(),
            worker_receipts: Default::default(),
            invalid_worker_results: 0,
            feedback: None,
            confirmed_execution_id: None,
        });
        assert!(!state.is_finished());
        let max_name = "a".repeat(64);
        for valid in ["qa-run", "a1", max_name.as_str()] {
            assert!(valid_run_name(valid));
        }
        for invalid in ["", "../bad", "Upper", "a--b", "con", "nul"] {
            assert!(!valid_run_name(invalid));
        }
    }
}
