use std::{fs, path::PathBuf};

use tauri::{Manager, State};

use crate::{
    CapabilityMatrixDto, McpInventoryDto, ScanSnapshotDto, SkillInventoryDto, SkillPreviewDto,
    SnapshotRepository, run_fixture_discovery, run_windows_quick_discovery,
};

struct AppState {
    database_path: PathBuf,
}

#[tauri::command]
fn get_snapshot(state: State<'_, AppState>) -> Result<ScanSnapshotDto, String> {
    SnapshotRepository::open(&state.database_path)
        .and_then(|repository| repository.get_snapshot())
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn run_quick_discovery(state: State<'_, AppState>) -> Result<(), String> {
    run_windows_quick_discovery(&state.database_path).map_err(|error| error.to_string())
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
        .setup(|app| {
            let app_data_directory = app.path().app_data_dir()?;
            fs::create_dir_all(&app_data_directory)?;
            let database_path = app_data_directory.join("snapshot.db");

            if !database_path.exists() {
                run_fixture_discovery(&database_path, "1970-01-01T00:00:00Z", Vec::new())
                    .map_err(|error| std::io::Error::other(error.to_string()))?;
            }

            app.manage(AppState { database_path });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            run_quick_discovery,
            get_skill_inventory,
            get_mcp_inventory,
            get_capability_matrix,
            preview_skill
        ])
        .run(tauri::generate_context!())
        .expect("Agent Show desktop runtime failed");
}
