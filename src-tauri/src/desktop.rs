use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use tauri::{Emitter, Manager, State};
use tauri_plugin_dialog::{DialogExt, FilePath};

use crate::{
    CapabilityMatrixDto, DeepDiscoveryCompletion, McpInventoryDto, ScanSnapshotDto,
    SkillInventoryDto, SkillPreviewDto, SnapshotRepository, clear_snapshot_cache,
    deep::{DeepDiscoveryPhase, DeepDiscoveryProgress, DeepScanController},
    run_fixture_discovery, run_windows_deep_discovery, run_windows_quick_discovery,
};

struct AppState {
    database_path: PathBuf,
    deep_scans: DeepScanController,
}

#[tauri::command]
fn get_snapshot(state: State<'_, AppState>) -> Result<ScanSnapshotDto, String> {
    SnapshotRepository::open(&state.database_path)
        .and_then(|repository| repository.get_snapshot())
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn run_quick_discovery(state: State<'_, AppState>) -> Result<(), String> {
    let _exclusive = state
        .deep_scans
        .begin()
        .map_err(|error| error.to_string())?;
    let result =
        run_windows_quick_discovery(&state.database_path).map_err(|error| error.to_string());
    state.deep_scans.finish();
    result
}

#[tauri::command]
async fn start_deep_discovery(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    roots: Vec<String>,
) -> Result<DeepDiscoveryCompletion, String> {
    let cancellation = state
        .deep_scans
        .begin()
        .map_err(|error| error.to_string())?;
    let controller = state.deep_scans.clone();
    let database_path = state.database_path.clone();
    let root_paths = roots.iter().map(PathBuf::from).collect::<Vec<_>>();
    let last_progress = Arc::new(Mutex::new(None::<DeepDiscoveryProgress>));
    let worker_progress = Arc::clone(&last_progress);
    let worker_app = app.clone();

    let result = tauri::async_runtime::spawn_blocking(move || {
        run_windows_deep_discovery(database_path, root_paths, &cancellation, |progress| {
            *worker_progress.lock().expect("deep progress lock") = Some(progress.clone());
            let _ = worker_app.emit("deep-discovery-progress", progress);
        })
    })
    .await;
    controller.finish();

    match result {
        Ok(Ok(completion)) => Ok(completion),
        Ok(Err(error)) => {
            emit_failed_progress(&app, roots, &last_progress);
            Err(error.to_string())
        }
        Err(_) => {
            emit_failed_progress(&app, roots, &last_progress);
            Err("深度发现任务异常结束".to_owned())
        }
    }
}

#[tauri::command]
fn cancel_deep_discovery(state: State<'_, AppState>) -> bool {
    state.deep_scans.cancel()
}

#[tauri::command]
async fn pick_deep_discovery_roots(app: tauri::AppHandle) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        selected_root_strings(app.dialog().file().blocking_pick_folders())
    })
    .await
    .map_err(|_| "无法打开目录选择器".to_owned())?
    .map_err(|_| "无法读取所选目录".to_owned())
}

fn selected_root_strings(paths: Option<Vec<FilePath>>) -> Result<Vec<String>, ()> {
    paths
        .unwrap_or_default()
        .into_iter()
        .map(|path| {
            path.into_path()
                .map_err(|_| ())?
                .into_os_string()
                .into_string()
                .map_err(|_| ())
        })
        .collect()
}

#[tauri::command]
fn clear_cache(state: State<'_, AppState>) -> Result<(), String> {
    clear_snapshot_cache(&state.database_path, &state.deep_scans).map_err(|error| error.to_string())
}

fn emit_failed_progress(
    app: &tauri::AppHandle,
    roots: Vec<String>,
    last_progress: &Arc<Mutex<Option<DeepDiscoveryProgress>>>,
) {
    let previous = last_progress.lock().expect("deep progress lock").clone();
    let failed = DeepDiscoveryProgress {
        roots: previous
            .as_ref()
            .map_or(roots, |progress| progress.roots.clone()),
        processed_count: previous
            .as_ref()
            .map_or(0, |progress| progress.processed_count),
        candidate_count: previous
            .as_ref()
            .map_or(0, |progress| progress.candidate_count),
        phase: DeepDiscoveryPhase::Failed,
        finished: true,
        cancelled: false,
    };
    let _ = app.emit("deep-discovery-progress", failed);
}

#[tauri::command]
fn get_skill_inventory(state: State<'_, AppState>) -> Result<SkillInventoryDto, String> {
    SnapshotRepository::open(&state.database_path)
        .and_then(|repository| repository.get_skill_inventory())
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn get_mcp_inventory(state: State<'_, AppState>) -> Result<McpInventoryDto, String> {
    SnapshotRepository::open(&state.database_path)
        .and_then(|repository| repository.get_mcp_inventory())
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn get_capability_matrix(state: State<'_, AppState>) -> Result<CapabilityMatrixDto, String> {
    SnapshotRepository::open(&state.database_path)
        .and_then(|repository| repository.get_capability_matrix())
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn preview_skill(
    state: State<'_, AppState>,
    occurrence_id: i64,
) -> Result<SkillPreviewDto, String> {
    SnapshotRepository::open(&state.database_path)
        .and_then(|repository| repository.preview_skill(occurrence_id))
        .map_err(|error| error.to_string())
}

pub fn run_desktop() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data_directory = app.path().app_data_dir()?;
            fs::create_dir_all(&app_data_directory)?;
            let database_path = app_data_directory.join("snapshot.db");

            if !database_path.exists() {
                run_fixture_discovery(&database_path, "1970-01-01T00:00:00Z", Vec::new())
                    .map_err(|error| std::io::Error::other(error.to_string()))?;
            }

            app.manage(AppState {
                database_path,
                deep_scans: DeepScanController::default(),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            run_quick_discovery,
            start_deep_discovery,
            cancel_deep_discovery,
            pick_deep_discovery_roots,
            clear_cache,
            get_skill_inventory,
            get_mcp_inventory,
            get_capability_matrix,
            preview_skill
        ])
        .on_window_event(|window, event| {
            if matches!(event, tauri::WindowEvent::Destroyed) {
                window.app_handle().state::<AppState>().deep_scans.cancel();
            }
        })
        .run(tauri::generate_context!())
        .expect("Agent Show desktop runtime failed");
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use tauri_plugin_dialog::FilePath;

    use super::selected_root_strings;

    #[test]
    fn cancelled_directory_selection_returns_no_roots() {
        assert_eq!(selected_root_strings(None), Ok(Vec::new()));
    }

    #[test]
    fn selected_directories_cross_the_command_boundary_as_strings() {
        let selected = vec![
            FilePath::Path(PathBuf::from(r"D:\workspace")),
            FilePath::Path(PathBuf::from(r"E:\portable-tools")),
        ];

        assert_eq!(
            selected_root_strings(Some(selected)),
            Ok(vec![
                r"D:\workspace".to_owned(),
                r"E:\portable-tools".to_owned()
            ])
        );
    }
}
