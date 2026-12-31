use std::fs;
use std::time::{Duration, Instant};

use rust_lib_commander::api::{
    bootstrap, cancel_task, default_data_dir, list_modules, recent_audit, start_action,
    task_events, update_check,
};

#[test]
fn bootstrap_scan_poll_and_audit_flow() {
    assert!(!default_data_dir().unwrap().is_empty());
    let temp = tempfile::tempdir().unwrap();
    let scope = temp.path().join("scope");
    fs::create_dir_all(scope.join("a")).unwrap();
    fs::create_dir_all(scope.join("b")).unwrap();
    fs::write(scope.join("a/one.txt"), b"same bytes").unwrap();
    fs::write(scope.join("b/two.txt"), b"same bytes").unwrap();

    let modules = bootstrap(
        temp.path()
            .join("data")
            .to_string_lossy()
            .into_owned(),
    )
    .unwrap();
    assert_eq!(modules.len(), 1);
    let module = &modules[0];
    assert_eq!(module.id, "disk-space");
    assert_eq!(module.name_key, "module.disk_space.name");
    assert_eq!(module.route, "/modules/disk-space");
    assert_eq!(module.actions.len(), 1);
    assert_eq!(module.actions[0].id, "find_duplicates");
    assert_eq!(module.actions[0].mode, "preview");
    assert_eq!(module.permissions, vec!["fs-read".to_string()]);
    assert_eq!(list_modules().unwrap().len(), 1);

    let started = start_action(
        "disk-space".to_string(),
        "find_duplicates".to_string(),
        scope.to_string_lossy().into_owned(),
        None,
    )
    .unwrap();
    assert_eq!(started.module_id, "disk-space");
    assert_eq!(started.mode, "preview");

    let deadline = Instant::now() + Duration::from_secs(20);
    let mut seq = 0u64;
    let terminal = loop {
        let events = task_events(seq).unwrap();
        let mut found = None;
        for event in events {
            seq = event.seq;
            if event.kind != "progress" {
                found = Some(event);
                break;
            }
        }
        if let Some(event) = found {
            break event;
        }
        assert!(Instant::now() < deadline, "événement terminal non reçu à temps");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(terminal.kind, "completed");
    assert_eq!(terminal.task_id, started.task_id);
    assert!(terminal.plan_ref.as_deref().unwrap_or_default().starts_with("plan-"));
    let data_json = terminal.data_json.clone().expect("données JSON");
    let data: serde_json::Value = serde_json::from_str(&data_json).unwrap();
    assert_eq!(data["duplicate_groups"], 1);
    assert_eq!(data["groups"][0]["files"][0], "a/one.txt");
    assert_eq!(data["groups"][0]["files"][1], "b/two.txt");
    assert!(terminal.summary.unwrap_or_default().contains("1 groupe"));

    let audit = recent_audit(5).unwrap();
    assert_eq!(audit[0].event_type, "task_completed");
    assert_eq!(audit[0].task_id.as_deref(), Some(started.task_id.as_str()));

    let update = update_check();
    assert_eq!(update.status, "not_implemented");
    assert!(!update.message.is_empty());

    assert!(cancel_task("task-inconnue".to_string()).is_err());
}
