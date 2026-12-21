use std::collections::{BTreeMap, BTreeSet};

use camino::Utf8Path;
use indexmap::IndexMap;
use serde::Deserialize;

use crate::{
    ExecutionError, ExecutionPackage, HumanGateNode, NodeDefinition, StartContext, Transition,
    WorkflowDefinition, WorkflowNode,
};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(untagged, deny_unknown_fields, rename_all_fields = "camelCase")]
pub enum InlineStep {
    Workflow {
        workflow: String,
        #[serde(default, skip_serializing_if = "IndexMap::is_empty")]
        inputs: IndexMap<String, String>,
        #[serde(
            default,
            skip_serializing_if = "IndexMap::is_empty",
            deserialize_with = "crate::definitions::strict_string_map"
        )]
        on: IndexMap<String, String>,
    },
    Gate {
        gate: String,
    },
}

impl InlineStep {
    pub fn workflow(workflow: impl Into<String>) -> Self {
        Self::Workflow {
            workflow: workflow.into(),
            inputs: IndexMap::new(),
            on: IndexMap::new(),
        }
    }
}

pub fn execution_start_inline(
    root: &Utf8Path,
    steps: &[InlineStep],
    name: Option<&str>,
    request: &str,
    context: Option<&StartContext>,
) -> Result<ExecutionPackage, ExecutionError> {
    super::execution::start_project(
        root,
        super::StartTarget::Steps(steps),
        name,
        request,
        context,
        None,
    )
}

fn invalid(message: impl Into<String>) -> ExecutionError {
    ExecutionError::protocol("invalid_steps", message)
}

