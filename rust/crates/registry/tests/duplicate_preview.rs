use std::fs;
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use commander_core::{CoreError, CoreFacade, StartActionInput, TaskEvent, TaskEventKind};
use module_api::{ActionMode, Permission, MODULE_API_VERSION};
use registry::build_registry;

fn write_file(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

#[cfg(windows)]
fn make_junction(link: &Path, target: &Path) {
    let status = std::process::Command::new("cmd")
        .args([
            "/C",
            "mklink",
            "/J",
            &link.display().to_string(),
            &target.display().to_string(),
        ])
        .output()
        .unwrap();
    assert!(
        status.status.success(),
        "mklink /J a échoué : {}",
        String::from_utf8_lossy(&status.stderr)
    );
}

#[cfg(not(windows))]
fn make_junction(link: &Path, target: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

fn wait_terminal(facade: &CoreFacade, after_seq: u64) -> (u64, TaskEvent) {
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut seq = after_seq;
    loop {
        for event in facade.task_events(seq).unwrap() {
            seq = event.seq;
            if event.kind != TaskEventKind::Progress {
                return (seq, event);
            }
        }
        assert!(Instant::now() < deadline, "événement terminal non reçu à temps");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn snapshot(root: &Path) -> Vec<(String, Vec<u8>, SystemTime)> {
    [
        "kept/a.bin",
        "kept/b.bin",
        "other/c.bin",
        "zero1.txt",
        "zero2.txt",
    ]
    .iter()
    .map(|relative| {
        let path = root.join(relative);
        let meta = fs::metadata(&path).unwrap();
        (
            relative.to_string(),
            fs::read(&path).unwrap(),
            meta.modified().unwrap(),
        )
    })
    .collect()
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

fn read_database_bytes(data_dir: &Path) -> Vec<u8> {
    let mut bytes = fs::read(data_dir.join("commander.db")).unwrap();
    if let Ok(wal) = fs::read(data_dir.join("commander.db-wal")) {
        bytes.extend_from_slice(&wal);
    }
    bytes
}

#[test]
fn registry_exposes_disk_space_preview_manifest() {
    let registry = build_registry().unwrap();
    let manifests = registry.manifests();
    assert_eq!(manifests.len(), 1);
    let manifest = &manifests[0];
    assert_eq!(manifest.id, "disk-space");
    assert_eq!(manifest.api_version, MODULE_API_VERSION);
    assert_eq!(manifest.version, "0.1.0");
    assert_eq!(manifest.platforms, vec!["windows"]);
    assert_eq!(manifest.permissions, vec![Permission::FsRead]);
    assert_eq!(manifest.actions.len(), 1);
    assert_eq!(manifest.actions[0].id, "find_duplicates");
    assert_eq!(manifest.actions[0].default_mode, ActionMode::Preview);
    assert!(manifest.automation_actions.is_empty());
}

#[test]
fn preview_scan_detects_duplicates_without_modifying_files() {
    let temp = tempfile::tempdir().unwrap();
    let scope = temp.path().join("scope");
    let outside = temp.path().join("outside");
    write_file(&scope.join("kept/a.bin"), b"duplicate content");
    write_file(&scope.join("kept/b.bin"), b"duplicate content");
    write_file(&scope.join("other/c.bin"), b"unique content");
    write_file(&scope.join("zero1.txt"), b"");
    write_file(&scope.join("zero2.txt"), b"");
    write_file(&outside.join("secret.bin"), b"duplicate content");
    let link = scope.join("escape");
    make_junction(&link, &outside);

    let before = snapshot(&scope);
    let data_dir = temp.path().join("data");
    let facade = CoreFacade::new(build_registry().unwrap(), &data_dir, 2).unwrap();
    assert_eq!(
        facade.journal_mode().unwrap().to_ascii_lowercase(),
        "wal"
    );
    assert_eq!(facade.worker_slots(), 2);

    let input = StartActionInput {
        module_id: "disk-space".to_string(),
        action_id: "find_duplicates".to_string(),
        mode: ActionMode::Preview,
        params: serde_json::json!({}),
        scope_path: scope.to_string_lossy().into_owned(),
    };
    let started = facade.start_action(input).unwrap();
    assert_eq!(started.module_id, "disk-space");
    assert_eq!(started.action_id, "find_duplicates");

    let (_, terminal) = wait_terminal(&facade, 0);
    assert_eq!(terminal.kind, TaskEventKind::Completed);
    assert_eq!(terminal.task_id, started.task_id);
    assert_eq!(terminal.error, None);
    let summary = terminal.summary.clone().unwrap();
    assert!(summary.contains("1 groupe"), "{summary}");
    assert!(summary.contains("17 octets"), "{summary}");

    let data = terminal.data.clone().expect("données d'aperçu");
    assert_eq!(data["module"], "disk-space");
    assert_eq!(data["kind"], "duplicates-preview");
    assert_eq!(data["scanned_files"], 5);
    assert_eq!(data["scanned_bytes"], 17 + 17 + 14);
    assert_eq!(data["candidate_groups"], 1);
    assert_eq!(data["hashed_files"], 2);
    assert_eq!(data["skipped_files"], 0);
    assert_eq!(data["duplicate_groups"], 1);
    assert_eq!(data["duplicate_files"], 2);
    assert_eq!(data["reclaimable_bytes"], 17);
    let groups = data["groups"].as_array().unwrap();
    assert_eq!(groups.len(), 1);
    let files: Vec<&str> = groups[0]["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap())
        .collect();
    assert_eq!(files, vec!["kept/a.bin", "kept/b.bin"]);
    assert_eq!(groups[0]["size_bytes"], 17);
    assert_eq!(groups[0]["hash"], blake3_hex(b"duplicate content"));

    let plan_ref = terminal.plan_ref.clone().expect("plan_ref présent");
    let plan = facade.plan(&plan_ref).unwrap();
    assert_eq!(plan.kind, "preview");
    assert_eq!(plan.module_id, "disk-space");
    assert_eq!(plan.action_id, "find_duplicates");
    assert_eq!(plan.task_id, started.task_id);
    assert_eq!(
        Path::new(&plan.scope_root),
        scope.canonicalize().unwrap().as_path()
    );
    let payload: serde_json::Value = serde_json::from_str(&plan.payload_json).unwrap();
    assert_eq!(payload["duplicate_groups"], 1);
    assert_eq!(payload["groups"][0]["files"][0], "kept/a.bin");

    let events = facade.task_events(0).unwrap();
    assert!(events
        .iter()
        .any(|event| event.kind == TaskEventKind::Progress));
    assert_eq!(facade.active_task().unwrap(), None);

    let audit = facade.recent_audit(10).unwrap();
    assert_eq!(audit.len(), 2);
    assert_eq!(audit[0].event_type, "task_completed");
    assert_eq!(audit[0].outcome, "completed");
    assert_eq!(audit[0].plan_ref.as_deref(), Some(plan_ref.as_str()));
    assert_eq!(audit[0].details_json, r#"{"mode":"preview"}"#);
    assert_eq!(audit[1].event_type, "task_started");

    let db_bytes = read_database_bytes(&data_dir);
    assert!(!contains(&db_bytes, b"duplicate content"));
    assert!(!contains(&db_bytes, b"unique content"));
    assert!(!contains(&db_bytes, b"secret"));

    assert_eq!(snapshot(&scope), before, "aucun fichier ne doit être modifié");
    assert!(outside.join("secret.bin").is_file());
}

fn blake3_hex(bytes: &[u8]) -> String {
    // Hash attendu calculé par le module ; on vérifie le format et la valeur
    // via l'API publique de blake3 n'est pas disponible ici, donc on compare
    // avec l'empreinte connue.
    assert_eq!(bytes, b"duplicate content");
    let mut hasher = blake3::Hasher::new();
    hasher.update(bytes);
    hasher.finalize().to_hex().to_string()
}

#[test]
fn facade_rejects_execute_mode_unknown_action_and_bad_scope() {
    let temp = tempfile::tempdir().unwrap();
    let scope = temp.path().join("scope");
    fs::create_dir_all(&scope).unwrap();
    write_file(&scope.join("a.txt"), b"x");
    let facade = CoreFacade::new(build_registry().unwrap(), &temp.path().join("data"), 1).unwrap();

    let execute = facade.start_action(StartActionInput {
        module_id: "disk-space".to_string(),
        action_id: "find_duplicates".to_string(),
        mode: ActionMode::Execute,
        params: serde_json::Value::Null,
        scope_path: scope.to_string_lossy().into_owned(),
    });
    match execute {
        Err(CoreError::Module(module_api::ModuleError::ModeNotAllowed(_))) => {}
        other => panic!("ModeNotAllowed attendu, obtenu : {other:?}"),
    }

    let unknown_action = facade.start_action(StartActionInput {
        module_id: "disk-space".to_string(),
        action_id: "delete_everything".to_string(),
        mode: ActionMode::Preview,
        params: serde_json::Value::Null,
        scope_path: scope.to_string_lossy().into_owned(),
    });
    assert!(matches!(unknown_action, Err(CoreError::UnknownAction { .. })));

    let unknown_module = facade.start_action(StartActionInput {
        module_id: "nope".to_string(),
        action_id: "find_duplicates".to_string(),
        mode: ActionMode::Preview,
        params: serde_json::Value::Null,
        scope_path: scope.to_string_lossy().into_owned(),
    });
    assert!(matches!(unknown_module, Err(CoreError::UnknownModule(_))));

    let missing_scope = facade.start_action(StartActionInput {
        module_id: "disk-space".to_string(),
        action_id: "find_duplicates".to_string(),
        mode: ActionMode::Preview,
        params: serde_json::Value::Null,
        scope_path: temp.path().join("absent").to_string_lossy().into_owned(),
    });
    assert!(matches!(missing_scope, Err(CoreError::SafeFs(_))));

    let empty_scope = facade.start_action(StartActionInput {
        module_id: "disk-space".to_string(),
        action_id: "find_duplicates".to_string(),
        mode: ActionMode::Preview,
        params: serde_json::Value::Null,
        scope_path: "   ".to_string(),
    });
    assert!(matches!(empty_scope, Err(CoreError::Module(_))));
    assert_eq!(facade.task_events(0).unwrap().len(), 0);
    assert_eq!(facade.active_task().unwrap(), None);
}
