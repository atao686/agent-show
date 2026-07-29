use std::{fs, path::PathBuf};

use tauri::{Manager, State};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

use crate::{ScanSnapshotDto, SnapshotRepository, run_fixture_discovery};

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
fn run_quick_discovery() -> Result<(), String> {
    Err("Windows quick discovery is not implemented yet".to_owned())
}

pub fn run_desktop() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_directory = app.path().app_data_dir()?;
            fs::create_dir_all(&app_data_directory)?;
            let database_path = app_data_directory.join("snapshot.db");

            if !database_path.exists() {
                let scanned_at = OffsetDateTime::now_utc()
                    .format(&Rfc3339)
                    .map_err(|error| std::io::Error::other(error.to_string()))?;
                run_fixture_discovery(&database_path, &scanned_at, Vec::new())
                    .map_err(|error| std::io::Error::other(error.to_string()))?;
            }

            app.manage(AppState { database_path });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_snapshot, run_quick_discovery])
        .run(tauri::generate_context!())
        .expect("Agent Show desktop runtime failed");
}