pub(super) fn synthesize(
    root: &Utf8Path,
    steps: &[InlineStep],
    context: &[String],
    context_inputs: &mut IndexMap<String, String>,
) -> Result<(WorkflowDefinition, String), ExecutionError> {
    let mut children = BTreeMap::new();
    for step in steps {
        if let InlineStep::Workflow { workflow, .. } = step {
            if !children.contains_key(workflow) {
                let project = crate::load_project(root, workflow)
                    .map_err(|e| invalid(format!("cannot load workflow {workflow:?}: {e}")))?;
                children.insert(workflow, project.workflow);
            }
        }
    }
    if children.is_empty() {
        return Err(invalid("inline run requires at least one workflow step"));
    }

    let stem = |workflow: &str| {
        workflow
            .strip_prefix("global/")
            .unwrap_or(workflow)
            .to_owned()
    };
    let mut gates = 0;
    let mut reserved: BTreeSet<_> = [
        "done",
        "stopped",
        "next",
        "stop",
        "workflow.yaml",
        "state.json",
        "ledger.md",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    reserved.extend(
        (1..=steps
            .iter()
            .filter(|s| matches!(s, InlineStep::Gate { .. }))
            .count())
            .map(|n| format!("gate-{n}")),
    );
    let stems: BTreeSet<_> = children.keys().map(|workflow| stem(workflow)).collect();
    let mut used = reserved.clone();
    let ids: Vec<_> = steps
        .iter()
        .map(|step| match step {
            InlineStep::Workflow { workflow, .. } => {
                let base = stem(workflow);
                if used.insert(base.clone()) {
                    return base;
                }
                (2..)
                    .map(|n| format!("{base}-{n}"))
                    .find(|id| !stems.contains(id) && used.insert(id.clone()))
                    .expect("finite workflow IDs")
            }
            InlineStep::Gate { .. } => {
                gates += 1;
                format!("gate-{gates}")
            }
        })
        .collect();

    let namespace = (1..)
        .map(|n| format!("start-context-{n}"))
        .find(|namespace| {
            !used.contains(namespace)
                && !children
                    .values()
                    .flat_map(|child| &child.inputs)
                    .any(|name| name.split('/').next() == Some(namespace.as_str()))
        })
        .expect("finite input names");
    let mut inputs = BTreeSet::new();
    let mut available = BTreeSet::new();
    let mut latest = BTreeMap::<String, String>::new();
    let mut nodes = IndexMap::new();
    let mut stopped = false;
    let mut labels = Vec::new();
    for (index, step) in steps.iter().enumerate() {
        let id = &ids[index];
        let next = ids.get(index + 1).map(String::as_str).unwrap_or("done");
        let node = match step {
            InlineStep::Workflow {
                workflow,
                inputs: overrides,
                on,
            } => {
                labels.push(workflow.as_str());
                let child = &children[workflow];
                for (name, source) in overrides {
                    if !child.inputs.contains(name) {
                        return Err(invalid(format!("step {id:?}: unknown input {name:?}")));
                    }
                    if !available.contains(source)
                        && !inputs.contains(source)
                        && !context.contains(source)
                    {
                        return Err(invalid(format!("step {id:?}: input {name:?} has no earlier output or declared input {source:?}")));
                    }
                }
                let bindings = child
                    .inputs
                    .iter()
                    .map(|name| {
                        let source = if let Some(source) = overrides.get(name) {
                            if context.contains(source) {
                                // Keep explicit bindings distinct from same-named unbound child inputs.
                                let alias = format!("{namespace}/{source}");
                                context_inputs.insert(alias.clone(), source.clone());
                                inputs.insert(alias.clone());
                                alias
                            } else {
                                source.clone()
                            }
                        } else if let Some(source) = latest.get(name) {
                            source.clone()
                        } else {
                            inputs.insert(name.clone());
                            name.clone()
                        };
                        (name.clone(), source)
                    })
                    .collect();
                let ends: BTreeSet<_> = child
                    .nodes
                    .iter()
                    .filter_map(|(end, node)| matches!(node, NodeDefinition::End).then_some(end))
                    .collect();
                for outcome in on.keys() {
                    if !ends.contains(outcome) {
                        return Err(invalid(format!(
                            "step {id:?}: unknown ending {outcome:?} in on"
                        )));
                    }
                }
                let mut routes = IndexMap::new();
                for end in &ends {
                    let target = match on.get(*end).map(String::as_str) {
                        None if ends.len() == 1 => next,
                        None => {
                            return Err(invalid(format!(
                                "step {id:?}: missing ending {end:?} in on"
                            )))
                        }
                        Some("next") => next,
                        Some("stop") => {
                            stopped = true;
                            "stopped"
                        }
                        Some(target) => match ids.iter().position(|id| id == target) {
                            Some(later) if later > index => target,
                            Some(_) => {
                                return Err(invalid(format!(
                                    "step {id:?}: target {target:?} must be a later step"
                                )))
                            }
                            None => {
                                return Err(invalid(format!(
                                    "step {id:?}: unknown target {target:?}"
                                )))
                            }
                        },
                    };
                    routes.insert((*end).clone(), target.to_owned());
                }
                for output in crate::compose::produced_artifacts(child) {
                    let scoped = format!("{id}/{output}");
                    latest.insert(
                        output.rsplit('/').next().unwrap().to_owned(),
                        scoped.clone(),
                    );
                    available.insert(scoped);
                }
                NodeDefinition::Workflow(WorkflowNode {
                    workflow: workflow.clone(),
                    inputs: bindings,
                    outputs: IndexMap::new(),
                    context: Vec::new(),
                    next: Transition::Outcomes(routes),
                })
            }
            InlineStep::Gate { gate } => {
                labels.push("gate");
                stopped = true;
                NodeDefinition::HumanGate(HumanGateNode {
                    description: Some(gate.clone()),
                    inputs: vec![],
                    next: IndexMap::from([
                        ("approved".into(), next.into()),
                        ("rejected".into(), "stopped".into()),
                    ]),
                })
            }
        };
        nodes.insert(id.clone(), node);
    }
    nodes.insert("done".into(), NodeDefinition::End);
    if stopped {
        nodes.insert("stopped".into(), NodeDefinition::End);
    }
    Ok((
        WorkflowDefinition {
            name: "inline/run".into(),
            description: None,
            start: ids[0].clone(),
            inputs: inputs.into_iter().collect(),
            nodes,
        },
        labels.join(" → "),
    ))
}
