mod support;

use assert_fs::{fixture::PathCopy, prelude::PathChild, TempDir};
use camino::Utf8Path;
use unelos_core::*;

fn step(root: &Utf8Path, state: RunState, node: &str, outcome: &str) -> RunState {
    let CurrentWork::Task(task) = &state.current else {
        panic!("expected task {node}");
    };
    assert_eq!(task.node_id, node);
    let package = execution_resume(root, &state.run_id).unwrap();
    assert_eq!(package.status, "running");
    assert_eq!(
        package.worker_prompt.is_some(),
        matches!(node, "review" | "recheck" | "check/review")
    );
    if node == "decide" {
        let feedback = task.feedback.as_ref().unwrap();
        if feedback.source_node_id == "build" {
            assert_eq!(feedback.artifacts[0].name, "evidence.md");
        }
    }
    if matches!(node, "research/research" | "design/design") {
        assert_eq!(task.inputs[0].name, "brief.md");
    }
    if node == "apply/build" {
        assert!(matches!(
            task.inputs[0].name.as_str(),
            "baseline.md" | "investigation.md"
        ));
    }
    if node == "review" && task.feedback.is_some() {
        let feedback = task.feedback.as_ref().unwrap();
        let report = &feedback.artifacts[0];
        assert!(report.name.ends_with("evidence.md"));
        let prompt = package.worker_prompt.unwrap();
        assert!(prompt.contains(report.path.as_str()));
    }
    for output in &task.outputs {
        std::fs::write(&output.path, format!("{}: {outcome}", task.execution_id)).unwrap();
    }
    complete_node(root, &state.run_id, node, Some(outcome)).unwrap()
}

fn ends(state: RunState, expected: &str) {
    assert!(matches!(state.current, CurrentWork::Finished { node_id } if node_id == expected));
}

#[test]
fn icm_routes_preserve_context_and_bound_repairs() {
    support::isolate_config();
    let temp = TempDir::new().unwrap();
    temp.child(".unelos")
        .copy_from(
            Utf8Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/icm"),
            &["**/*.yaml"],
        )
        .unwrap();
    let root = Utf8Path::from_path(temp.path()).unwrap();
    std::fs::write(root.join(".unelos/project.yaml"), "{}").unwrap();
    let start = |name| start_workflow(root, "icm-build", Some(name)).unwrap();
    let run = |s, node, outcome| step(root, s, node, outcome);

    ends(run(start("simple"), "build", "verified"), "done");

    let s = run(start("reviewed"), "build", "review");
    ends(run(s, "review", "pass"), "done");

    let s = run(start("risk"), "build", "reassess");
    let s = run(s, "decide", "research");
    let s = run(s, "research/research", "done");
    let s = run(s, "decide", "design");
    let s = run(s, "design/design", "done");
    let s = run(s, "decide", "approval");
    let s = reject_node(root, &s.run_id, "approve", "Reduce scope").unwrap();
    let s = run(s, "decide", "approval");
    let s = approve_node(root, &s.run_id, "approve").unwrap();
    let s = run(s, "approved-build", "verified");
    let s = run(s, "review", "fix");
    let s = run(s, "repair", "fixed");
    ends(run(s, "recheck", "fix"), "blocked");

    let s = run(start("unknown"), "build", "reassess");
    let s = run(s, "decide", "research");
    ends(run(s, "research/research", "blocked"), "blocked");

    let s = run(start("resolved"), "build", "reassess");
    let s = run(s, "decide", "research");
    let s = run(s, "research/research", "done");
    let s = run(s, "decide", "ready");
    ends(run(s, "build", "verified"), "done");

    let entry = |id| start_workflow(root, id, Some(id)).unwrap();
    let s = run(entry("icm-fix"), "diagnose/investigate", "reproduced");
    ends(run(s, "apply/build", "verified"), "done");
    let s = run(entry("icm-refactor"), "baseline", "ready");
    ends(run(s, "apply/build", "verified"), "done");
    ends(run(entry("icm-review"), "review", "findings"), "findings");
    let s = run(entry("icm-ship"), "check/review", "clean");
    ends(run(s, "prepare", "ready"), "ready");
    let s = start_workflow(root, "icm-fix", Some("unexplained")).unwrap();
    ends(run(s, "diagnose/investigate", "inconclusive"), "blocked");
    let s = start_workflow(root, "icm-ship", Some("not-ready")).unwrap();
    ends(run(s, "check/review", "findings"), "blocked");
}
