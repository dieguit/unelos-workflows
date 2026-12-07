use crate::{project, NodeDefinition, TaskSelection};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use camino::{Utf8Path, Utf8PathBuf};
use serde::Deserialize;
use std::{fs, io::Read};

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum MarkdownSource {
    Skill {
        id: String,
    },
    Agent {
        id: String,
        draft: bool,
    },
    Task {
        id: String,
        draft: bool,
    },
    Workflow {
        id: String,
        step: Option<String>,
        worker: Option<usize>,
    },
    Artifact {
        run_id: String,
        path: Utf8PathBuf,
    },
}

pub fn read_markdown_image(
    project_root: Option<&Utf8Path>,
    source: MarkdownSource,
    relative: &str,
) -> Result<String, String> {
    let root = match project_root {
        Some(root) => root.join(".unelos"),
        None if !matches!(source, MarkdownSource::Artifact { .. }) => {
            crate::task_document::global_root()?
        }
        None => Utf8PathBuf::new(),
    };
    let (document, instructions_file) = match source {
        MarkdownSource::Artifact { run_id, path } => {
            return crate::runtime::read_artifact_image(&run_id, &path, relative);
        }
        MarkdownSource::Skill { id } => {
            crate::skill_document::valid_id(&id)?;
            (root.join("skills").join(id).join("SKILL.md"), None)
        }
        MarkdownSource::Agent { id, draft } => {
            let (_, path) = crate::agent_document::paths(&root, &id)?;
            let file = if draft {
                None
            } else {
                crate::parse_agent_definition(path.as_str(), &read_document(&path)?)
                    .map_err(|e| e.to_string())?
                    .instructions_file
            };
            (path, file)
        }
        MarkdownSource::Task { id, draft } => {
            let (_, path) = crate::task_document::paths(&root, &id)?;
            let file = if draft {
                None
            } else {
                crate::parse_task_definition(path.as_str(), &read_document(&path)?)
                    .map_err(|e| e.to_string())?
                    .instructions_file
            };
            (path, file)
        }
        MarkdownSource::Workflow { id, step, worker } => {
            let path = crate::workflow_document::source_at(&root, &id)?;
            let file = if let Some(step) = step {
                let workflow =
                    crate::parse_workflow_definition(path.as_str(), &read_document(&path)?)
                        .map_err(|e| e.to_string())?;
                let task = match (workflow.nodes.get(&step), worker) {
                    (Some(NodeDefinition::Task(node)), None) => Some(&node.task),
                    (Some(NodeDefinition::Parallel(node)), Some(index)) => {
                        node.tasks.get(index).map(|w| &w.task)
                    }
                    _ => None,
                };
                match task {
                    Some(TaskSelection::Inline(task)) => task.instructions_file.clone(),
                    _ => None,
                }
            } else {
                None
            };
            (path, file)
        }
    };
    let document = match instructions_file {
        Some(file) => project::instructions_path(&root, &document, "instructionsFile", &file)
            .map_err(|e| e.to_string())?,
        None => document,
    };
    read_image(&root, &document, relative)
}

fn read_document(path: &Utf8Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| e.to_string())
}

pub(crate) fn read_image(
    root: &Utf8Path,
    document: &Utf8Path,
    relative: &str,
) -> Result<String, String> {
    let base = document
        .parent()
        .and_then(|p| p.strip_prefix(root).ok())
        .ok_or("Document is outside the preview root")?;
    if relative.is_empty() || relative.starts_with('/') || relative.contains(['\\', ':', '\0']) {
        return Err("Expected a relative image path".into());
    }
    let relative = base
        .iter()
        .chain(std::iter::once(relative))
        .collect::<Vec<_>>()
        .join("/");
    let path = project::bounded_path(root, Utf8Path::new(&relative), document, "image")
        .map_err(|e| e.to_string())?;
    let mime = match path.extension().map(str::to_ascii_lowercase).as_deref() {
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("avif") => "image/avif",
        Some("bmp") => "image/bmp",
        Some("ico") => "image/x-icon",
        _ => return Err("Unsupported preview image type".into()),
    };
    if !path.is_file() {
        return Err("Preview image is not a regular file".into());
    }
    const MAX_BYTES: u64 = 16 * 1024 * 1024;
    let mut bytes = Vec::new();
    fs::File::open(path)
        .and_then(|file| file.take(MAX_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BYTES {
        return Err("Preview image exceeds 16 MiB".into());
    }
    Ok(format!("data:{mime};base64,{}", STANDARD.encode(bytes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use assert_fs::prelude::*;

    #[test]
    fn skill_image_is_relative_to_the_document_and_cannot_escape_authoring() {
        let temp = assert_fs::TempDir::new().unwrap();
        temp.child(".unelos/skills/demo/SKILL.md")
            .write_str("")
            .unwrap();
        temp.child(".unelos/skills/demo/img.png")
            .write_binary(b"image")
            .unwrap();
        temp.child("img.png").write_binary(b"outside").unwrap();
        let root = Utf8Path::from_path(temp.path()).unwrap();
        let source = || MarkdownSource::Skill { id: "demo".into() };
        assert_eq!(
            read_markdown_image(Some(root), source(), "./img.png").unwrap(),
            "data:image/png;base64,aW1hZ2U="
        );
        assert!(read_markdown_image(Some(root), source(), "../../../img.png").is_err());
        assert!(read_markdown_image(Some(root), source(), "/img.png").is_err());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(
                root.join("img.png"),
                root.join(".unelos/skills/demo/link.png"),
            )
            .unwrap();
            assert!(read_markdown_image(Some(root), source(), "link.png").is_err());
        }
    }

    #[test]
    fn external_instructions_use_the_markdown_directory() {
        let temp = assert_fs::TempDir::new().unwrap();
        temp.child(".unelos/tasks/demo/task.yaml")
            .write_str("instructionsFile: ../../docs/prompt.md\n")
            .unwrap();
        temp.child(".unelos/workflows/demo.yaml")
            .write_str("name: demo\nstart: work\nnodes:\n  work:\n    taskDefinition: {instructionsFile: ../docs/prompt.md}\n    agent: engineer\n    next: done\n  done: {type: end}\n")
            .unwrap();
        temp.child(".unelos/docs/prompt.md")
            .write_str("![example](<./two words.png>)")
            .unwrap();
        temp.child(".unelos/docs/two words.png")
            .write_binary(b"image")
            .unwrap();
        let root = Utf8Path::from_path(temp.path()).unwrap();
        for source in [
            MarkdownSource::Task {
                id: "demo".into(),
                draft: false,
            },
            MarkdownSource::Workflow {
                id: "demo".into(),
                step: Some("work".into()),
                worker: None,
            },
        ] {
            assert_eq!(
                read_markdown_image(Some(root), source, "./two words.png").unwrap(),
                "data:image/png;base64,aW1hZ2U="
            );
        }
    }
}
