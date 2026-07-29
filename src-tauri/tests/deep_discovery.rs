use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use agent_show::{
    AgentDefinitionCatalog,
    deep::{
        CancellationToken, DeepDiscoveryError, DeepDiscoveryPhase, DeepScanController,
        DeepScanLifecycleError, MAX_DEEP_DISCOVERY_WORKERS, traverse_deep_roots,
    },
};
use sha2::{Digest, Sha256};

#[test]
fn empty_roots_are_rejected_without_falling_back_to_a_disk_scan() {
    let result = traverse_deep_roots(
        &AgentDefinitionCatalog::built_in().expect("catalog"),
        Vec::new(),
        &CancellationToken::default(),
        |_| {},
    );
    assert_eq!(result, Err(DeepDiscoveryError::EmptyRoots));
}

#[test]
fn unreadable_roots_are_rejected_instead_of_producing_an_empty_snapshot() {
    let fixture = tempfile::tempdir().expect("fixture");
    let result = traverse_deep_roots(
        &AgentDefinitionCatalog::built_in().expect("catalog"),
        vec![fixture.path().join("missing")],
        &CancellationToken::default(),
        |_| {},
    );

    assert_eq!(result, Err(DeepDiscoveryError::NoReadableRoots));
}

#[test]
fn traversal_is_bounded_excludes_noise_and_never_changes_target_files() {
    let fixture = tempfile::tempdir().expect("fixture");
    let root = fixture.path();
    let candidate = root.join("portable").join("codex.exe");
    let excluded_candidate = root.join("node_modules").join("claude.exe");
    fs::create_dir_all(candidate.parent().expect("candidate parent")).expect("portable");
    fs::create_dir_all(excluded_candidate.parent().expect("excluded parent")).expect("excluded");
    fs::write(&candidate, b"candidate bytes stay unchanged").expect("candidate");
    fs::write(&excluded_candidate, b"must stay excluded").expect("excluded candidate");
    fs::create_dir_all(root.join(".git").join("nested")).expect("git");
    fs::create_dir_all(root.join("target").join("debug")).expect("target");
    fs::create_dir_all(root.join(".agents").join("skills")).expect("project marker");
    for index in 0..96 {
        let directory = root.join(format!("workspace-{index:03}"));
        fs::create_dir_all(&directory).expect("workspace");
        fs::write(directory.join("note.txt"), b"read-only").expect("note");
    }
    let before = hash(&candidate);
    let progress = Arc::new(Mutex::new(Vec::new()));
    let observed = Arc::clone(&progress);

    let result = traverse_deep_roots(
        &AgentDefinitionCatalog::built_in().expect("catalog"),
        vec![root.to_path_buf(), PathBuf::from(root)],
        &CancellationToken::default(),
        move |item| observed.lock().expect("progress").push(item),
    )
    .expect("traversal");

    assert!(!result.cancelled);
    assert_eq!(result.roots.len(), 1);
    assert_eq!(result.project_roots, vec![root.to_path_buf()]);
    assert!(result.max_active_workers <= MAX_DEEP_DISCOVERY_WORKERS);
    assert!(result.max_active_workers > 0);
    assert!(
        result
            .candidates
            .iter()
            .any(|item| item.agent_id == "codex" && item.path == candidate),
    );
    assert!(
        result
            .candidates
            .iter()
            .all(|item| item.path != excluded_candidate),
    );
    assert_eq!(before, hash(&candidate));

    let progress = progress.lock().expect("progress");
    assert_eq!(
        progress.last().expect("terminal").phase,
        DeepDiscoveryPhase::Completed,
    );
    assert!(progress.last().expect("terminal").finished);
    assert!(progress.windows(2).all(|items| {
        items[0].processed_count <= items[1].processed_count
            && items[0].candidate_count <= items[1].candidate_count
    }));
}

#[test]
fn cancellation_returns_a_terminal_progress_without_finishing_the_queue() {
    let fixture = tempfile::tempdir().expect("fixture");
    for index in 0..160 {
        let directory = fixture.path().join(format!("branch-{index:03}"));
        fs::create_dir_all(&directory).expect("branch");
        for file_index in 0..20 {
            fs::write(
                directory.join(format!("file-{file_index:02}.txt")),
                b"fixture",
            )
            .expect("file");
        }
    }
    let cancellation = CancellationToken::default();
    let cancellation_from_progress = cancellation.clone();
    let progress = Arc::new(Mutex::new(Vec::new()));
    let observed = Arc::clone(&progress);

    let result = traverse_deep_roots(
        &AgentDefinitionCatalog::built_in().expect("catalog"),
        vec![fixture.path().to_path_buf()],
        &cancellation,
        move |item| {
            if item.processed_count > 0 && !item.finished {
                cancellation_from_progress.cancel();
            }
            observed.lock().expect("progress").push(item);
        },
    )
    .expect("cancelled traversal");

    assert!(result.cancelled);
    assert!(result.processed_count < 160 * 21);
    let progress = progress.lock().expect("progress");
    let terminal = progress.last().expect("terminal progress");
    assert_eq!(terminal.phase, DeepDiscoveryPhase::Cancelled);
    assert!(terminal.finished);
    assert!(terminal.cancelled);
}

#[test]
fn lifecycle_controller_allows_only_one_active_scan_and_cancel_is_idempotent() {
    let controller = DeepScanController::default();
    let token = controller.begin().expect("first scan");
    assert!(controller.is_active());
    assert!(matches!(
        controller.begin(),
        Err(DeepScanLifecycleError::AlreadyRunning),
    ));
    assert!(controller.cancel());
    assert!(controller.cancel());
    assert!(token.is_cancelled());
    controller.finish();
    assert!(!controller.is_active());
    assert!(!controller.cancel());
    assert!(controller.begin().is_ok());
}

fn hash(path: &std::path::Path) -> Vec<u8> {
    Sha256::digest(fs::read(path).expect("read hash target")).to_vec()
}
