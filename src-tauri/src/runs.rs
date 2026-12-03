#[tauri::command]
pub async fn list_runs() -> Result<Vec<unelos_core::RunListItem>, String> {
    tauri::async_runtime::spawn_blocking(|| unelos_core::list_runs().map_err(|e| e.to_string()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn get_run(run_id: String) -> Result<unelos_core::RunDetails, String> {
    tauri::async_runtime::spawn_blocking(move || {
        unelos_core::get_run(&run_id).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn get_run_workflow(run_id: String) -> Result<unelos_core::WorkflowDocument, String> {
    tauri::async_runtime::spawn_blocking(move || unelos_core::get_run_workflow(&run_id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn delete_run(run_id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        unelos_core::delete_run(&run_id).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn read_run_artifact(run_id: String, path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        unelos_core::read_run_artifact(&run_id, camino::Utf8Path::new(&path))
            .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}
